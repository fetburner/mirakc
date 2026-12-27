//! Keeps recording schedules, their history and records in the database.
//!
//! The collections in memory, [`Schedules`] and [`History`], are what mirakc works on.  They
//! remember what has been changed, and [`Store::save`] writes only those rows together with the
//! changed records in one transaction.  Changes stay pending until they are committed, so a failed
//! saving can be retried.
//!
//! Records are not kept in memory.  They are read from the database when they are needed.

use std::collections::HashMap;
use std::collections::HashSet;
use std::ops::Deref;
use std::path::PathBuf;

use chrono::DateTime;
use chrono::Duration;
use chrono_jst::Jst;
use rusqlite::OptionalExtension;
use rusqlite::Transaction;
use rusqlite::params;

use super::MAX_HISTORY_RETAIN_HOURS;
use super::Record;
use super::RecordId;
use super::RecordingSchedule;
use super::RecordingScheduleState;
use super::RecordingStatus;
use crate::config::Config;
use crate::models::ProgramId;
use crate::models::ServiceId;
use crate::sqlite::Database;

pub fn make_database_path(config: &Config) -> Option<PathBuf> {
    config
        .recording
        .basedir
        .as_ref()
        .map(|basedir| basedir.join("mirakc.sqlite3"))
}

/// The database is the only complete list of the schedules which have not been done.  Those which
/// start within this time are kept in memory, so that they are recorded even if the database cannot
/// be read.
pub(super) const SCHEDULE_HORIZON_HOURS: i64 = 24;

/// Schedules in memory: recording ones, ones which start soon, ones which have not been saved, and
/// ones being worked on.
///
/// It can be read as a `HashMap`.  All the changes have to be made through its own methods, which
/// remember the program IDs to be saved.
#[derive(Default)]
pub(super) struct Schedules {
    map: HashMap<ProgramId, RecordingSchedule>,
    changed: HashSet<ProgramId>,
}

impl Deref for Schedules {
    type Target = HashMap<ProgramId, RecordingSchedule>;

    fn deref(&self) -> &Self::Target {
        &self.map
    }
}

impl Schedules {
    pub fn insert(&mut self, program_id: ProgramId, schedule: RecordingSchedule) {
        self.changed.insert(program_id);
        self.map.insert(program_id, schedule);
    }

    pub fn remove(&mut self, program_id: &ProgramId) -> Option<RecordingSchedule> {
        let schedule = self.map.remove(program_id);
        if schedule.is_some() {
            self.changed.insert(*program_id);
        }
        schedule
    }

    pub fn get_mut(&mut self, program_id: &ProgramId) -> Option<&mut RecordingSchedule> {
        let schedule = self.map.get_mut(program_id);
        if schedule.is_some() {
            self.changed.insert(*program_id);
        }
        schedule
    }

    pub fn take_all(&mut self) -> Vec<RecordingSchedule> {
        self.changed.extend(self.map.keys().copied());
        std::mem::take(&mut self.map).into_values().collect()
    }

    /// Adds a schedule which is already in the database, unless the one in memory is newer.
    fn insert_saved(&mut self, schedule: RecordingSchedule) {
        let program_id = schedule.program.id;
        // A changed one which is not in the map has been removed.
        if !self.changed.contains(&program_id) {
            self.map.entry(program_id).or_insert(schedule);
        }
    }

    /// Drops the saved schedules which don't have to be in memory.
    pub fn evict(&mut self, now: DateTime<Jst>) {
        let horizon = schedule_horizon(now);
        let changed = &self.changed;
        self.map.retain(|program_id, schedule| {
            changed.contains(program_id)
                || schedule.is_recording()
                || schedule.program.start_at.unwrap() <= horizon
        });
    }
}

fn schedule_horizon(now: DateTime<Jst>) -> DateTime<Jst> {
    now + Duration::try_hours(SCHEDULE_HORIZON_HOURS).unwrap()
}

/// Which schedules to read from the database into memory.
pub(super) enum Selection {
    /// Recording ones and ones which start soon.
    Near(DateTime<Jst>),
    Program(ProgramId),
    Service(ServiceId),
    All,
}

