"""Adds the fault points of the #148 verification to a worktree (both the control and the PoC)."""
import pathlib
import sys

root = pathlib.Path(sys.argv[1]) / "mirakc-core/src/recording"


def sub(name, old, new):
    p = root / name
    s = p.read_text()
    assert s.count(old) == 1, (name, old, s.count(old))
    p.write_text(s.replace(old, new))


(root / "fault.rs").write_text('''//! Fault points for the measurement of issue #148.  Not for merging.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub(super) fn active(point: &str) -> bool {
    std::env::var("MIRAKC_FAULT").as_deref() == Ok(point)
}

pub(super) fn kill(point: &str) {
    if active(point) {
        tracing::error!(point, "FAULT: SIGKILL");
        unsafe { libc::kill(libc::getpid(), libc::SIGKILL) };
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
}

// Delays the saving after the start, so that the writing task reaches its fault point first.
pub(super) fn hold() {
    if active("before-create") || active("after-create") || active("before-save") {
        // Hands the other tasks of this worker over, the writing task among them.
        tokio::task::block_in_place(|| std::thread::sleep(std::time::Duration::from_secs(3)));
    }
}

pub(super) fn written(total: &mut usize, n: usize) -> std::io::Result<()> {
    static FAILED: AtomicBool = AtomicBool::new(false);
    *total += n;
    if *total > 2_000_000 {
        kill("before-save");
        if active("content-eio") && !FAILED.swap(true, Ordering::SeqCst) {
            tracing::error!("FAULT: EIO");
            return Err(std::io::Error::from_raw_os_error(libc::EIO));
        }
    }
    Ok(())
}

// Whether the saving fails before the commit, and whether after it.
pub(super) fn db() -> (bool, bool) {
    static SAVES: AtomicUsize = AtomicUsize::new(0);
    let n = SAVES.fetch_add(1, Ordering::SeqCst) + 1;
    let before = active("db-down") && n > 1;
    let after = active("db-unknown") && n == 2;
    if before || after {
        tracing::error!(n, before, after, "FAULT: saving fails");
    }
    (before, after)
}
''')
sub("mod.rs", "mod content_source;\n", "mod content_source;\nmod fault;\n")

# content file
sub("content_source.rs", "    // The followers are woken", "    fault::kill(\"after-create\");\n    // The followers are woken")
p = root / "content_source.rs"
s = p.read_text()
i = s.index("    let file = ")
p.write_text(s[:i] + "    fault::kill(\"before-create\");\n" + s[i:])
sub("content_source.rs", "            progress: &progress,\n        },", "            progress: &progress,\n            written: 0,\n        },")
sub("content_source.rs", "    pub progress: &'a watch::Sender<bool>,\n}", "    pub progress: &'a watch::Sender<bool>,\n    pub written: usize,\n}")
sub("content_source.rs", """        self.progress.send_replace(false);
        std::task::Poll::Ready(result)
    }

    fn poll_flush(""", """        if let Ok(n) = result {
            if let Err(err) = super::fault::written(&mut self.written, n) {
                return std::task::Poll::Ready(Err(err));
            }
        }
        self.progress.send_replace(false);
        std::task::Poll::Ready(result)
    }

    fn poll_flush(""")
p = root / "content_source.rs"
s = p.read_text()
p.write_text(s.replace("    fault::kill(", "    super::fault::kill("))

# manager
sub("mod.rs", "        let results = recorder.pipeline.wait().await;\n        if check_retry", "        let results = recorder.pipeline.wait().await;\n        fault::kill(\"after-stop\");\n        if check_retry")
sub("mod.rs", "        self.emit_pending_events().await;\n        Ok(())\n    }\n", "        if self\n            .pending_events\n            .iter()\n            .any(|event| matches!(event, PendingEvent::Stopped(_)))\n        {\n            fault::kill(\"after-commit\");\n        }\n        self.emit_pending_events().await;\n        Ok(())\n    }\n")
p = root / "mod.rs"
s = p.read_text()
old = "        Ok(())\n    }\n}\n\n// query records\n"
assert s.count(old) == 1
s = s.replace(old, "        fault::hold();\n" + old)
p.write_text(s)

# store
p = root / "store.rs"
s = p.read_text()
old = """        let rows = db
            .write(move |tx| {
                let rows = write(tx, &upserted, &deleted, &history_changes)?;
                Ok(rows + write_records(tx, &records)?)
            })
            .await?;
"""
assert s.count(old) == 1
s = s.replace(old, """        let (fail_before, fail_after) = super::fault::db();
        if fail_before {
            return Err(StoreError::Unavailable);
        }
""" + old + """        if fail_after {
            return Err(StoreError::Unavailable);
        }
""")
p.write_text(s)
