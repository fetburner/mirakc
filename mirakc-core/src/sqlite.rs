//! SQLite is linked in order to evaluate whether mirakc should use it for storage.
//!
//! See docs/sqlite-evaluation.md.  Nothing is stored in SQLite yet.

use rusqlite::Connection;

/// Logs the version and the compile options of the bundled SQLite library.
///
/// This opens and closes an in-memory database, so that the library is actually linked into the
/// binary and its size can be measured.
pub fn log_library_info() {
    match query_library_info() {
        Ok((version, compile_options)) => {
            tracing::info!(sqlite.version = %version, "SQLite is available");
            tracing::debug!(sqlite.compile_options = ?compile_options);
        }
        Err(err) => tracing::error!(%err, "Failed to initialize SQLite"),
    }
}

fn query_library_info() -> rusqlite::Result<(String, Vec<String>)> {
    let conn = Connection::open_in_memory()?;
    let version = conn.query_row("SELECT sqlite_version()", [], |row| row.get(0))?;
    let compile_options = conn
        .prepare("PRAGMA compile_options")?
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    conn.close().map_err(|(_, err)| err)?;
    Ok((version, compile_options))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use test_log::test;

    #[test]
    fn test_open_and_close_database_file() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("test.db");

        let conn = Connection::open(&path).unwrap();
        conn.execute_batch("CREATE TABLE t (v INTEGER); INSERT INTO t VALUES (1);")
            .unwrap();
        conn.close().unwrap();

        let conn = Connection::open(&path).unwrap();
        let v: i64 = conn
            .query_row("SELECT v FROM t", [], |row| row.get(0))
            .unwrap();
        assert_eq!(v, 1);
        conn.close().unwrap();
    }

    #[test]
    fn test_query_library_info() {
        let (version, compile_options) = query_library_info().unwrap();
        assert_eq!(version, rusqlite::version());
        assert!(!compile_options.is_empty());
    }
}
