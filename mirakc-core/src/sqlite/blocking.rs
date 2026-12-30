//! PoC for #94: runs jobs on a connection with `spawn_blocking()`, without a dedicated thread.

use std::sync::Arc;

use rusqlite::Connection;
use tokio::sync::Mutex;

use super::Error;
use super::Result;

pub(super) struct Blocking {
    // `None` after it has been closed.
    conn: Arc<Mutex<Option<Connection>>>,
}

impl Blocking {
    pub fn new(conn: Connection) -> Self {
        Blocking {
            conn: Arc::new(Mutex::new(Some(conn))),
        }
    }

    /// The jobs run one by one in the order in which they are called, but the number of the
    /// waiting jobs is not limited.  A job which is waiting is dropped with the returned future.
    pub async fn run<T, F>(&self, f: F) -> Result<T>
    where
        F: FnOnce(&mut Connection) -> Result<T> + Send + 'static,
        T: Send + 'static,
    {
        let mut conn = self.conn.clone().lock_owned().await;
        tokio::task::spawn_blocking(move || match conn.as_mut() {
            Some(conn) => f(conn),
            None => Err(Error::Closed),
        })
        .await
        .map_err(|_| Error::Closed)?
    }

    /// Closes the connection after the jobs which have been called before.
    pub async fn shutdown(&self) {
        let mut conn = self.conn.clone().lock_owned().await;
        let _ = tokio::task::spawn_blocking(move || {
            if let Some(conn) = conn.take() {
                if let Err((_, err)) = conn.close() {
                    tracing::error!(%err, "Failed to close a connection");
                }
            }
        })
        .await;
    }
}