/// The changes to the history which have not been saved.  The history itself is in the database
/// only.
#[derive(Default)]
pub(super) struct History {
    changes: Vec<HistoryChange>,
}

enum HistoryChange {
    Add(Box<RecordingSchedule>),
    Clear,
}

impl History {
    pub fn push(&mut self, schedule: RecordingSchedule) {
        debug_assert!(matches!(
            schedule.state,
            RecordingScheduleState::Finished | RecordingScheduleState::Failed
        ));
        self.changes.push(HistoryChange::Add(Box::new(schedule)));
    }

    /// Cancels the last [`History::push`] if it's of the program and has not been saved.
    pub fn discard_last(&mut self, program_id: ProgramId) {
        if let Some(HistoryChange::Add(schedule)) = self.changes.last() {
            if schedule.program.id == program_id {
                self.changes.pop();
            }
        }
    }

    /// Removes all the entries.  Use [`History::cancel_clear`] if the removal cannot be saved.
    pub fn clear(&mut self) {
        self.changes.push(HistoryChange::Clear);
    }

    pub fn cancel_clear(&mut self) {
        let change = self.changes.pop();
        debug_assert!(matches!(change, Some(HistoryChange::Clear)));
    }

    /// Applies the changes which have not been saved to the entries read from the database.
    pub fn apply(&self, entries: &mut Vec<RecordingSchedule>, until: DateTime<Jst>) {
        for change in self.changes.iter() {
            match change {
                HistoryChange::Add(schedule) => {
                    if schedule.program.start_at.unwrap() > until {
                        entries.push(schedule.as_ref().clone());
                    }
                }
                HistoryChange::Clear => entries.clear(),
            }
        }
    }
}

/// Entries of programs which started at this time or before are expired.
pub(super) fn history_expiry(now: DateTime<Jst>) -> DateTime<Jst> {
    now - Duration::try_hours(MAX_HISTORY_RETAIN_HOURS).unwrap()
}

#[derive(Debug, thiserror::Error)]
pub(super) enum StoreError {
    #[error(transparent)]
    Database(#[from] crate::sqlite::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("The database could not be opened or read at startup")]
    Unavailable,
}

#[derive(Default)]
enum State {
    #[default]
    NotOpened,
    Open(Database),
    /// Nothing is written to a database which could not be read.
    Unavailable,
}

/// The database.  Nothing is stored unless `recording.basedir` is set.
#[derive(Default)]
pub(super) struct Store {
    state: State,
}

impl Store {
    /// Reads the selected schedules into memory.
    pub async fn load(
        &mut self,
        config: &Config,
        schedules: &mut Schedules,
        selection: Selection,
    ) -> Result<(), StoreError> {
        let db = match self.database(config)? {
            Some(db) => db,
            None => return Ok(()),
        };

        let (condition, values) = match selection {
            Selection::Near(now) => (
                "state = 'recording' OR start_at <= ?1",
                vec![schedule_horizon(now).timestamp_millis()],
            ),
            Selection::Program(program_id) => ("program_id = ?1", vec![to_key(program_id)]),
            Selection::Service(service_id) => (
                "program_id BETWEEN ?1 AND ?2",
                vec![
                    to_key(ProgramId::first_of(service_id)),
                    to_key(ProgramId::last_of(service_id)),
                ],
            ),
            Selection::All => ("TRUE", vec![]),
        };
        let sql = format!("SELECT data FROM schedules WHERE {condition}");
        let saved = db.read(move |tx| select_with(tx, &sql, values)).await?;

        for schedule in parse(saved) {
            schedules.insert_saved(schedule);
        }
        Ok(())
    }

    /// The saved schedules in the order of recording.
    pub async fn schedules(
        &mut self,
        config: &Config,
    ) -> Result<Vec<RecordingSchedule>, StoreError> {
        let db = self.records_database(config)?;
        let data = db
            .read(|tx| {
                select(
                    tx,
                    "SELECT data FROM schedules ORDER BY start_at, priority DESC, program_id",
                )
            })
            .await?;
        Ok(parse(data).collect())
    }

