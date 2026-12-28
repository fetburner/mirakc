//! Keeps the EIT sections in a database for the configuration C of the evaluation, see
//! docs/sqlite-evaluation.md.
//!
//! The services and the clocks are also kept here, and the other rows refer to the services, so that
//! SQLite removes them with the service.
//!
//! A row holds a segment, which is 3 hours of a service, and only the segments which have been
//! changed are written.  The sections of a service are read into memory only while they are
//! collected.  The programs made from them are kept in another table and read at every query.
//!
//! All the data can be collected again, so a database which cannot be read is removed.

use std::collections::HashMap;
use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use indexmap::IndexMap;
use rusqlite::Connection;
use rusqlite::OptionalExtension;
use rusqlite::Transaction;
use rusqlite::TransactionBehavior;
use rusqlite::params;

use super::EpgProgram;
use super::EpgSchedule;
use super::EpgSegment;
use super::EpgService;
use crate::config::SqliteConfig;
use crate::models::Clock;
use crate::models::Eid;
use crate::models::MirakurunProgram;
use crate::models::ProgramId;
use crate::models::ServiceId;
use crate::sqlite::Database;
use crate::sqlite::Error;
use crate::sqlite::Result;

/// Stored in `PRAGMA user_version`.
const VERSION: i64 = 4;

// Added in the version 4.  `seq` is the order of the services.
const SERVICES_SCHEMA: &str = "
CREATE TABLE services (
    service_id INTEGER PRIMARY KEY,
    seq INTEGER NOT NULL,
    data TEXT NOT NULL
) STRICT;
CREATE TABLE clocks (
    service_id INTEGER PRIMARY KEY REFERENCES services ON DELETE CASCADE,
    data TEXT NOT NULL
) STRICT;
";

const SEGMENTS_SCHEMA: &str = "
CREATE TABLE segments (
    service_id INTEGER NOT NULL REFERENCES services ON DELETE CASCADE,
    unit INTEGER NOT NULL,
    segment INTEGER NOT NULL,
    data TEXT NOT NULL,
    PRIMARY KEY (service_id, unit, segment)
) STRICT;
";

const META_SCHEMA: &str = "
CREATE TABLE meta (key TEXT PRIMARY KEY) STRICT;
";

