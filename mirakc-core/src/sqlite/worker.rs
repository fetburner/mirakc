use std::thread::JoinHandle;

use rusqlite::Connection;
use tokio::sync::Mutex;
use tokio::sync::mpsc;
use tokio::sync::oneshot;

use super::Error;
use super::Result;

/// The number of jobs which can wait.  A sender waits while the queue is full.
const CAPACITY: usize = 64;

enum Message {
    Run(Box<dyn FnOnce(&mut Connection) + Send>),
    Shutdown,
}

/// A thread which runs jobs on its connection one by one.
pub(super) struct Worker {
    // `None` only while dropping.
    sender: Option<mpsc::Sender<Message>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Worker {
    pub fn spawn(name: &str, conn: Connection) -> std::io::Result<Self> {
        let (sender, receiver) = mpsc::channel(CAPACITY);
        let thread = std::thread::Builder::new()
            .name(name.to_string())
            .spawn(move || serve(conn, receiver))?;
        Ok(Worker {
            sender: Some(sender),
            thread: Mutex::new(Some(thread)),
        })
    }

    pub async fn run<T, F>(&self, f: F) -> Result<T>
    where
        F: FnOnce(&mut Connection) -> Result<T> + Send + 'static,
        T: Send + 'static,
    {
        let (result_tx, result_rx) = oneshot::channel();
        // Only for measuring (#145).  The time to enter the queue is a part of the waiting time.
        let queued = std::time::Instant::now();
        let depth = self
            .sender
            .as_ref()
            .map_or(0, |sender| CAPACITY - sender.capacity());
        let job = Box::new(move |conn: &mut Connection| {
            let started = std::time::Instant::now();
            // The caller may have given up.
            let _ = result_tx.send(f(conn));
            tracing::trace!(
                target: "sqlite_queue",
                wait_us = started.duration_since(queued).as_micros() as u64,
                run_us = started.elapsed().as_micros() as u64,
                depth,
                thread = std::thread::current().name(),
            );
        });
        self.send(Message::Run(job)).await?;
        result_rx.await.map_err(|_| Error::Closed)?
    }

    /// Stops the thread after the jobs in the queue are done.
    pub async fn shutdown(&self) {
        // It fails if the thread has already been asked to stop.
        let _ = self.send(Message::Shutdown).await;
        // Locked until the thread has stopped, so that concurrent callers wait for it too.
        let mut thread = self.thread.lock().await;
        if let Some(thread) = thread.take() {
            let _ = tokio::task::spawn_blocking(move || thread.join()).await;
        }
    }

    #[cfg(test)]
    pub fn queued(&self) -> usize {
        self.sender
            .as_ref()
            .map_or(0, |sender| CAPACITY - sender.capacity())
    }

    async fn send(&self, message: Message) -> Result<()> {
        match self.sender {
            Some(ref sender) => sender.send(message).await.map_err(|_| Error::Closed),
            None => Err(Error::Closed),
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        // The thread stops when the queue gets empty.  Wait for it, otherwise the process may
        // exit before the jobs in the queue are done.
        self.sender.take();
        if let Some(thread) = self.thread.get_mut().take() {
            let _ = thread.join();
        }
    }
}

fn serve(mut conn: Connection, mut receiver: mpsc::Receiver<Message>) {
    while let Some(message) = receiver.blocking_recv() {
        match message {
            Message::Run(job) => job(&mut conn),
            // The jobs which have been accepted can still be received after this.
            Message::Shutdown => receiver.close(),
        }
    }
    if let Err((_, err)) = conn.close() {
        tracing::error!(%err, "Failed to close a connection");
    }
}
