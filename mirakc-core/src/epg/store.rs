//! Keeps the EIT sections in a database for the configuration C of the evaluation, see
//! docs/sqlite-evaluation.md.
//!
//! A row holds a segment, which is 3 hours of a service, and only the segments which have been
//! changed are written.  The sections of a service are read into memory only while they are
//! collected.  The programs are still kept in memory.
//!
//! All the data can be collected again, so a database which cannot be read is removed.

use std::collections::HashMap;
use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use rusqlite::Connection;
use rusqlite::OptionalExtension;
use rusqlite::TransactionBehavior;
use rusqlite::params;

use super::EpgSchedule;
use super::EpgSegment;
use crate::config::SqliteConfig;
use crate::models::ServiceId;
use crate::sqlite::Database;
use crate::sqlite::Error;
use crate::sqlite::Result;

/// Stored in `PRAGMA user_version`.
const VERSION: i64 = 1;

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

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) struct SegmentKey {
    pub service_id: ServiceId,
    pub unit: usize,
    pub segment: usize,
}

/// What has not been saved yet.
#[derive(Default)]
pub(super) struct Changes {
    pub segments: HashSet<SegmentKey>,
    /// Services whose rows are removed before the segments are written.
    pub removed: HashSet<ServiceId>,
}

#[derive(Clone)]
pub(super) struct Store {
    db: Database,
}

impl Store {
    pub fn open(path: &Path, config: &SqliteConfig) -> Result<Self> {
        let db = Database::open_with(path, config, migrate)?;
        Ok(Store { db })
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

    pub async fn service_ids(&self) -> Result<Vec<ServiceId>> {
        self.db
            .read(|tx| {
                tx.prepare("SELECT DISTINCT service_id FROM segments")?
                    .query_map([], |row| Ok(ServiceId::from(row.get::<_, i64>(0)? as u64)))?
                    .collect()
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

    /// Writes the changed segments of `schedules` in one transaction, and marks the database as
    /// imported.  Segments of the services which are not in `schedules` are ignored.
    pub async fn save(
        &self,
        schedules: HashMap<ServiceId, Arc<EpgSchedule>>,
        segments: Vec<SegmentKey>,
        removed: Vec<ServiceId>,
    ) -> Result<()> {
        self.db
            .write(move |tx| {
                let mut delete = tx.prepare("DELETE FROM segments WHERE service_id = ?1")?;
                for service_id in removed.iter() {
                    delete.execute([service_id.value() as i64])?;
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

fn migrate(conn: &mut Connection) -> Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
    match version {
        VERSION => return Ok(()),
        0 => tx.execute_batch(SCHEMA)?,
        _ => return Err(Error::UnsupportedSchema(version)),
    }
    tx.pragma_update(None, "user_version", VERSION)?;
    tx.commit()?;
    Ok(())
}
