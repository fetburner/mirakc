//! SQLite is linked in order to evaluate whether mirakc should use it for storage.
//!
//! [`Database`] is the base on which schedules and records are stored.  See
//! docs/sqlite-evaluation.md.
//!
//! SQLite is a synchronous library.  All the calls are made on two dedicated threads, one of which
//! holds the only connection that writes, so that neither a slow write nor a checkpoint blocks the
//! async runtime.

mod blocking;
mod schema;
mod worker;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use rusqlite::Connection;
use rusqlite::OptionalExtension;
use rusqlite::Transaction;
use rusqlite::TransactionBehavior;

use crate::config::SqliteConfig;
use crate::config::SqliteJournalMode;
use crate::config::SqliteSynchronous;
use blocking::Blocking;
use worker::Worker;

/// How the connections of a database are used.  Only for measuring (#94).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Arch {
    /// A writer and a reader, each on its own thread.
    Split,
    /// A connection on a thread.
    Single,
    /// A connection which runs the jobs with `spawn_blocking()`.
    Blocking,
}

#[derive(Clone)]
enum Runner {
    Thread(Arc<Worker>),
    Blocking(Arc<Blocking>),
}

impl Runner {
    async fn run<T, F>(&self, f: F) -> Result<T>
    where
        F: FnOnce(&mut Connection) -> Result<T> + Send + 'static,
        T: Send + 'static,
    {
        match self {
            Runner::Thread(worker) => worker.run(f).await,
            Runner::Blocking(blocking) => blocking.run(f).await,
        }
    }

    async fn shutdown(&self) {
        match self {
            Runner::Thread(worker) => worker.shutdown().await,
            Runner::Blocking(blocking) => blocking.shutdown().await,
        }
    }
}

/// How long a connection waits for a lock held by another one.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("The database is closed")]
    Closed,
    #[error("Unsupported schema version: {0}")]
    UnsupportedSchema(i64),
    #[error("The journal mode cannot be changed, it is still {0}")]
    JournalMode(String),
}

pub type Result<T> = std::result::Result<T, Error>;

/// The values of the PRAGMAs which a connection actually uses.
#[derive(Clone, Debug, PartialEq)]
pub struct Pragmas {
    pub journal_mode: String,
    /// 1: NORMAL, 2: FULL, 3: EXTRA
    pub synchronous: i64,
    /// A negative value is the size in KiB.
    pub cache_size: i64,
    pub mmap_size: i64,
}

impl Pragmas {
    fn query(conn: &Connection) -> rusqlite::Result<Self> {
        let get = |name| conn.pragma_query_value(None, name, |row| row.get::<_, i64>(0));
        Ok(Pragmas {
            journal_mode: conn.pragma_query_value(None, "journal_mode", |row| row.get(0))?,
            synchronous: get("synchronous")?,
            cache_size: get("cache_size")?,
            // A database in memory returns no row.
            mmap_size: get("mmap_size").optional()?.unwrap_or(0),
        })
    }
}

/// A handle of a database.  Clones share the same connections.
#[derive(Clone)]
pub struct Database {
    inner: Arc<Inner>,
}

struct Inner {
    // Fields are dropped in this order.  The writer is closed last, so that it can checkpoint.
    reader: Runner,
    writer: Runner,
    writer_pragmas: Pragmas,
    reader_pragmas: Pragmas,
}

impl Database {
    /// Opens or creates the database.  This blocks, so call it only while starting up.
    ///
    /// The file must be on a local filesystem.
    pub fn open(path: &Path, config: &SqliteConfig) -> Result<Self> {
        Self::open_with(path, config, schema::migrate)
    }

    /// Like [`Database::open`], but `migrate` prepares the tables.  It has to store the version
    /// of them in `PRAGMA user_version`.
    pub(crate) fn open_with(
        path: &Path,
        config: &SqliteConfig,
        migrate: fn(&mut Connection) -> Result<()>,
    ) -> Result<Self> {
        Self::open_arch(path, config, migrate, Arch::Split)
    }