// Added in the version 2.  `seq` is the order of the programs of a service.  `api` is the JSON
// which the web API returns, so that it doesn't have to be made for each request.  It depends on
// the code, so it has to be remade when the conversion is changed.
const PROGRAMS_SCHEMA: &str = "
CREATE TABLE programs (
    program_id INTEGER PRIMARY KEY,
    service_id INTEGER NOT NULL REFERENCES services ON DELETE CASCADE,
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

/// The services and their clocks, as they are in memory.
#[derive(Clone)]
pub(super) struct Services {
    pub services: Arc<IndexMap<ServiceId, EpgService>>,
    pub clocks: Arc<HashMap<ServiceId, Clock>>,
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
        // `cache_size` is the total of all the connections of both.
        let config = SqliteConfig {
            cache_size: config.cache_size / 2,
            ..config.clone()
        };
        let db = Database::open_with(path, &config, migrate)?;
        let bulk = Database::open_with(path, &config, migrate)?;
        Ok(Store { db, bulk })
    }

    /// Whether `schedules.json` has been imported, or there was nothing to import.
    pub async fn is_imported(&self) -> Result<bool> {
        self.db
            .read(|tx| {
                let row = tx
                    .query_row(
                        "SELECT key FROM meta WHERE key = 'imported'",
                        [],
                        |_| Ok(()),
                    )
                    .optional()?;
                Ok(row.is_some())
            })
            .await
    }

    /// The services in their order and their clocks.  `None` if `services.json` has not been
    /// imported yet.  Broken rows are ignored.
    pub async fn load_services(&self) -> Result<Option<Services>> {
        self.db
            .read(|tx| {
                let imported = tx
                    .query_row(
                        "SELECT key FROM meta WHERE key = 'services'",
                        [],
                        |_| Ok(()),
                    )
                    .optional()?;
                if imported.is_none() {
                    return Ok(None);
                }
                let services: IndexMap<ServiceId, EpgService> =
                    read_rows(tx, "SELECT service_id, data FROM services ORDER BY seq")?;
                let clocks: HashMap<ServiceId, Clock> =
                    read_rows(tx, "SELECT service_id, data FROM clocks")?;
                Ok(Some(Services {
                    services: Arc::new(services),
                    clocks: Arc::new(clocks),
                }))
            })
            .await
    }

    /// Makes the services and the clocks in the database the same as `services`.  The rows of the
    /// removed services are removed with them.
    pub async fn save_services(&self, services: Services) -> Result<()> {
        self.db.write(move |tx| write_services(tx, &services)).await
    }

    /// Like [`Store::save_services`] for `services.json` and `clocks.json`, or for nothing.
    pub async fn import_services(&self, services: Services) -> Result<()> {
        self.db
            .write(move |tx| {
                write_services(tx, &services)?;
                // Rows made by an older version may refer to no service.
                tx.execute_batch(
                    "DELETE FROM segments WHERE service_id NOT IN (SELECT service_id FROM services);
                     DELETE FROM programs WHERE service_id NOT IN (SELECT service_id FROM services);
                     INSERT OR IGNORE INTO meta (key) VALUES ('services');",
                )
            })
            .await
    }

    pub async fn service_ids(&self) -> Result<Vec<ServiceId>> {
        self.db
            .read(|tx| {
                tx.prepare("SELECT DISTINCT service_id FROM segments")?
                    .query_map([], |row| Ok(ServiceId::from(row.get::<_, i64>(0)? as u64)))?
                    .collect()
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

    /// The programs of the services in the order of `service_ids`, read in one transaction.  The
    /// programs in `unsaved` are returned instead of those in the database.
    pub async fn programs_of_services(
        &self,
        service_ids: Vec<ServiceId>,
        unsaved: HashMap<ServiceId, Arc<IndexMap<Eid, EpgProgram>>>,
    ) -> Result<Vec<Arc<IndexMap<Eid, EpgProgram>>>> {
        self.bulk
            .read(move |tx| {
                service_ids
                    .iter()
                    .map(|service_id| match unsaved.get(service_id) {
                        Some(programs) => Ok(programs.clone()),
                        None => read_programs(tx, *service_id).map(Arc::new),
                    })
                    .collect()
            })
            .await
    }

    /// The JSON array of the programs of the services in the order of `service_ids`, which is made
    /// without parsing the programs.  The programs in `unsaved` are used instead of those in the
    /// database.
    pub async fn programs_json(
        &self,
        service_ids: Vec<ServiceId>,
        unsaved: HashMap<ServiceId, Arc<IndexMap<Eid, EpgProgram>>>,
    ) -> Result<Vec<u8>> {
        let db = if service_ids.len() > 1 {
            &self.bulk
        } else {
            &self.db
        };
        db.read(move |tx| {
            let mut json = JsonArray::new();
            let mut stmt =
                tx.prepare("SELECT api FROM programs WHERE service_id = ?1 ORDER BY seq")?;
            for service_id in service_ids.iter() {
                if let Some(programs) = unsaved.get(service_id) {
                    for program in programs.values() {
                        json.push(&program_json(program).map_err(to_sql_error)?);
                    }
                    continue;
                }
                let mut rows = stmt.query([service_id.value() as i64])?;
                while let Some(row) = rows.next()? {
                    json.push(row.get_ref(0)?.as_str()?.as_bytes());
                }
            }
            Ok(json.finish())
        })
        .await
    }

    pub async fn program_json(&self, program_id: ProgramId) -> Result<Option<Vec<u8>>> {
        self.db
            .read(move |tx| {
                tx.query_row(
                    "SELECT api FROM programs WHERE program_id = ?1",
                    [program_id.value() as i64],
                    |row| Ok(row.get_ref(0)?.as_str()?.as_bytes().to_vec()),
                )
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
                let mut stmt = tx.prepare("SELECT data FROM programs WHERE program_id = ?1")?;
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
                tx.query_row(
                    "SELECT data FROM programs WHERE program_id = ?1",
                    [program_id.value() as i64],
                    |row| parse_program(row.get_ref(0)?.as_str()?),
                )
                .optional()
            })
            .await
    }

    /// Returns an empty schedule if the service has no rows.
    pub async fn load(&self, service_id: ServiceId) -> Result<EpgSchedule> {
        self.db
            .read(move |tx| {
                let mut schedule = EpgSchedule::new(service_id);
                let mut stmt =
                    tx.prepare("SELECT unit, segment, data FROM segments WHERE service_id = ?1")?;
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

    /// Writes `services`, the changed segments of `schedules` and the programs of the services in
    /// `write_programs_of` in one transaction, and marks the database as imported.  Segments of
    /// the services which are not in `schedules` are ignored.
    pub async fn save(
        &self,
        services: Services,
        schedules: HashMap<ServiceId, Arc<EpgSchedule>>,
        segments: Vec<SegmentKey>,
        write_programs_of: HashSet<ServiceId>,
    ) -> Result<()> {
        self.db
            .write(move |tx| {
                // They have to be there before the rows which refer to them, and saving them may
                // have failed.
                write_services(tx, &services)?;
                for schedule in schedules
                    .values()
                    .filter(|schedule| write_programs_of.contains(&schedule.service_id))
                {
                    write_programs(tx, schedule)?;
                }
                let mut upsert = tx.prepare(
                    "INSERT INTO segments (service_id, unit, segment, data) \
                     VALUES (?1, ?2, ?3, ?4) \
                     ON CONFLICT DO UPDATE SET data = excluded.data",
                )?;
                for key in segments.iter() {
                    let Some(schedule) = schedules.get(&key.service_id) else {
                        continue;
                    };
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
                tx.execute("INSERT OR IGNORE INTO meta (key) VALUES ('imported')", [])?;
                Ok(())
            })
            .await
    }
}

fn read_rows<T, C>(tx: &Transaction<'_>, sql: &str) -> rusqlite::Result<C>
where
    T: serde::de::DeserializeOwned,
    C: Default + Extend<(ServiceId, T)>,
{
    let mut stmt = tx.prepare(sql)?;
    let mut rows = stmt.query([])?;
    let mut items = C::default();
    while let Some(row) = rows.next()? {
        let service_id = ServiceId::from(row.get::<_, i64>(0)? as u64);
        match serde_json::from_str(row.get_ref(1)?.as_str()?) {
            Ok(item) => items.extend([(service_id, item)]),
            Err(err) => tracing::warn!(%err, %service_id, "Ignore a broken row"),
        }
    }
    Ok(items)
}

// Only the rows which differ are written.
fn write_services(tx: &Transaction<'_>, services: &Services) -> rusqlite::Result<()> {
    delete_others(tx, "services", services.services.keys())?;
    let mut upsert = tx.prepare(
        "INSERT INTO services (service_id, seq, data) VALUES (?1, ?2, ?3) \
         ON CONFLICT DO UPDATE SET seq = excluded.seq, data = excluded.data \
         WHERE seq != excluded.seq OR data != excluded.data",
    )?;
    for (seq, (service_id, service)) in services.services.iter().enumerate() {
        let data = serde_json::to_string(service).map_err(to_sql_error)?;
        upsert.execute(params![service_id.value() as i64, seq as i64, data])?;
    }

    delete_others(tx, "clocks", services.clocks.keys())?;
    // The clocks may include those of services which have not been scanned.
    let mut upsert = tx.prepare(
        "INSERT INTO clocks (service_id, data) \
         SELECT ?1, ?2 WHERE EXISTS (SELECT 1 FROM services WHERE service_id = ?1) \
         ON CONFLICT DO UPDATE SET data = excluded.data WHERE data != excluded.data",
    )?;
    for (service_id, clock) in services.clocks.iter() {
        let data = serde_json::to_string(clock).map_err(to_sql_error)?;
        upsert.execute(params![service_id.value() as i64, data])?;
    }
    Ok(())
}

fn delete_others<'a>(
    tx: &Transaction<'_>,
    table: &str,
    service_ids: impl Iterator<Item = &'a ServiceId>,
) -> rusqlite::Result<()> {
    let service_ids: Vec<u64> = service_ids.map(|service_id| service_id.value()).collect();
    let service_ids = serde_json::to_string(&service_ids).map_err(to_sql_error)?;
    tx.execute(
        &format!("DELETE FROM {table} WHERE service_id NOT IN (SELECT value FROM json_each(?1))"),
        [service_ids],
    )?;
    Ok(())
}

fn read_programs(
    tx: &Transaction<'_>,
    service_id: ServiceId,
) -> rusqlite::Result<IndexMap<Eid, EpgProgram>> {
    let mut stmt = tx.prepare("SELECT data FROM programs WHERE service_id = ?1 ORDER BY seq")?;
    let mut rows = stmt.query([service_id.value() as i64])?;
    let mut programs = IndexMap::new();
    while let Some(row) = rows.next()? {
        let program = parse_program(row.get_ref(0)?.as_str()?)?;
        programs.insert(program.id.eid(), program);
    }
    Ok(programs)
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
        .prepare("SELECT program_id, seq, data FROM programs WHERE service_id = ?1")?
        .query_map([schedule.service_id.value() as i64], |row| {
            Ok((row.get(0)?, (row.get(1)?, row.get(2)?)))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut upsert = tx.prepare(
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
        let api = program_json(program).map_err(to_sql_error)?;
        let api = String::from_utf8(api).expect("JSON is UTF-8");
        upsert.execute(params![
            program_id,
            schedule.service_id.value() as i64,
            seq,
            data,
            api
        ])?;
    }
    let mut delete = tx.prepare("DELETE FROM programs WHERE program_id = ?1")?;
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
    // A table with a reference is made again, which requires the references to be off.
    conn.pragma_update(None, "foreign_keys", false)?;
    let result = migrate_tables(conn);
    conn.pragma_update(None, "foreign_keys", true)?;
    result
}

fn migrate_tables(conn: &mut Connection) -> Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
    match version {
        VERSION => return Ok(()),
        0 => {
            tx.execute_batch(SERVICES_SCHEMA)?;
            tx.execute_batch(SEGMENTS_SCHEMA)?;
            tx.execute_batch(META_SCHEMA)?;
            tx.execute_batch(PROGRAMS_SCHEMA)?;
        }
        // The programs are made again from the sections.
        1..=3 => {
            tx.execute_batch(SERVICES_SCHEMA)?;
            tx.execute_batch("ALTER TABLE segments RENAME TO old_segments")?;
            tx.execute_batch(SEGMENTS_SCHEMA)?;
            tx.execute_batch(
                "INSERT INTO segments SELECT * FROM old_segments;
                 DROP TABLE old_segments;
                 DROP TABLE IF EXISTS programs;",
            )?;
            tx.execute_batch(PROGRAMS_SCHEMA)?;
        }
        _ => return Err(Error::UnsupportedSchema(version)),
    }
    tx.pragma_update(None, "user_version", VERSION)?;
    tx.commit()?;
    Ok(())
}