    /// The services which have saved schedules.
    pub async fn service_ids(&mut self, config: &Config) -> Result<Vec<ServiceId>, StoreError> {
        let db = match self.database(config)? {
            Some(db) => db,
            None => return Ok(vec![]),
        };
        let keys = db
            .read(|tx| {
                tx.prepare("SELECT DISTINCT program_id / 100000 * 100000 FROM schedules")?
                    .query_map([], |row| row.get::<_, i64>(0))?
                    .collect::<rusqlite::Result<Vec<_>>>()
            })
            .await?;
        Ok(keys
            .into_iter()
            .map(|key| ServiceId::from(ProgramId::from(key as u64)))
            .collect())
    }

    /// A saved schedule.
    pub async fn schedule(
        &mut self,
        config: &Config,
        program_id: ProgramId,
    ) -> Result<Option<RecordingSchedule>, StoreError> {
        let db = self.records_database(config)?;
        let key = to_key(program_id);
        let data = db
            .read(move |tx| {
                select_with(
                    tx,
                    "SELECT data FROM schedules WHERE program_id = ?1",
                    vec![key],
                )
            })
            .await?;
        Ok(parse(data).next())
    }

    /// The saved entries of the history which have not expired, oldest first.
    pub async fn history(
        &mut self,
        config: &Config,
        until: DateTime<Jst>,
    ) -> Result<Vec<RecordingSchedule>, StoreError> {
        let db = match self.database(config)? {
            Some(db) => db,
            None => return Ok(vec![]),
        };
        let until = until.timestamp_millis();
        let data = db
            .read(move |tx| {
                let mut stmt =
                    tx.prepare("SELECT data FROM history WHERE start_at > ?1 ORDER BY id")?;
                let data = stmt
                    .query_map([until], |row| row.get(0))?
                    .collect::<rusqlite::Result<Vec<String>>>()?;
                Ok(data)
            })
            .await?;
        Ok(parse(data).collect())
    }

    /// Writes the pending changes and `records` in one transaction.  Returns the number of rows
    /// written.
    pub async fn save(
        &mut self,
        config: &Config,
        schedules: &mut Schedules,
        history: &mut History,
        records: &[&Record],
    ) -> Result<usize, StoreError> {
        if schedules.changed.is_empty() && history.changes.is_empty() && records.is_empty() {
            return Ok(0);
        }

        let db = match self.database(config)? {
            Some(db) => db,
            None => {
                schedules.changed.clear();
                history.changes.clear();
                return Ok(0);
            }
        };

        let mut upserted = vec![];
        let mut deleted = vec![];
        for &program_id in schedules.changed.iter() {
            match schedules.map.get(&program_id) {
                Some(schedule) => upserted.push(Row::new(schedule)?),
                None => deleted.push(to_key(program_id)),
            }
        }
        let history_changes = history
            .changes
            .iter()
            .map(|change| {
                Ok(match change {
                    HistoryChange::Add(schedule) => HistoryOp::Add(Row::new(schedule)?),
                    HistoryChange::Clear => HistoryOp::Clear,
                })
            })
            .collect::<Result<Vec<_>, serde_json::Error>>()?;

        let records = records
            .iter()
            .map(|record| RecordRow::new(record))
            .collect::<Result<Vec<_>, serde_json::Error>>()?;

        let history_until = history_expiry(Jst::now()).timestamp_millis();
        let rows = db
            .write(move |tx| {
                let rows = write(tx, &upserted, &deleted, &history_changes, history_until)?;
                Ok(rows + write_records(tx, &records)?)
            })
            .await?;

        schedules.changed.clear();
        history.changes.clear();
        Ok(rows)
    }

