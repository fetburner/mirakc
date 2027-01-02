//! Keeps the EIT sections in a database for the configuration C of the evaluation, see
//! docs/sqlite-evaluation.md.
//!
//! A row holds a segment, which is 3 hours of a service, and only the segments which have been
//! changed are written.  The sections of a service are read into memory only while they are
//! collected.  The programs made from them are kept in another table and read at every query.
//!
//! All the data can be collected again, so a database which is broken or of another version is
//! removed, and what could not be saved is collected again.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use chrono::DateTime;
use chrono_jst::Jst;
use indexmap::IndexMap;
use rusqlite::Connection;
use rusqlite::OptionalExtension;
use rusqlite::Transaction;
use rusqlite::TransactionBehavior;
use rusqlite::params;

use super::EpgProgram;
use super::EpgSchedule;
use super::EpgSegment;
use crate::config::SqliteConfig;
use crate::models::Eid;
use crate::models::MirakurunProgram;
use crate::models::ProgramId;
use crate::models::ServiceId;
use crate::sqlite::Arch;
use crate::sqlite::Database;
use crate::sqlite::Error;
use crate::sqlite::Result;

/// Stored in `PRAGMA user_version`.
const VERSION: i64 = 3;

const SCHEMA: &str = "
CREATE TABLE segments (
    service_id INTEGER NOT NULL,
    unit INTEGER NOT NULL,
    segment INTEGER NOT NULL,
    data TEXT NOT NULL,
    PRIMARY KEY (service_id, unit, segment)
) STRICT;
CREATE TABLE meta (key TEXT PRIMARY KEY) STRICT;
";

// The time in milliseconds after which every program of the service is known, if the last
// collection has received every section.
const COVERAGE_SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS coverage (
    service_id INTEGER PRIMARY KEY,
    complete_from INTEGER NOT NULL
) STRICT;
";

// `seq` is the order of the programs of a service.  `api` is the JSON which the web API returns,
// so that it doesn't have to be made for each request.  It depends on the code, so it has to be
// remade when the conversion is changed.
const PROGRAMS_SCHEMA: &str = "
CREATE TABLE programs (
    program_id INTEGER PRIMARY KEY,
    service_id INTEGER NOT NULL,
    seq INTEGER NOT NULL,
    data TEXT NOT NULL,
    api TEXT NOT NULL
) STRICT;
CREATE INDEX programs_service_id ON programs (service_id, seq);
";

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) struct SegmentKey {
    pub service_id: ServiceId,
    pub unit: usize,
    pub segment: usize,
}

#[derive(Clone)]
pub(super) struct Store {
    db: Database,
    // Reads many services, which takes long, on its own thread so that the other reads don't have
    // to wait for it.
    bulk: Database,
}

impl Store {
    pub fn open(path: &Path, config: &SqliteConfig) -> Result<Self> {
        let arch = match db_arch().as_str() {
            "d3" => {
                // `cache_size` is the total of all the connections of both.
                let config = SqliteConfig {
                    cache_size: config.cache_size / 2,
                    ..config.clone()
                };
                let db = Database::open_with(path, &config, migrate)?;
                let bulk = Database::open_with(path, &config, migrate)?;
                return Ok(Store { db, bulk });
            }
            "rw" => Arch::Split,
            "one" => Arch::Single,
            _ => Arch::Blocking,
        };
        let db = Database::open_arch(path, config, migrate, arch)?;
        let bulk = db.clone();
        Ok(Store { db, bulk })
    }

    /// Used while `cache_dir` is not specified or the file cannot be used.
    pub fn open_in_memory(config: &SqliteConfig) -> Result<Self> {
        let db = Database::open_in_memory(config, migrate)?;
        let bulk = db.clone();
        Ok(Store { db, bulk })
    }

    /// Removes the rows of the services which are not in `service_ids`.
    pub async fn retain_services(&self, service_ids: Vec<ServiceId>) -> Result<()> {
        self.db
            .write(move |tx| {
                let ids = service_ids
                    .iter()
                    .map(|id| id.value() as i64)
                    .collect::<Vec<_>>();
                let ids = serde_json::to_string(&ids).map_err(to_sql_error)?;
                for table in ["segments", "programs", "coverage"] {
                    let sql = format!(
                        "DELETE FROM {table} WHERE service_id NOT IN \
                         (SELECT value FROM json_each(?1))"
                    );
                    tx.execute(&sql, [&ids])?;
                }
                Ok(())
            })
            .await
    }

