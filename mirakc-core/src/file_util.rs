use std::ffi::OsStr;
use std::fs::File;
use std::io::BufWriter;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use serde::Serialize;

pub fn save_json<D, P>(data: D, path: P) -> bool
where
    D: Serialize,
    P: AsRef<Path>,
    P: std::fmt::Debug,
{
    // Serialize records in advance in order to improve error traceability.
    let buf = match serde_json::to_vec(&data) {
        Ok(buf) => {
            tracing::debug!(?path, "Serialized data successfully");
            buf
        }
        Err(err) => {
            tracing::error!(%err, ?path, "Failed to serialize data");
            return false;
        }
    };

    save_data(&buf, path)
}

/// Serializes `data` into the file at `path` without building the whole JSON in memory.
///
/// Use this for large data.  The file is replaced in the same way as [`save_data`], and it's left
/// as it is if the serialization fails.
pub fn save_json_streamed<D, P>(data: D, path: P) -> bool
where
    D: Serialize,
    P: AsRef<Path>,
    P: std::fmt::Debug,
{
    replace_file(path, |file| {
        let mut writer = BufWriter::with_capacity(64 * 1024, file);
        serde_json::to_writer(&mut writer, &data)?;
        writer.flush()
    })
}

/// Replaces the file at `path` with `data`.
///
/// `true` is returned only when the new file is expected to survive a power failure.  The file is
/// written to `<path>.new`, synced, renamed to `path`, and then the parent directory is synced
/// because syncing a file doesn't sync its directory entry.
///
/// On `false`:
///
/// * Before the rename, the old file is left as it is.  `<path>.new` may be left behind, which is
///   overwritten by the next saving.
/// * If only the directory cannot be synced, the file has already been replaced, but it may be
///   reverted by a power failure.  A caller which has to keep the old data needs to save it again.
///   This includes filesystems which don't support syncing a directory.
///
/// `<path>.new` is shared, so the same `path` must not be saved concurrently.  Each path is saved
/// by a single actor.
pub fn save_data<P>(data: &[u8], path: P) -> bool
where
    P: AsRef<Path>,
    P: std::fmt::Debug,
{
    replace_file(path, |file| file.write_all(data))
}

/// Replaces the file at `path` with what `write` writes.  See [`save_data`].
fn replace_file<P, F>(path: P, write: F) -> bool
where
    P: AsRef<Path>,
    P: std::fmt::Debug,
    F: FnOnce(&mut File) -> std::io::Result<()>,
{
    // Write the data to a temporal file called <path>.new.
    let new_path = append_extension(&path, "new");
    {
        let mut file = match std::fs::File::create(&new_path) {
            Ok(file) => {
                tracing::debug!(?path, "Created <path>.new file for saving data");
                file
            }
            Err(err) => {
                tracing::error!(%err, ?path, "Failed to create <path>.new file");
                return false;
            }
        };
        match write(&mut file) {
            Ok(_) => {
                tracing::debug!(?path, "Wrote data to <path>.new file");
            }
            Err(err) => {
                tracing::error!(%err, ?path, "Failed to write data to <path>.new");
                return false;
            }
        }
        match file.sync_all() {
            Ok(_) => {
                tracing::debug!(?path, "Sync <path>.new file to disk");
            }
            Err(err) => {
                tracing::error!(%err, ?path, "Failed to sync <path>.new file to disk");
                return false;
            }
        }
    }

    // Then, rename it to the original.
    match std::fs::rename(&new_path, &path) {
        Ok(_) => {
            tracing::debug!(?path, "Renamed <path>.new to <path>");
        }
        Err(err) => {
            tracing::error!(%err, ?path, "Failed to rename <path>.new to <path>");
            return false;
        }
    }

    match sync_parent_dir(path.as_ref()) {
        Ok(_) => {
            tracing::debug!(?path, "Sync the parent directory to disk");
        }
        Err(err) => {
            tracing::error!(%err, ?path, "Failed to sync the parent directory to disk");
            return false;
        }
    }

    true
}

pub fn sync_parent_dir(path: &Path) -> std::io::Result<()> {
    #[cfg(test)]
    if test_hooks::fails_to_sync_dir() {
        return Err(std::io::Error::other("injected"));
    }

    let dir = match path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    };
    std::fs::File::open(dir)?.sync_all()
}

/// Injects failures into saving on the current thread.
#[cfg(test)]
pub(crate) mod test_hooks {
    use std::cell::Cell;