    /// Calls `f` with the ID and the JSON data of each record, in the order of the IDs, and
    /// collects what it returns.
    ///
    /// `f` is called while the rows are read, on the thread which reads the database, so that the
    /// data of all the records are never kept in memory at once.
    pub async fn scan_records<T, F>(
        &mut self,
        config: &Config,
        mut f: F,
    ) -> Result<Vec<T>, StoreError>
    where
        T: Send + 'static,
        F: FnMut(String, &str) -> Option<T> + Send + 'static,
    {
        let db = self.records_database(config)?;
        let items = db
            .read(move |tx| {
                let mut stmt = tx.prepare("SELECT id, data FROM records ORDER BY id")?;
                let mut rows = stmt.query([])?;
                let mut items = vec![];
                while let Some(row) = rows.next()? {
                    items.extend(f(row.get(0)?, row.get_ref(1)?.as_str()?));
                }
                Ok(items)
            })
            .await?;
        Ok(items)
    }

    /// The JSON data of a record.
    pub async fn record(
        &mut self,
        config: &Config,
        id: &RecordId,
    ) -> Result<Option<String>, StoreError> {
        let db = self.records_database(config)?;
        let id = id.value().to_string();
        let data = db
            .read(move |tx| {
                tx.query_row("SELECT data FROM records WHERE id = ?1", [id], |row| {
                    row.get(0)
                })
                .optional()
            })
            .await?;
        Ok(data)
    }

    /// The JSON data of the record of a program which started last.
    pub async fn latest_record(
        &mut self,
        config: &Config,
        program_id: ProgramId,
    ) -> Result<Option<String>, StoreError> {
        let db = self.records_database(config)?;
        let program_id = to_key(program_id);
        let data = db
            .read(move |tx| {
                tx.query_row(
                    "SELECT data FROM records WHERE program_id = ?1 \
                     ORDER BY start_time DESC LIMIT 1",
                    [program_id],
                    |row| row.get(0),
                )
                .optional()
            })
            .await?;
        Ok(data)
    }

    /// The JSON data of the records in the `recording` status.
    pub async fn recording_records(&mut self, config: &Config) -> Result<Vec<String>, StoreError> {
        let db = self.records_database(config)?;
        let data = db
            .read(|tx| select(tx, "SELECT data FROM records WHERE status = 'recording'"))
            .await?;
        Ok(data)
    }

    /// Writes `record` only if it has not been removed.  Returns `true` if it's written.
    pub async fn update_record(
        &mut self,
        config: &Config,
        record: &Record,
    ) -> Result<bool, StoreError> {
        let db = self.records_database(config)?;
        let row = RecordRow::new(record)?;
        let rows = db
            .write(move |tx| {
                tx.execute(
                    "UPDATE records SET status = ?2, data = ?3 WHERE id = ?1",
                    params![row.id, row.status, row.data],
                )
            })
            .await?;
        Ok(rows > 0)
    }

    pub async fn delete_record(
        &mut self,
        config: &Config,
        id: &RecordId,
    ) -> Result<(), StoreError> {
        let db = self.records_database(config)?;
        let id = id.value().to_string();
        db.write(move |tx| tx.execute("DELETE FROM records WHERE id = ?1", [id]))
            .await?;
        Ok(())
    }

    /// The names of the JSON files which have been imported.
    pub async fn imported(&mut self, config: &Config) -> Result<HashSet<String>, StoreError> {
        let db = self.records_database(config)?;
        let names = db.read(|tx| select(tx, "SELECT name FROM imports")).await?;
        Ok(names.into_iter().collect())
    }

    /// Adds what has been read from the JSON files named `names`.  What already exists is kept.
    pub async fn import(
        &mut self,
        config: &Config,
        schedules: &[RecordingSchedule],
        records: &[Record],
        names: Vec<String>,
    ) -> Result<(), StoreError> {
        let db = self.records_database(config)?;
        let (done, not_done): (Vec<_>, Vec<_>) = schedules.iter().partition(|s| s.is_done());
        let history = done
            .into_iter()
            .map(Row::new)
            .collect::<Result<Vec<_>, _>>()?;
        let schedules = not_done
            .into_iter()
            .map(Row::new)
            .collect::<Result<Vec<_>, _>>()?;
        let records = records
            .iter()
            .map(RecordRow::new)
            .collect::<Result<Vec<_>, _>>()?;
        db.write(move |tx| {
            import(tx, &schedules, &history, &records, &names)?;
            #[cfg(test)]
            test_hooks::kill_before_commit();
            Ok(())
        })
        .await?;
        Ok(())
    }