    /// Services which have programs.
    pub async fn program_service_ids(&self) -> Result<Vec<ServiceId>> {
        self.db
            .read(|tx| {
                tx.prepare("SELECT DISTINCT service_id FROM programs")?
                    .query_map([], |row| Ok(ServiceId::from(row.get::<_, i64>(0)? as u64)))?
                    .collect()
            })
            .await
    }

    pub async fn programs(&self, service_id: ServiceId) -> Result<IndexMap<Eid, EpgProgram>> {
        self.db.read(move |tx| read_programs(tx, service_id)).await
    }

    /// The programs of the services in the order of `service_ids`, read in one transaction.
    pub async fn programs_of_services(
        &self,
        service_ids: Vec<ServiceId>,
    ) -> Result<Vec<Arc<IndexMap<Eid, EpgProgram>>>> {
        self.bulk
            .read(move |tx| {
                service_ids
                    .iter()
                    .map(|service_id| read_programs(tx, *service_id).map(Arc::new))
                    .collect()
            })
            .await
    }

    /// The JSON array of the programs of the services in the order of `service_ids`, which is made
    /// without parsing the programs.
    pub async fn programs_json(&self, service_ids: Vec<ServiceId>) -> Result<Vec<u8>> {
        let db = if service_ids.len() > 1 {
            &self.bulk
        } else {
            &self.db
        };
        db.read(move |tx| {
            let mut json = JsonArray::new();
            let mut stmt = tx.prepare_cached(&format!(
                "SELECT {} FROM programs WHERE service_id = ?1 ORDER BY seq",
                api_column()
            ))?;
            for service_id in service_ids.iter() {
                let mut rows = stmt.query([service_id.value() as i64])?;
                while let Some(row) = rows.next()? {
                    json.push(&api_json(row.get_ref(0)?.as_str()?)?);
                }
            }
            Ok(json.finish())
        })
        .await
    }

    pub async fn program_json(&self, program_id: ProgramId) -> Result<Option<Vec<u8>>> {
        self.db
            .read(move |tx| {
                tx.prepare_cached(&format!(
                    "SELECT {} FROM programs WHERE program_id = ?1",
                    api_column()
                ))?
                .query_row([program_id.value() as i64], |row| {
                    Ok(api_json(row.get_ref(0)?.as_str()?)?.into_owned())
                })
                .optional()
            })
            .await
    }

    /// The programs of the IDs which exist, read in one transaction.
    pub async fn programs_by_ids(
        &self,
        program_ids: Vec<ProgramId>,
    ) -> Result<HashMap<ProgramId, EpgProgram>> {
        self.db
            .read(move |tx| {
                let mut stmt =
                    tx.prepare_cached("SELECT data FROM programs WHERE program_id = ?1")?;
                let mut programs = HashMap::new();
                for program_id in program_ids.into_iter() {
                    let program = stmt
                        .query_row([program_id.value() as i64], |row| {
                            parse_program(row.get_ref(0)?.as_str()?)
                        })
                        .optional()?;
                    if let Some(program) = program {
                        programs.insert(program_id, program);
                    }
                }
                Ok(programs)
            })
            .await
    }

    pub async fn program(&self, program_id: ProgramId) -> Result<Option<EpgProgram>> {
        self.db
            .read(move |tx| {
                tx.prepare_cached("SELECT data FROM programs WHERE program_id = ?1")?
                    .query_row([program_id.value() as i64], |row| {
                        parse_program(row.get_ref(0)?.as_str()?)
                    })
                    .optional()
            })
            .await
    }

    /// Returns an empty schedule if the service has no rows.
    pub async fn load(&self, service_id: ServiceId) -> Result<EpgSchedule> {
        self.db
            .read(move |tx| {
                let mut schedule = EpgSchedule::new(service_id);
                let mut stmt = tx.prepare_cached(
                    "SELECT unit, segment, data FROM segments WHERE service_id = ?1",
                )?;
                let mut rows = stmt.query([service_id.value() as i64])?;
                while let Some(row) = rows.next()? {
                    let unit: usize = row.get::<_, i64>(0)? as usize;
                    let segment: usize = row.get::<_, i64>(1)? as usize;
                    let data = row.get_ref(2)?.as_str()?;
                    let data: EpgSegment = match serde_json::from_str(data) {
                        Ok(data) => data,
                        Err(err) => {
                            tracing::warn!(%err, %service_id, unit, segment, "Ignore a broken row");
                            continue;
                        }
                    };
                    let slot = schedule
                        .units
                        .get_mut(unit)
                        .and_then(|unit| unit.segments.get_mut(segment));
                    if let Some(slot) = slot {
                        *slot = data;
                    }
                }
                Ok(schedule)
            })
            .await
    }