    thread_local! {
        static FAILS_TO_SYNC_DIR: Cell<bool> = const { Cell::new(false) };
    }

    pub(crate) fn fail_to_sync_dir(fail: bool) {
        FAILS_TO_SYNC_DIR.set(fail);
    }

    pub(super) fn fails_to_sync_dir() -> bool {
        FAILS_TO_SYNC_DIR.get()
    }
}

fn append_extension<P, S>(path: P, ext: S) -> PathBuf
where
    P: AsRef<Path>,
    S: AsRef<OsStr>,
{
    let path = path.as_ref();
    match path.extension() {
        Some(last_ext) => {
            let mut last_ext = last_ext.to_os_string();
            last_ext.push(".");
            last_ext.push(ext);
            path.with_extension(last_ext)
        }
        None => path.with_extension(ext),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert_matches::assert_matches;
    use tempfile::TempDir;
    use test_log::test;

    #[test]
    fn test_save_data() {
        let temp_dir = TempDir::new().unwrap();

        let path = temp_dir.path().join("test");
        let new_path = append_extension(&path, "new");
        assert!(!path.exists());
        assert!(!new_path.exists());

        let ok = save_data(b"foo", &path);
        assert!(ok);
        assert!(path.exists());
        assert_matches!(std::fs::read(&path), Ok(data) => {
            assert!(data == b"foo");
        });
        assert!(!new_path.exists());

        let ok = save_data(b"bar", &path);
        assert!(ok);
        assert!(path.exists());
        assert_matches!(std::fs::read(&path), Ok(data) => {
            assert!(data == b"bar");
        });
        assert!(!new_path.exists());
    }

    #[test]
    fn test_save_json_streamed() {
        struct FailsToSerialize;

        impl Serialize for FailsToSerialize {
            fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
                Err(serde::ser::Error::custom("injected"))
            }
        }

        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("test.json");

        assert!(save_json_streamed("foo", &path));
        assert_matches!(std::fs::read_to_string(&path), Ok(data) => {
            assert_eq!(data, r#""foo""#);
        });

        // A part larger than the buffer is written before the failure.
        let data = ("x".repeat(100 * 1024), FailsToSerialize);
        assert!(!save_json_streamed(data, &path));
        assert_matches!(std::fs::read_to_string(&path), Ok(data) => {
            assert_eq!(data, r#""foo""#);
        });
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn test_save_data_file_create_fails() {
        let path = Path::new("/sys/cannot_write");
        let new_path = append_extension(path, "new");
        assert!(!path.exists());
        assert!(!new_path.exists());

        let ok = save_data(b"foo", path);
        assert!(!ok);
        assert!(!path.exists());
        assert!(!new_path.exists());
    }

    #[test]
    fn test_save_data_keeps_old_file_if_new_one_cannot_be_written() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("test");
        assert!(save_data(b"foo", &path));
        std::fs::create_dir(append_extension(&path, "new")).unwrap();

        assert!(!save_data(b"bar", &path));
        assert_matches!(std::fs::read(&path), Ok(data) => assert_eq!(data, b"foo"));
    }

    #[test]
    fn test_save_data_rename_fails() {
        let temp_dir = TempDir::new().unwrap();
        // A file cannot be renamed to a directory.
        let path = temp_dir.path().join("test");
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("child"), b"foo").unwrap();

        assert!(!save_data(b"bar", &path));
        assert_matches!(std::fs::read(path.join("child")), Ok(data) => assert_eq!(data, b"foo"));
        // Left behind, and overwritten by the next saving.
        assert!(append_extension(&path, "new").is_file());
        std::fs::remove_dir_all(&path).unwrap();
        assert!(save_data(b"baz", &path));
        assert_matches!(std::fs::read(&path), Ok(data) => assert_eq!(data, b"baz"));
        assert!(!append_extension(&path, "new").exists());
    }

    #[test]
    fn test_save_data_dir_sync_fails() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("test");
        assert!(save_data(b"foo", &path));

        test_hooks::fail_to_sync_dir(true);
        let ok = save_data(b"bar", &path);
        test_hooks::fail_to_sync_dir(false);

        // It has already been replaced, but it's not reported as saved.
        assert!(!ok);
        assert_matches!(std::fs::read(&path), Ok(data) => assert_eq!(data, b"bar"));
    }

    #[test]
    fn test_append_extension() {
        assert_eq!(append_extension("foobar", "baz"), Path::new("foobar.baz"));
        assert_eq!(append_extension("foo.bar", "baz"), Path::new("foo.bar.baz"));
    }
}