    pub(crate) fn open_arch(
        path: &Path,
        config: &SqliteConfig,
        migrate: fn(&mut Connection) -> Result<()>,
        arch: Arch,
    ) -> Result<Self> {
        // The page cache is shared out between the connections.
        let connections = if arch == Arch::Split { 2 } else { 1 };
        let cache_kib = (config.cache_size / connections / 1024).max(1) as i64;

        let mut writer = Connection::open(path)?;
        writer.busy_timeout(BUSY_TIMEOUT)?;
        set_journal_mode(&writer, config.journal_mode)?;
        set_connection_pragmas(&writer, config, cache_kib)?;
        migrate(&mut writer)?;
        let writer_pragmas = Pragmas::query(&writer)?;

        let (writer, reader, reader_pragmas) = match arch {
            Arch::Split => {
                let reader = Connection::open(path)?;
                reader.busy_timeout(BUSY_TIMEOUT)?;
                set_connection_pragmas(&reader, config, cache_kib)?;
                reader.pragma_update(None, "query_only", true)?;
                let reader_pragmas = Pragmas::query(&reader)?;
                let reader = Runner::Thread(Arc::new(Worker::spawn("sqlite-reader", reader)?));
                let writer = Runner::Thread(Arc::new(Worker::spawn("sqlite-writer", writer)?));
                (writer, reader, reader_pragmas)
            }
            Arch::Single => {
                let writer = Runner::Thread(Arc::new(Worker::spawn("sqlite", writer)?));
                (writer.clone(), writer, writer_pragmas.clone())
            }
            Arch::Blocking => {
                let writer = Runner::Blocking(Arc::new(Blocking::new(writer)));
                (writer.clone(), writer, writer_pragmas.clone())
            }
        };
        tracing::info!(
            ?path,
            ?arch,
            ?writer_pragmas,
            ?reader_pragmas,
            "Opened a database"
        );
        if !is_durable(config) {
            tracing::warn!(
                ?path,
                "A power failure may lose recent commits with these settings"
            );
        }

        Ok(Database {
            inner: Arc::new(Inner {
                reader,
                writer,
                writer_pragmas,
                reader_pragmas,
            }),
        })
    }

    /// Creates a database in memory, which has only one connection.
    pub(crate) fn open_in_memory(
        config: &SqliteConfig,
        migrate: fn(&mut Connection) -> Result<()>,
    ) -> Result<Self> {
        let cache_kib = (config.cache_size / 1024).max(1) as i64;
        let mut conn = Connection::open_in_memory()?;
        set_connection_pragmas(&conn, config, cache_kib)?;
        migrate(&mut conn)?;
        let pragmas = Pragmas::query(&conn)?;
        let worker = Arc::new(Worker::spawn("sqlite-memory", conn)?);
        Ok(Database {
            inner: Arc::new(Inner {
                reader: Runner::Thread(worker.clone()),
                writer: Runner::Thread(worker),
                writer_pragmas: pragmas.clone(),
                reader_pragmas: pragmas,
            }),
        })
    }

    pub fn writer_pragmas(&self) -> &Pragmas {
        &self.inner.writer_pragmas
    }

    pub fn reader_pragmas(&self) -> &Pragmas {
        &self.inner.reader_pragmas
    }