    /// See `COVERAGE_SCHEMA`.
    pub async fn complete_from(&self, service_id: ServiceId) -> Result<Option<DateTime<Jst>>> {
        self.db
            .read(move |tx| {
                let millis: Option<i64> = tx
                    .prepare_cached("SELECT complete_from FROM coverage WHERE service_id = ?1")?
                    .query_row([service_id.value() as i64], |row| row.get(0))
                    .optional()?;
                Ok(millis
                    .and_then(DateTime::from_timestamp_millis)
                    .map(|time| time.with_timezone(&Jst)))
            })
            .await
    }

    /// Writes the changed segments of a schedule, its programs if `programs` is set, and what the
    /// collection has covered, in one transaction.
    pub async fn save(
        &self,
        schedule: Arc<EpgSchedule>,
        segments: Vec<SegmentKey>,
        programs: bool,
        complete_from: Option<DateTime<Jst>>,
    ) -> Result<()> {
        self.db
            .write(move |tx| {
                if programs {
                    write_programs(tx, &schedule)?;
                }
                let service_id = schedule.service_id.value() as i64;
                for &unit in schedule.dropped_units.iter() {
                    tx.prepare_cached("DELETE FROM segments WHERE service_id = ?1 AND unit = ?2")?
                        .execute(params![service_id, unit as i64])?;
                }
                match complete_from {
                    Some(from) => tx
                        .prepare_cached(
                            "INSERT OR REPLACE INTO coverage (service_id, complete_from) \
                             VALUES (?1, ?2)",
                        )?
                        .execute(params![service_id, from.timestamp_millis()])?,
                    None => tx
                        .prepare_cached("DELETE FROM coverage WHERE service_id = ?1")?
                        .execute([service_id])?,
                };
                let mut upsert = tx.prepare_cached(
                    "INSERT INTO segments (service_id, unit, segment, data) \
                     VALUES (?1, ?2, ?3, ?4) \
                     ON CONFLICT DO UPDATE SET data = excluded.data",
                )?;
                for key in segments.iter() {
                    // Serialized one by one, so that only one of them is in memory.
                    let data =
                        serde_json::to_string(&schedule.units[key.unit].segments[key.segment])
                            .map_err(|err| {
                                rusqlite::Error::ToSqlConversionFailure(Box::new(err))
                            })?;
                    upsert.execute(params![
                        key.service_id.value() as i64,
                        key.unit as i64,
                        key.segment as i64,
                        data,
                    ])?;
                }
                Ok(())
            })
            .await
    }
}

/// How the database of the EPG is used: `d3`, `rw`, `one`, `blocking` or `actor`.  The
/// environment variable is only for measuring (#94).
pub(super) fn db_arch() -> String {
    std::env::var("MIRAKC_EPG_DB_ARCH").unwrap_or_else(|_| "d3".to_string())
}

fn read_programs(
    tx: &Transaction<'_>,
    service_id: ServiceId,
) -> rusqlite::Result<IndexMap<Eid, EpgProgram>> {
    let mut stmt =
        tx.prepare_cached("SELECT data FROM programs WHERE service_id = ?1 ORDER BY seq")?;
    let mut rows = stmt.query([service_id.value() as i64])?;
    let mut programs = IndexMap::new();
    while let Some(row) = rows.next()? {
        let program = parse_program(row.get_ref(0)?.as_str()?)?;
        programs.insert(program.id.eid(), program);
    }
    Ok(programs)
}

/// Only for measuring (#145, #120): makes the JSON of the web API from `data` on each read,
/// without the derived column `api`.
fn no_api() -> bool {
    static NO_API: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var_os("MIRAKC_EPG_NO_API").is_some());
    *NO_API
}

fn api_column() -> &'static str {
    if no_api() { "data" } else { "api" }
}

fn api_json(text: &str) -> rusqlite::Result<std::borrow::Cow<'_, [u8]>> {
    if no_api() {
        let json = program_json(&parse_program(text)?).map_err(to_sql_error)?;
        Ok(json.into())
    } else {
        Ok(text.as_bytes().into())
    }
}