    pub async fn close(&mut self) {
        if let State::Open(ref db) = self.state {
            db.close().await;
        }
    }

    // The records API is disabled without `recording.basedir`, so the database exists.
    fn records_database(&mut self, config: &Config) -> Result<Database, StoreError> {
        self.database(config)?.ok_or(StoreError::Unavailable)
    }

    fn database(&mut self, config: &Config) -> Result<Option<Database>, StoreError> {
        let path = match make_database_path(config) {
            Some(path) => path,
            None => return Ok(None),
        };
        match self.state {
            State::Open(ref db) => Ok(Some(db.clone())),
            State::Unavailable => Err(StoreError::Unavailable),
            State::NotOpened => {
                // This blocks, but it's done only once, normally while starting up.
                let result = path
                    .parent()
                    .map_or(Ok(()), std::fs::create_dir_all)
                    .map_err(crate::sqlite::Error::from)
                    .and_then(|_| Database::open(&path, &config.sqlite));
                match result {
                    Ok(db) => {
                        self.state = State::Open(db.clone());
                        Ok(Some(db))
                    }
                    Err(err) => {
                        self.state = State::Unavailable;
                        Err(err.into())
                    }
                }
            }
        }
    }
}

/// The values of a row in `schedules` or `history`.
struct Row {
    program_id: i64,
    state: &'static str,
    start_at: Option<i64>,
    priority: i32,
    data: String,
}

impl Row {
    fn new(schedule: &RecordingSchedule) -> serde_json::Result<Self> {
        use RecordingScheduleState::*;
        Ok(Row {
            program_id: to_key(schedule.program.id),
            state: match schedule.state {
                Scheduled => "scheduled",
                Tracking => "tracking",
                Waiting => "waiting",
                Rescheduling => "rescheduling",
                Recording => "recording",
                Finished => "finished",
                Failed => "failed",
            },
            start_at: schedule.program.start_at.map(|t| t.timestamp_millis()),
            priority: schedule.options.priority,
            data: serde_json::to_string(schedule)?,
        })
    }
}

/// The values of a row in `records`.
struct RecordRow {
    id: String,
    program_id: i64,
    status: &'static str,
    start_time: i64,
    data: String,
}

impl RecordRow {
    fn new(record: &Record) -> serde_json::Result<Self> {
        Ok(RecordRow {
            id: record.id.value().to_string(),
            program_id: to_key(record.program.id),
            status: match record.recording_status {
                RecordingStatus::Recording => "recording",
                RecordingStatus::Finished => "finished",
                RecordingStatus::Canceled => "canceled",
                RecordingStatus::Failed { .. } => "failed",
            },
            start_time: record.recording_start_time.timestamp_millis(),
            data: serde_json::to_string(record)?,
        })
    }
}

fn write_records(tx: &Transaction<'_>, records: &[RecordRow]) -> rusqlite::Result<usize> {
    // A row which has not changed is not written.
    let mut upsert = tx.prepare(
        "INSERT INTO records (id, program_id, status, start_time, data) \
         VALUES (?1, ?2, ?3, ?4, ?5) \
         ON CONFLICT (id) DO UPDATE SET \
         program_id = excluded.program_id, status = excluded.status, \
         start_time = excluded.start_time, data = excluded.data \
         WHERE data IS NOT excluded.data",
    )?;
    let mut rows = 0;
    for row in records {
        rows += upsert.execute(params![
            row.id,
            row.program_id,
            row.status,
            row.start_time,
            row.data,
        ])?;
    }
    Ok(rows)
}

enum HistoryOp {
    Add(Row),
    Clear,
}

fn to_key(program_id: ProgramId) -> i64 {
    // A program ID is far smaller than `i64::MAX`.
    program_id.value() as i64
}

fn write(
    tx: &Transaction<'_>,
    upserted: &[Row],
    deleted: &[i64],
    history: &[HistoryOp],
    history_until: i64,
) -> rusqlite::Result<usize> {
    let mut rows = 0;

    // A row which has not changed is not written.
    let mut upsert = tx.prepare(
        "INSERT INTO schedules (program_id, state, start_at, priority, data) \
         VALUES (?1, ?2, ?3, ?4, ?5) \
         ON CONFLICT (program_id) DO UPDATE SET \
         state = excluded.state, start_at = excluded.start_at, \
         priority = excluded.priority, data = excluded.data \
         WHERE data IS NOT excluded.data",
    )?;
    for row in upserted {
        rows += upsert.execute(params![
            row.program_id,
            row.state,
            row.start_at,
            row.priority,
            row.data,
        ])?;
    }

    let mut delete = tx.prepare("DELETE FROM schedules WHERE program_id = ?1")?;
    for program_id in deleted {
        rows += delete.execute([program_id])?;
    }

    for op in history {
        rows += match op {
            HistoryOp::Add(row) => tx
                .prepare(
                    "INSERT INTO history (program_id, state, start_at, data) \
                     VALUES (?1, ?2, ?3, ?4)",
                )?
                .execute(params![row.program_id, row.state, row.start_at, row.data])?,
            HistoryOp::Clear => tx.execute("DELETE FROM history", [])?,
        };
    }

    // Expired entries are not listed.  They are removed when another one is added.
    if history.iter().any(|op| matches!(op, HistoryOp::Add(_))) {
        rows += tx
            .prepare("DELETE FROM history WHERE start_at <= ?1")?
            .execute([history_until])?;
    }

    Ok(rows)
}

fn import(
    tx: &Transaction<'_>,
    schedules: &[Row],
    history: &[Row],
    records: &[RecordRow],
    names: &[String],
) -> rusqlite::Result<()> {
    let mut insert = tx.prepare(
        "INSERT OR IGNORE INTO schedules (program_id, state, start_at, priority, data) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;
    for row in schedules {
        insert.execute(params![
            row.program_id,
            row.state,
            row.start_at,
            row.priority,
            row.data,
        ])?;
    }

    let mut insert = tx.prepare(
        "INSERT INTO history (program_id, state, start_at, data) VALUES (?1, ?2, ?3, ?4)",
    )?;
    for row in history {
        insert.execute(params![row.program_id, row.state, row.start_at, row.data])?;
    }

    let mut insert = tx.prepare(
        "INSERT OR IGNORE INTO records (id, program_id, status, start_time, data) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;
    for row in records {
        insert.execute(params![
            row.id,
            row.program_id,
            row.status,
            row.start_time,
            row.data,
        ])?;
    }

    let mut insert = tx.prepare("INSERT OR IGNORE INTO imports (name) VALUES (?1)")?;
    for name in names {
        insert.execute([name])?;
    }
    Ok(())
}

fn select_with(tx: &Transaction<'_>, sql: &str, values: Vec<i64>) -> rusqlite::Result<Vec<String>> {
    let mut stmt = tx.prepare(sql)?;
    stmt.query_map(rusqlite::params_from_iter(values), |row| row.get(0))?
        .collect()
}

fn select(tx: &Transaction<'_>, sql: &str) -> rusqlite::Result<Vec<String>> {
    tx.prepare(sql)?.query_map([], |row| row.get(0))?.collect()
}

// A broken row is skipped.  It stays in the database.
fn parse(rows: Vec<String>) -> impl Iterator<Item = RecordingSchedule> {
    rows.into_iter()
        .filter_map(|data| match serde_json::from_str(&data) {
            Ok(schedule) => Some(schedule),
            Err(err) => {
                tracing::warn!(%err, "Failed to load a schedule, ignore");
                None
            }
        })
}

#[cfg(test)]
mod test_hooks {
    // Kills the process with the transaction of an import left open.
    pub(super) fn kill_before_commit() {
        if std::env::var_os("MIRAKC_TEST_KILL_IMPORT").is_some() {
            // SAFETY: `raise()` has no precondition.
            unsafe { libc::raise(libc::SIGKILL) };
        }
    }
}