    /// Runs `f` in a transaction.  `Ok` is returned only after the transaction has been committed.
    /// The transaction is rolled back if `f` or the commit fails.
    ///
    /// Once the job has been accepted, it is run even if the returned future is dropped.
    pub async fn write<T, F>(&self, f: F) -> Result<T>
    where
        F: FnOnce(&Transaction<'_>) -> rusqlite::Result<T> + Send + 'static,
        T: Send + 'static,
    {
        self.inner
            .writer
            .run(move |conn| {
                let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
                let value = f(&tx)?;
                if let Err(err) = tx.commit() {
                    if let Err(err) = overwrite_failed_commit(conn) {
                        tracing::warn!(%err, "Failed to overwrite a failed commit");
                    }
                    return Err(err.into());
                }
                Ok(value)
            })
            .await
    }

    /// Runs `f` on a consistent snapshot of the committed data.  It does not wait for writes in
    /// the WAL mode.
    pub async fn read<T, F>(&self, f: F) -> Result<T>
    where
        F: FnOnce(&Transaction<'_>) -> rusqlite::Result<T> + Send + 'static,
        T: Send + 'static,
    {
        self.inner
            .reader
            .run(move |conn| {
                let tx = conn.transaction()?;
                Ok(f(&tx)?)
            })
            .await
    }

    /// Closes the database after the jobs which have been accepted are done.  Jobs sent after
    /// this fail with [`Error::Closed`].
    pub async fn close(&self) {
        self.inner.reader.shutdown().await;
        self.inner.writer.shutdown().await;
    }
}

/// In the WAL mode, a commit which fails in `fdatasync()` leaves its frames in the WAL.  They
/// are ignored while the database is open, but the recovery after a crash would apply them.
///
/// Writing anything overwrites them, even if this write fails in `fdatasync()` too.  A crash
/// before this still brings the failed commit back.
fn overwrite_failed_commit(conn: &Connection) -> rusqlite::Result<()> {
    // Writes the first page, without changing anything.
    let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    conn.pragma_update(None, "user_version", version)
}

fn set_journal_mode(conn: &Connection, mode: SqliteJournalMode) -> Result<()> {
    let requested = match mode {
        SqliteJournalMode::Wal => "wal",
        SqliteJournalMode::Delete => "delete",
    };
    let actual: String =
        conn.pragma_update_and_check(None, "journal_mode", requested, |row| row.get(0))?;
    if actual == requested {
        Ok(())
    } else {
        Err(Error::JournalMode(actual))
    }
}

fn set_connection_pragmas(
    conn: &Connection,
    config: &SqliteConfig,
    cache_kib: i64,
) -> rusqlite::Result<()> {
    let synchronous = match config.synchronous {
        SqliteSynchronous::Normal => "NORMAL",
        SqliteSynchronous::Full => "FULL",
        SqliteSynchronous::Extra => "EXTRA",
    };
    conn.pragma_update(None, "synchronous", synchronous)?;
    conn.pragma_update(None, "cache_size", -cache_kib)?;
    if config.mmap_size > 0 {
        // It returns the value which is actually used.
        let mmap_size = i64::try_from(config.mmap_size).unwrap_or(i64::MAX);
        conn.pragma_update_and_check(None, "mmap_size", mmap_size, |_| Ok(()))?;
    }
    Ok(())
}

/// Whether a committed transaction survives a power failure.
fn is_durable(config: &SqliteConfig) -> bool {
    match config.journal_mode {
        SqliteJournalMode::Wal => config.synchronous != SqliteSynchronous::Normal,
        SqliteJournalMode::Delete => config.synchronous == SqliteSynchronous::Extra,
    }
}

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
    use assert_matches::assert_matches;
    use tempfile::TempDir;
    use test_log::test;
    use tokio::sync::oneshot;

    #[test(tokio::test)]
    async fn test_write_and_read() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("test.db");

        let db = open(&path, SqliteJournalMode::Wal);
        db.write(|tx| insert_record(tx, "1")).await.unwrap();
        assert_eq!(db.read(|tx| count_records(tx)).await.unwrap(), 1);
        db.close().await;

        let db = open(&path, SqliteJournalMode::Wal);
        assert_eq!(db.read(|tx| count_records(tx)).await.unwrap(), 1);
        db.close().await;
    }