/// The JSON of a program which the web API returns.
pub(super) fn program_json(program: &EpgProgram) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(&MirakurunProgram::from(program.clone()))
}

/// Builds a JSON array from the JSON of the elements.
pub(super) struct JsonArray(Vec<u8>);

impl JsonArray {
    pub fn new() -> Self {
        JsonArray(vec![b'['])
    }

    pub fn push(&mut self, element: &[u8]) {
        if self.0.len() > 1 {
            self.0.push(b',');
        }
        self.0.extend_from_slice(element);
    }

    pub fn finish(mut self) -> Vec<u8> {
        self.0.push(b']');
        self.0
    }
}

fn to_sql_error(err: serde_json::Error) -> rusqlite::Error {
    rusqlite::Error::ToSqlConversionFailure(Box::new(err))
}

// Only the programs which differ from the saved ones are written.
fn write_programs(tx: &Transaction<'_>, schedule: &EpgSchedule) -> rusqlite::Result<()> {
    let mut saved: HashMap<i64, (i64, String)> = tx
        .prepare_cached("SELECT program_id, seq, data FROM programs WHERE service_id = ?1")?
        .query_map([schedule.service_id.value() as i64], |row| {
            Ok((row.get(0)?, (row.get(1)?, row.get(2)?)))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut upsert = tx.prepare_cached(
        "INSERT INTO programs (program_id, service_id, seq, data, api) \
         VALUES (?1, ?2, ?3, ?4, ?5) \
         ON CONFLICT DO UPDATE SET seq = excluded.seq, data = excluded.data, api = excluded.api",
    )?;
    for (seq, program) in schedule.programs.values().enumerate() {
        let program_id = program.id.value() as i64;
        let seq = seq as i64;
        let data = serde_json::to_string(program).map_err(to_sql_error)?;
        // Parsed only if the text differs, because the order of the keys of a map in JSON is not
        // stable.
        if let Some((saved_seq, saved_data)) = saved.remove(&program_id) {
            if saved_seq == seq
                && (saved_data == data
                    || parse_program(&saved_data).is_ok_and(|saved| saved == *program))
            {
                continue;
            }
        }
        let api = if no_api() {
            Vec::new()
        } else {
            program_json(program).map_err(to_sql_error)?
        };
        let api = String::from_utf8(api).expect("JSON is UTF-8");
        upsert.execute(params![
            program_id,
            schedule.service_id.value() as i64,
            seq,
            data,
            api
        ])?;
    }
    let mut delete = tx.prepare_cached("DELETE FROM programs WHERE program_id = ?1")?;
    for program_id in saved.keys() {
        delete.execute([program_id])?;
    }
    Ok(())
}

fn parse_program(data: &str) -> rusqlite::Result<EpgProgram> {
    serde_json::from_str(data).map_err(|err| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(err))
    })
}

fn migrate(conn: &mut Connection) -> Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
    match version {
        // The table has been added without changing the version, which is enough for a PoC.
        VERSION => tx.execute_batch(COVERAGE_SCHEMA)?,
        0 => {
            tx.execute_batch(COVERAGE_SCHEMA)?;
            tx.execute_batch(SCHEMA)?;
            tx.execute_batch(PROGRAMS_SCHEMA)?;
        }
        _ => return Err(Error::UnsupportedSchema(version)),
    }
    tx.pragma_update(None, "user_version", VERSION)?;
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
impl Store {
    /// Puts programs without sections, for the stubs.
    pub async fn insert_programs(&self, programs: IndexMap<Eid, EpgProgram>) -> Result<()> {
        self.db
            .write(move |tx| {
                for (seq, program) in programs.values().enumerate() {
                    let api = program_json(program).map_err(to_sql_error)?;
                    tx.execute(
                        "INSERT OR REPLACE INTO programs \
                         (program_id, service_id, seq, data, api) VALUES (?1, ?2, ?3, ?4, ?5)",
                        params![
                            program.id.value() as i64,
                            ServiceId::from(program.id).value() as i64,
                            seq as i64,
                            serde_json::to_string(program).map_err(to_sql_error)?,
                            String::from_utf8(api).expect("JSON is UTF-8"),
                        ],
                    )?;
                }
                Ok(())
            })
            .await
    }
}
