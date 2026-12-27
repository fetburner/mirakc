//! PoC for #84 (T1): keeps the records and the points of a recorder in SQLite, when the data file
//! is `*.sqlite3`.  All of them stay in memory, and only the changes are written.
//! Recorders which have the same data file share one database, as each one costs about 0.4 MiB.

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
    /// The last record at the last successful saving.  Records before it don't change except the
    /// first one, which is cropped.
    saved_last: Option<TimeshiftRecordId>,
    saved_service: Option<String>,
    /// The records which have been purged since the last successful saving.
    purged: Vec<u32>,
    /// The newest point in the database.
    saved_point: Option<i64>,
}

pub(super) struct Loaded {
    pub service: Option<EpgService>,
    pub chunk_size: Option<usize>,
    pub max_chunks: Option<usize>,
    pub records: IndexMap<TimeshiftRecordId, TimeshiftRecord>,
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
    conn.prepare(&format!(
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

impl TimeshiftStore {
    /// Opens the database and loads all of the recorder.  This blocks.
    pub fn open(
        path: &Path,
        recorder: &str,
        config: &SqliteConfig,
    ) -> Result<(Self, Loaded), Error> {
        let db = database(path, config)?;
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|err| database_error(err.into()))?;
        // Everything is read once, so a large page cache only leaves freed memory behind.
        conn.pragma_update(None, "cache_size", -64)
            .map_err(|err| database_error(err.into()))?;
        let load = || -> rusqlite::Result<Loaded> {
            let service = meta(&conn, recorder, "service")?;
            Ok(Loaded {
                service: service.and_then(|s| serde_json::from_str(&s).ok()),
                chunk_size: meta(&conn, recorder, "chunk_size")?.and_then(|s| s.parse().ok()),
                max_chunks: meta(&conn, recorder, "max_chunks")?.and_then(|s| s.parse().ok()),
                records: records(&conn, recorder)?,
                points: points(&conn, recorder)?,
            })
        };
        let loaded = load().map_err(|err| database_error(err.into()))?;
        let store = TimeshiftStore {
            db,
            recorder: recorder.to_string(),
            saved_last: loaded.records.keys().last().copied(),
            saved_point: loaded.points.back().map(|p| p.timestamp.timestamp_millis()),
            saved_service: None,
            purged: vec![],
        };
        Ok((store, loaded))
    }

    pub fn purge(&mut self, id: TimeshiftRecordId) {
        self.purged.push(id.value());
    }

    /// Saves the changes.
    pub async fn save(
        &mut self,
        service: &EpgService,
        chunk_size: usize,
        max_chunks: usize,
        records: &IndexMap<TimeshiftRecordId, TimeshiftRecord>,
        points: &VecDeque<TimeshiftPoint>,
    ) -> Result<(), Error> {
        let service = serde_json::to_string(service)?;
        let new_service = (self.saved_service.as_ref() != Some(&service)).then(|| service.clone());
        let purged = self.purged.clone();
        // The first one, and those which may have changed since the last successful saving.
        let changed = self
            .saved_last
            .and_then(|id| records.get_index_of(&id))
            .unwrap_or(0);
        let first_record = records.values().take(changed.min(1));
        let mut rows = vec![];
        for record in first_record.chain(records.values().skip(changed)) {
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
        let records_last = records.keys().last().copied();
        self.db
            .write(move |tx| {
                if let Some(service) = new_service {
                    let mut stmt = tx.prepare(
                        "INSERT OR REPLACE INTO meta (recorder, key, value) VALUES (?1, ?2, ?3)",
                    )?;
                    stmt.execute(params![recorder, "service", service])?;
                    stmt.execute(params![recorder, "chunk_size", chunk_size.to_string()])?;
                    stmt.execute(params![recorder, "max_chunks", max_chunks.to_string()])?;
                }
                tx.prepare("DELETE FROM points WHERE recorder = ?1 AND (ts < ?2 OR ts > ?3)")?
                    .execute(params![recorder, first, last])?;
                {
                    let mut stmt = tx.prepare(
                        "INSERT OR IGNORE INTO points (recorder, ts, pos) VALUES (?1, ?2, ?3)",
                    )?;
                    for (ts, pos) in points {
                        stmt.execute(params![recorder, ts, pos])?;
                    }
                }
                {
                    let mut stmt =
                        tx.prepare("DELETE FROM records WHERE recorder = ?1 AND id = ?2")?;
                    for id in purged {
                        stmt.execute(params![recorder, id])?;
                    }
                }
                {
                    let mut stmt = tx.prepare(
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
                Ok(())
            })
            .await
            .map_err(database_error)?;

        self.saved_service = Some(service);
        self.saved_point = last;
        self.saved_last = records_last;
        self.purged.clear();
        Ok(())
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