    #[test(tokio::test)]
    async fn test_failed_job_is_rolled_back() {
        let temp_dir = TempDir::new().unwrap();
        let db = open(&temp_dir.path().join("test.db"), SqliteJournalMode::Wal);

        let result = db
            .write(|tx| {
                insert_record(tx, "1")?;
                insert_record(tx, "1") // violates the primary key
            })
            .await;
        assert_matches!(result, Err(Error::Sqlite(_)));
        assert_eq!(db.read(|tx| count_records(tx)).await.unwrap(), 0);

        let result = db.read(|tx| insert_record(tx, "1")).await;
        assert_matches!(result, Err(Error::Sqlite(_)), "the reader must not write");
    }

    #[test(tokio::test)]
    async fn test_commit_failure_is_returned() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("test.db");
        let db = open(&path, SqliteJournalMode::Delete);
        db.write(|tx| {
            tx.busy_timeout(Duration::from_millis(10))?;
            Ok(())
        })
        .await
        .unwrap();

        // A reader in another connection blocks COMMIT in a rollback journal mode.
        let other = Connection::open(&path).unwrap();
        other.execute_batch("BEGIN").unwrap();
        count_records(&other).unwrap();

        let result = db.write(|tx| insert_record(tx, "1")).await;
        assert_matches!(result, Err(Error::Sqlite(err)) => {
            assert_eq!(err.sqlite_error_code(), Some(rusqlite::ErrorCode::DatabaseBusy));
        });

