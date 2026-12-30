//! PoC for #84: keeps the records and the points of a recorder in SQLite, when the data file is
//! `*.sqlite3`.  Only the records which have not been saved and the last one stay in memory.
//! Recorders which have the same data file share one database, as each one costs about 0.4 MiB.

use std::collections::HashSet;
use std::collections::VecDeque;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Mutex;

use chrono::DateTime;
use chrono_jst::Jst;
use indexmap::IndexMap;
use rusqlite::Connection;
use rusqlite::OpenFlags;
use rusqlite::OptionalExtension;
use rusqlite::Row;
use rusqlite::params;

use super::*;
use crate::config::SqliteConfig;
use crate::epg::EpgService;
use crate::sqlite::Database;

/// The page cache of a database.
const CACHE_SIZE: u64 = 512 * 1024;

/// The opened databases.  They are closed only when the process exits.
static DATABASES: Mutex<Vec<(PathBuf, Database)>> = Mutex::new(Vec::new());

fn database(path: &Path, config: &SqliteConfig) -> Result<Database, Error> {
    let mut databases = DATABASES.lock().unwrap();
    if let Some((_, db)) = databases.iter().find(|(opened, _)| opened == path) {
        return Ok(db.clone());
    }
    let config = SqliteConfig {
        cache_size: CACHE_SIZE,
        ..config.clone()
    };
    let db = Database::open_with(path, &config, migrate).map_err(database_error)?;
    databases.push((path.to_owned(), db.clone()));
    Ok(db)
}

const COLUMNS: &str = "id, start_ts, start_pos, end_ts, end_pos, program";

pub(super) struct TimeshiftStore {
    db: Database,
    recorder: String,
    /// The number of records in the database.
    count: usize,
    first_start: Option<DateTime<Jst>>,
    last_start: Option<DateTime<Jst>>,
    /// The records in memory which are in the database too.
    saved: HashSet<TimeshiftRecordId>,
    saved_service: Option<String>,
    /// The first point, if records have expired since the last saving.
    purge: Option<TimeshiftPoint>,
    /// The newest point in the database.
    saved_point: Option<i64>,
}

pub(super) struct Loaded {
    pub service: Option<EpgService>,
    pub chunk_size: Option<usize>,
    pub max_chunks: Option<usize>,
    pub last_record: Option<TimeshiftRecord>,
    pub points: VecDeque<TimeshiftPoint>,
}

fn migrate(conn: &mut Connection) -> crate::sqlite::Result<()> {
    let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version == 0 {
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE meta (recorder TEXT NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL,
                 PRIMARY KEY (recorder, key)) STRICT;
             CREATE TABLE records (recorder TEXT NOT NULL, id INTEGER NOT NULL,
                 start_ts INTEGER NOT NULL, start_pos INTEGER NOT NULL, end_ts INTEGER NOT NULL,
                 end_pos INTEGER NOT NULL, program TEXT NOT NULL,
                 PRIMARY KEY (recorder, id)) STRICT;
             CREATE TABLE points (recorder TEXT NOT NULL, ts INTEGER NOT NULL,
                 pos INTEGER NOT NULL, PRIMARY KEY (recorder, ts)) STRICT, WITHOUT ROWID;
             PRAGMA user_version = 1;",
        )?;
        tx.commit()?;
    }
    Ok(())
}

fn time(ms: i64) -> DateTime<Jst> {
    DateTime::from_timestamp_millis(ms)
        .unwrap_or_default()
        .with_timezone(&Jst)
}

fn record(row: &Row<'_>) -> rusqlite::Result<TimeshiftRecord> {
    let id: u32 = row.get(0)?;
    let program: String = row.get(5)?;
    let program = serde_json::from_str(&program).map_err(|err| {
        rusqlite::Error::FromSqlConversionFailure(5, rusqlite::types::Type::Text, Box::new(err))
    })?;
    Ok(TimeshiftRecord {
        id: id.into(),
        program,
        start: TimeshiftPoint {
            timestamp: time(row.get(1)?),
            pos: row.get::<_, i64>(2)? as u64,
        },
        end: TimeshiftPoint {
            timestamp: time(row.get(3)?),
            pos: row.get::<_, i64>(4)? as u64,
        },
        recording: false,
    })
}

fn meta(conn: &Connection, recorder: &str, key: &str) -> rusqlite::Result<Option<String>> {
    conn.query_row(
        "SELECT value FROM meta WHERE recorder = ?1 AND key = ?2",
        [recorder, key],
        |row| row.get(0),
    )
    .optional()
}

fn records(
    conn: &Connection,
    recorder: &str,
) -> rusqlite::Result<IndexMap<TimeshiftRecordId, TimeshiftRecord>> {
    conn.prepare_cached(&format!(
        "SELECT {COLUMNS} FROM records WHERE recorder = ?1 ORDER BY id"
    ))?
    .query_map([recorder], record)?
    .map(|record| record.map(|record| (record.id, record)))
    .collect()
}

