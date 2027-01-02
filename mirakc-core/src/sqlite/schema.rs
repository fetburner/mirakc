use rusqlite::Connection;
use rusqlite::TransactionBehavior;

use super::Error;
use super::Result;

/// Stored in `PRAGMA user_version`.  0 means a new database.
const VERSION: i64 = 2;

// Columns other than `data` exist for searches.  `data` holds the whole object as JSON.
const SCHEMA: &str = "
CREATE TABLE schedules (
    program_id INTEGER PRIMARY KEY,
    state TEXT NOT NULL
        CHECK (state IN ('scheduled', 'tracking', 'waiting', 'rescheduling', 'recording')),
    start_at INTEGER,
    priority INTEGER NOT NULL,
    data TEXT NOT NULL
) STRICT;
CREATE INDEX schedules_state ON schedules (state);
CREATE INDEX schedules_start_at ON schedules (start_at);
CREATE INDEX schedules_priority ON schedules (priority);
-- The schedules which wait for recording, see `RecordingSchedule::is_ready_for_recording()`.
-- The planner prefers `schedules_state` and then sorts, so name this index with `INDEXED BY`.
CREATE INDEX schedules_queue ON schedules (start_at, priority DESC)
    WHERE state IN ('scheduled', 'tracking');

-- Done schedules.  A program can appear more than once.
CREATE TABLE history (
    id INTEGER PRIMARY KEY,
    program_id INTEGER NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('finished', 'failed')),
    start_at INTEGER,
    data TEXT NOT NULL
) STRICT;
CREATE INDEX history_program_id ON history (program_id);
CREATE INDEX history_start_at ON history (start_at);

CREATE TABLE records (
    id TEXT PRIMARY KEY,
    program_id INTEGER NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('recording', 'finished', 'canceled', 'failed')),
    start_time INTEGER NOT NULL,
    data TEXT NOT NULL
) STRICT;
CREATE INDEX records_program_id ON records (program_id);
CREATE INDEX records_status ON records (status);
CREATE INDEX records_start_time ON records (start_time);
";

// Added in the version 2: the JSON files which have been imported.
const IMPORTS_SCHEMA: &str = "
CREATE TABLE imports (name TEXT PRIMARY KEY) STRICT;
";

/// Creates the tables in a new database, or upgrades an old one.
// The tables of the recordings in a file which the EPG shares.  `user_version` belongs to the
// EPG, which is 3 at the newest.
pub(crate) fn migrate_shared(conn: &mut Connection) -> Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version > 3 {
        return Err(Error::UnsupportedSchema(version));
    }
    for schema in [SCHEMA, IMPORTS_SCHEMA] {
        let schema = schema
            .replace("CREATE TABLE ", "CREATE TABLE IF NOT EXISTS ")
            .replace("CREATE INDEX ", "CREATE INDEX IF NOT EXISTS ");
        tx.execute_batch(&schema)?;
    }
    tx.commit()?;
    Ok(())
}

pub(super) fn migrate(conn: &mut Connection) -> Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
    match version {
        VERSION => return Ok(()),
        0 => {
            tx.execute_batch(SCHEMA)?;
            tx.execute_batch(IMPORTS_SCHEMA)?;
        }
        1 => tx.execute_batch(IMPORTS_SCHEMA)?,
        _ => return Err(Error::UnsupportedSchema(version)),
    }
    tx.pragma_update(None, "user_version", VERSION)?;
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert_matches::assert_matches;
    use test_log::test;

    #[test]
    fn test_migrate() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        // Nothing to do for the current version.
        migrate(&mut conn).unwrap();
        assert!(conn.is_autocommit());

        conn.pragma_update(None, "user_version", VERSION + 1)
            .unwrap();
        assert_matches!(
            migrate(&mut conn),
            Err(Error::UnsupportedSchema(version)) => assert_eq!(version, VERSION + 1)
        );
    }

    #[test]
    fn test_upgrade() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(SCHEMA).unwrap();
        conn.pragma_update(None, "user_version", 1).unwrap();
        migrate(&mut conn).unwrap();
        conn.execute("INSERT INTO imports (name) VALUES ('a')", [])
            .unwrap();
    }

    #[test]
    fn test_queue_index() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        let plan: Vec<String> = conn
            .prepare(
                "EXPLAIN QUERY PLAN SELECT program_id FROM schedules INDEXED BY schedules_queue \
                 WHERE state IN ('scheduled', 'tracking') ORDER BY start_at, priority DESC",
            )
            .unwrap()
            .query_map([], |row| row.get("detail"))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        // Read in the order of the queue, without sorting.
        assert_eq!(
            plan,
            ["SCAN schedules USING COVERING INDEX schedules_queue"]
        );
    }

    #[test]
    fn test_states() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        let insert = |sql: &str, state: &str| conn.execute(sql, [state]);
        let schedules = "INSERT INTO schedules (state, priority, data) VALUES (?1, 0, '{}')";
        let history = "INSERT INTO history (program_id, state, data) VALUES (1, ?1, '{}')";
        assert!(insert(schedules, "recording").is_ok());
        assert!(insert(schedules, "finished").is_err());
        assert!(insert(history, "finished").is_ok());
        assert!(insert(history, "recording").is_err());
    }
}