        other.execute_batch("COMMIT").unwrap();
        assert_eq!(db.read(|tx| count_records(tx)).await.unwrap(), 0);
        db.write(|tx| insert_record(tx, "2")).await.unwrap();
        assert_eq!(db.read(|tx| count_records(tx)).await.unwrap(), 1);
    }

    // The runtime of this test has only one thread.  It would not finish if a write ran on it.
    #[test(tokio::test)]
    async fn test_slow_write_does_not_block_async_tasks() {
        let temp_dir = TempDir::new().unwrap();
        let db = open(&temp_dir.path().join("test.db"), SqliteJournalMode::Wal);

        let (started, release, write) = blocked_write(&db);
        started.await.unwrap();

        // Reads don't wait for the write either.
        assert_eq!(db.read(|tx| count_records(tx)).await.unwrap(), 0);

        release.send(()).unwrap();
        write.await.unwrap().unwrap();
        assert_eq!(db.read(|tx| count_records(tx)).await.unwrap(), 1);
    }

    #[test(tokio::test)]
    async fn test_close_does_accepted_writes() {
        const NUM_WRITES: usize = 10;

        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("test.db");
        let db = open(&path, SqliteJournalMode::Wal);

        let (started, release, first) = blocked_write(&db);
        started.await.unwrap();
        let mut writes = vec![first];
        for n in 0..NUM_WRITES {
            let db = db.clone();
            writes.push(tokio::spawn(async move {
                db.write(move |tx| insert_record(tx, &format!("queued-{n}")))
                    .await
            }));
        }
        while queued(&db) < NUM_WRITES {
            tokio::task::yield_now().await;
        }

        let close = tokio::spawn({
            let db = db.clone();
            async move { db.close().await }
        });
        release.send(()).unwrap();
        close.await.unwrap();

        let conn = Connection::open(&path).unwrap();
        assert_eq!(count_records(&conn).unwrap(), 1 + NUM_WRITES as i64);
        for write in writes {
            write.await.unwrap().unwrap();
        }
        let result = db.write(|tx| insert_record(tx, "late")).await;
        assert_matches!(result, Err(Error::Closed));
        assert_matches!(db.read(|tx| count_records(tx)).await, Err(Error::Closed));
    }

    #[test(tokio::test)]
    async fn test_drop_does_accepted_writes() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("test.db");
        let db = open(&path, SqliteJournalMode::Wal);

        let (started, release, write) = blocked_write(&db);
        started.await.unwrap();
        // The job stays accepted after the caller gives up.
        write.abort();
        assert!(write.await.unwrap_err().is_cancelled());
        release.send(()).unwrap();
        drop(db);

        let conn = Connection::open(&path).unwrap();
        assert_eq!(count_records(&conn).unwrap(), 1);
    }

    #[test(tokio::test)]
    async fn test_pragmas() {
        let temp_dir = TempDir::new().unwrap();
        for (journal_mode, synchronous, expected) in [
            (
                SqliteJournalMode::Wal,
                SqliteSynchronous::Normal,
                ("wal", 1),
            ),
            (SqliteJournalMode::Wal, SqliteSynchronous::Full, ("wal", 2)),
            (
                SqliteJournalMode::Delete,
                SqliteSynchronous::Extra,
                ("delete", 3),
            ),
        ] {
            let config = SqliteConfig {
                journal_mode,
                synchronous,
                cache_size: 8 * 1024 * 1024,
                mmap_size: 64 * 1024 * 1024,
            };
            // The same file, so that the journal mode of an existing database is changed.
            let db = Database::open(&temp_dir.path().join("test.db"), &config).unwrap();
            let expected = Pragmas {
                journal_mode: expected.0.to_string(),
                synchronous: expected.1,
                cache_size: -4096,
                mmap_size: 64 * 1024 * 1024,
            };
            assert_eq!(db.writer_pragmas(), &expected);
            assert_eq!(db.reader_pragmas(), &expected);
            db.close().await;
        }
    }

    #[test]
    fn test_is_durable() {
        use SqliteJournalMode::*;
        use SqliteSynchronous::*;
        for (journal_mode, synchronous, expected) in [
            (Wal, Normal, false),
            (Wal, Full, true),
            (Wal, Extra, true),
            (Delete, Normal, false),
            (Delete, Full, false),
            (Delete, Extra, true),
        ] {
            let config = SqliteConfig {
                journal_mode,
                synchronous,
                ..Default::default()
            };
            assert_eq!(is_durable(&config), expected, "{config:?}");
        }
    }

    #[test(tokio::test)]
    async fn test_cached_statement_after_schema_change() {
        let temp_dir = TempDir::new().unwrap();
        let db = open(&temp_dir.path().join("test.db"), SqliteJournalMode::Wal);
        let count_columns = |conn: &Transaction<'_>| {
            let mut stmt = conn.prepare_cached("SELECT * FROM imports")?;
            let mut rows = stmt.query([])?;
            let row = rows.next()?.unwrap();
            let mut columns = 0;
            while row.get_ref(columns).is_ok() {
                columns += 1;
            }
            Ok(columns)
        };

        db.write(|tx| tx.execute("INSERT INTO imports (name) VALUES ('a')", []))
            .await
            .unwrap();
        assert_eq!(db.read(move |tx| count_columns(tx)).await.unwrap(), 1);
        db.write(|tx| tx.execute_batch("ALTER TABLE imports ADD added INTEGER"))
            .await
            .unwrap();
        // The statement is compiled again.
        assert_eq!(db.read(move |tx| count_columns(tx)).await.unwrap(), 2);
        db.close().await;
    }

    #[test(tokio::test)]
    async fn test_cached_statement_after_error() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("test.db");
        let db = open(&path, SqliteJournalMode::Wal);
        let insert = |tx: &Transaction<'_>, name: &str| {
            tx.prepare_cached("INSERT INTO imports (name) VALUES (?1)")?
                .execute([name])
        };

        db.write(move |tx| insert(tx, "a")).await.unwrap();
        // The primary key is violated.
        assert!(db.write(move |tx| insert(tx, "a")).await.is_err());
        assert_eq!(db.write(move |tx| insert(tx, "b")).await.unwrap(), 1);
        db.close().await;

        // The connections are closed, although they have cached statements.
        assert!(!temp_dir.path().join("test.db-wal").exists());
    }

    #[test]
    fn test_query_library_info() {
        let (version, compile_options) = query_library_info().unwrap();
        assert_eq!(version, rusqlite::version());
        assert!(!compile_options.is_empty());
    }

    fn queued(db: &Database) -> usize {
        match db.inner.writer {
            Runner::Thread(ref worker) => worker.queued(),
            Runner::Blocking(_) => unreachable!(),
        }
    }

    // The behaviors which the callers depend on, for each of the ways to use connections.
    #[test(tokio::test)]
    async fn test_arch() {
        for arch in [Arch::Split, Arch::Single, Arch::Blocking] {
            let temp_dir = TempDir::new().unwrap();
            let path = temp_dir.path().join("test.db");
            let config = SqliteConfig {
                synchronous: SqliteSynchronous::Extra,
                ..Default::default()
            };
            let db = Database::open_arch(&path, &config, schema::migrate, arch).unwrap();
            db.write(|tx| insert_record(tx, "1")).await.unwrap();
            // Rolled back.
            assert!(db.write(|tx| insert_record(tx, "1")).await.is_err());
            assert_eq!(db.read(|tx| count_records(tx)).await.unwrap(), 1);

            // A started write is finished even if the caller gives up.
            let (started, release, write) = blocked_write(&db);
            started.await.unwrap();
            write.abort();
            assert!(write.await.unwrap_err().is_cancelled());
            let close = tokio::spawn({
                let db = db.clone();
                async move { db.close().await }
            });
            release.send(()).unwrap();
            close.await.unwrap();

            let result = db.write(|tx| insert_record(tx, "late")).await;
            assert_matches!(result, Err(Error::Closed), "{arch:?}");
            let conn = Connection::open(&path).unwrap();
            assert_eq!(count_records(&conn).unwrap(), 2, "{arch:?}");
        }
    }

    // A write which is waiting for another one, and whose caller gives up.
    #[test(tokio::test)]
    async fn test_arch_waiting_write() {
        for (arch, expected) in [(Arch::Split, 2), (Arch::Single, 2), (Arch::Blocking, 1)] {
            let temp_dir = TempDir::new().unwrap();
            let path = temp_dir.path().join("test.db");
            let config = SqliteConfig::default();
            let db = Database::open_arch(&path, &config, schema::migrate, arch).unwrap();
            let (started, release, write) = blocked_write(&db);
            started.await.unwrap();
            let waiting = tokio::spawn({
                let db = db.clone();
                async move { db.write(|tx| insert_record(tx, "waiting")).await }
            });
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            waiting.abort();
            assert!(waiting.await.unwrap_err().is_cancelled());
            release.send(()).unwrap();
            write.await.unwrap().unwrap();
            db.close().await;
            let conn = Connection::open(&path).unwrap();
            assert_eq!(count_records(&conn).unwrap(), expected, "{arch:?}");
        }
    }

    fn open(path: &Path, journal_mode: SqliteJournalMode) -> Database {
        let config = SqliteConfig {
            journal_mode,
            synchronous: SqliteSynchronous::Extra,
            ..Default::default()
        };
        Database::open(path, &config).unwrap()
    }

    fn insert_record(conn: &Connection, id: &str) -> rusqlite::Result<()> {
        conn.execute(
            "INSERT INTO records (id, program_id, status, start_time, data) \
             VALUES (?1, 1, 'finished', 0, '{}')",
            [id],
        )?;
        Ok(())
    }

    fn count_records(conn: &Connection) -> rusqlite::Result<i64> {
        conn.query_row("SELECT count(*) FROM records", [], |row| row.get(0))
    }

    /// A write which stays in its transaction until it is released.
    fn blocked_write(
        db: &Database,
    ) -> (
        oneshot::Receiver<()>,
        std::sync::mpsc::Sender<()>,
        tokio::task::JoinHandle<Result<()>>,
    ) {
        let (started_tx, started_rx) = oneshot::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let db = db.clone();
        let write = tokio::spawn(async move {
            db.write(move |tx| {
                insert_record(tx, "blocked")?;
                let _ = started_tx.send(());
                let _ = release_rx.recv();
                Ok(())
            })
            .await
        });
        (started_rx, release_tx, write)
    }
}