fn points(conn: &Connection, recorder: &str) -> rusqlite::Result<VecDeque<TimeshiftPoint>> {
    conn.prepare("SELECT ts, pos FROM points WHERE recorder = ?1 ORDER BY ts")?
        .query_map([recorder], |row| {
            Ok(TimeshiftPoint {
                timestamp: time(row.get(0)?),
                pos: row.get::<_, i64>(1)? as u64,
            })
        })?
        .collect()
}

type Stats = (usize, Option<i64>, Option<i64>);

fn stats(conn: &Connection, recorder: &str) -> rusqlite::Result<Stats> {
    conn.prepare_cached(
        "SELECT (SELECT count(*) FROM records WHERE recorder = ?1),
                (SELECT start_ts FROM records WHERE recorder = ?1 ORDER BY id LIMIT 1),
                (SELECT start_ts FROM records WHERE recorder = ?1 ORDER BY id DESC LIMIT 1)",
    )?
    .query_row([recorder], |row| {
        Ok((row.get::<_, i64>(0)? as usize, row.get(1)?, row.get(2)?))
    })
}

impl TimeshiftStore {
    /// Opens the database and loads what stays in memory.  This blocks.
    pub fn open(
        path: &Path,
        recorder: &str,
        config: &SqliteConfig,
    ) -> Result<(Self, Loaded), Error> {
        let db = database(path, config)?;
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|err| database_error(err.into()))?;
        let load = || -> rusqlite::Result<(Loaded, Stats)> {
            let service = meta(&conn, recorder, "service")?;
            let last_record = conn
                .query_row(
                    &format!(
                        "SELECT {COLUMNS} FROM records WHERE recorder = ?1 ORDER BY id DESC LIMIT 1"
                    ),
                    [recorder],
                    record,
                )
                .optional()?;
            let loaded = Loaded {
                service: service.and_then(|s| serde_json::from_str(&s).ok()),
                chunk_size: meta(&conn, recorder, "chunk_size")?.and_then(|s| s.parse().ok()),
                max_chunks: meta(&conn, recorder, "max_chunks")?.and_then(|s| s.parse().ok()),
                last_record,
                points: points(&conn, recorder)?,
            };
            Ok((loaded, stats(&conn, recorder)?))
        };
        let (loaded, (count, first_start, last_start)) =
            load().map_err(|err| database_error(err.into()))?;
        let store = TimeshiftStore {
            db,
            recorder: recorder.to_string(),
            count,
            first_start: first_start.map(time),
            last_start: last_start.map(time),
            saved: loaded.last_record.iter().map(|record| record.id).collect(),
            saved_point: loaded.points.back().map(|p| p.timestamp.timestamp_millis()),
            saved_service: None,
            purge: None,
        };
        Ok((store, loaded))
    }

    pub fn expire(&mut self, first_point: TimeshiftPoint) {
        self.purge = Some(first_point);
    }

    /// Saves the changes, and drops the records in memory except the last one.
    pub async fn save(
        &mut self,
        service: &EpgService,
        chunk_size: usize,
        max_chunks: usize,
        buffer: &mut IndexMap<TimeshiftRecordId, TimeshiftRecord>,
        points: &VecDeque<TimeshiftPoint>,
    ) -> Result<(), Error> {
        let service = serde_json::to_string(service)?;
        let new_service = (self.saved_service.as_ref() != Some(&service)).then(|| service.clone());
        let purge = self.purge.clone();
        let mut rows = vec![];
        for record in buffer.values() {
            rows.push((
                record.id.value(),
                record.start.timestamp.timestamp_millis(),
                record.start.pos as i64,
                record.end.timestamp.timestamp_millis(),
                record.end.pos as i64,
                serde_json::to_string(&record.program)?,
            ));
        }
        let first = points.front().map(|p| p.timestamp.timestamp_millis());
        let last = points.back().map(|p| p.timestamp.timestamp_millis());
        // Those which have been added since the last successful saving.
        let points: Vec<(i64, i64)> = points
            .iter()
            .rev()
            .map(|p| (p.timestamp.timestamp_millis(), p.pos as i64))
            .take_while(|&(ts, _)| Some(ts) != self.saved_point)
            .collect();

        let recorder = self.recorder.clone();
        let stats = self
            .db
            .write(move |tx| {
                if let Some(service) = new_service {
                    let mut stmt = tx.prepare_cached(
                        "INSERT OR REPLACE INTO meta (recorder, key, value) VALUES (?1, ?2, ?3)",
                    )?;
                    stmt.execute(params![recorder, "service", service])?;
                    stmt.execute(params![recorder, "chunk_size", chunk_size.to_string()])?;
                    stmt.execute(params![recorder, "max_chunks", max_chunks.to_string()])?;
                }
                tx.prepare_cached(
                    "DELETE FROM points WHERE recorder = ?1 AND (ts < ?2 OR ts > ?3)",
                )?
                .execute(params![recorder, first, last])?;
                {
                    let mut stmt = tx.prepare_cached(
                        "INSERT OR IGNORE INTO points (recorder, ts, pos) VALUES (?1, ?2, ?3)",
                    )?;
                    for (ts, pos) in points {
                        stmt.execute(params![recorder, ts, pos])?;
                    }
                }
                if let Some(ref point) = purge {
                    // The records before the first one which ends after the point.
                    tx.prepare_cached(
                        "DELETE FROM records WHERE recorder = ?1 AND id < ifnull(
                             (SELECT id FROM records WHERE recorder = ?1 AND end_ts > ?2
                              ORDER BY id LIMIT 1), 4294967296)",
                    )?
                    .execute(params![recorder, point.timestamp.timestamp_millis()])?;
                    // Only the first record can have started before the point.
                    tx.prepare_cached(
                        "UPDATE records SET start_ts = ?2, start_pos = ?3
                         WHERE recorder = ?1 AND start_ts < ?2
                           AND id = (SELECT id FROM records WHERE recorder = ?1
                                     ORDER BY id LIMIT 1)",
                    )?
                    .execute(params![
                        recorder,
                        point.timestamp.timestamp_millis(),
                        point.pos as i64
                    ])?;
                }
                {
                    let mut stmt = tx.prepare_cached(
                        "INSERT INTO records
                             (recorder, id, start_ts, start_pos, end_ts, end_pos, program)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                         ON CONFLICT (recorder, id) DO UPDATE SET
                             start_ts = excluded.start_ts, start_pos = excluded.start_pos,
                             end_ts = excluded.end_ts, end_pos = excluded.end_pos,
                             program = excluded.program",
                    )?;
                    for row in rows {
                        stmt.execute(params![recorder, row.0, row.1, row.2, row.3, row.4, row.5])?;
                    }
                }
                stats(tx, &recorder)
            })
            .await
            .map_err(database_error)?;

        self.saved_service = Some(service);
        self.saved_point = last;
        self.purge = None;
        self.count = stats.0;
        self.first_start = stats.1.map(time);
        self.last_start = stats.2.map(time);
        if buffer.len() > 1 {
            buffer.drain(0..buffer.len() - 1);
        }
        self.saved = buffer.keys().copied().collect();
        Ok(())
    }

    pub fn len(&self, buffer: &IndexMap<TimeshiftRecordId, TimeshiftRecord>) -> usize {
        self.count + buffer.keys().filter(|id| !self.saved.contains(id)).count()
    }

    pub fn first_start(&self) -> Option<DateTime<Jst>> {
        self.first_start
    }

    pub fn last_start(&self) -> Option<DateTime<Jst>> {
        self.last_start
    }

    /// The records in the database, which may be older than the ones in memory.
    pub async fn records(&self) -> Result<IndexMap<TimeshiftRecordId, TimeshiftRecord>, Error> {
        let recorder = self.recorder.clone();
        let mut records = self
            .db
            .read(move |tx| records(tx, &recorder))
            .await
            .map_err(database_error)?;
        records.retain(|_, record| self.remains(record));
        Ok(records)
    }

    pub async fn record(&self, id: TimeshiftRecordId) -> Result<Option<TimeshiftRecord>, Error> {
        let id = id.value();
        let recorder = self.recorder.clone();
        let record = self
            .db
            .read(move |tx| {
                tx.prepare_cached(&format!(
                    "SELECT {COLUMNS} FROM records WHERE recorder = ?1 AND id = ?2"
                ))?
                .query_row(params![recorder, id], record)
                .optional()
            })
            .await
            .map_err(database_error)?;
        Ok(record.and_then(|mut record| self.remains(&mut record).then_some(record)))
    }

    /// Applies the expiry which has not been saved, e.g. because the last saving has failed.
    /// Returns `false` if the record has expired.
    fn remains(&self, record: &mut TimeshiftRecord) -> bool {
        let Some(ref point) = self.purge else {
            return true;
        };
        if record.end.timestamp <= point.timestamp {
            return false;
        }
        if record.start.timestamp < point.timestamp {
            record.start = point.clone();
        }
        true
    }
}

fn database_error(err: crate::sqlite::Error) -> Error {
    Error::from(std::io::Error::other(err))
}

/// Reads all of one recorder, for timeshift-fs.
pub fn read_database(path: &Path, recorder: &str) -> Result<TimeshiftRecorderData, Error> {
    let load = || -> rusqlite::Result<_> {
        let mut conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let tx = conn.transaction()?;
        Ok((
            meta(&tx, recorder, "service")?,
            meta(&tx, recorder, "chunk_size")?,
            meta(&tx, recorder, "max_chunks")?,
            records(&tx, recorder)?,
            points(&tx, recorder)?,
        ))
    };
    let (service, chunk_size, max_chunks, records, points) =
        load().map_err(|err| database_error(err.into()))?;
    match (service, chunk_size, max_chunks) {
        (Some(service), Some(chunk_size), Some(max_chunks)) => Ok(TimeshiftRecorderData {
            service: serde_json::from_str(&service)?,
            chunk_size: chunk_size.parse().map_err(|_| Error::NoContent)?,
            max_chunks: max_chunks.parse().map_err(|_| Error::NoContent)?,
            records,
            points,
        }),
        _ => Err(Error::NoContent),
    }
}
