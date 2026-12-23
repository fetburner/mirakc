//! Imports the JSON files of the previous storage into the database, and reports the records and
//! content files which don't match.
//!
//! The JSON files are only read.  Each file is imported once: what has been removed from the
//! database doesn't come back, and a broken file is imported at a later startup if it's repaired.
//! All of them are imported in one transaction, so it starts over if it's interrupted.

use std::collections::HashSet;
use std::path::Path;
use std::path::PathBuf;
use std::time::SystemTime;

use super::Record;
use super::RecordingSchedule;
use super::store::Store;
use super::store::StoreError;
use crate::config::Config;

const SCHEDULES_FILE: &str = "schedules.v1.json";

/// The number of paths to be logged one by one for each kind of problem.
const MAX_LOGGED_PATHS: usize = 100;

#[derive(Debug, Default, PartialEq)]
pub(super) struct Summary {
    pub schedules: usize,
    pub records: usize,
    /// Files which cannot be imported.
    pub broken: Vec<PathBuf>,
}

pub(super) async fn import(store: &mut Store, config: &Config) -> Result<Summary, StoreError> {
    let mut summary = Summary::default();
    let basedir = match config.recording.basedir {
        Some(ref basedir) => basedir,
        None => return Ok(summary),
    };

    let imported = store.imported(config).await?;
    let mut names = vec![];
    let mut schedules: Vec<RecordingSchedule> = vec![];
    let mut records: Vec<Record> = vec![];

    if !imported.contains(SCHEDULES_FILE) {
        let path = basedir.join(SCHEDULES_FILE);
        match read_json(&path).await {
            Ok(Some(data)) => {
                schedules = data;
                names.push(SCHEDULES_FILE.to_string());
            }
            Ok(None) => (),
            Err(err) => {
                tracing::warn!(%err, ?path, "Failed to import");
                summary.broken.push(path);
            }
        }
    }

    if config.recording.is_records_api_enabled() {
        let records_dir = config.recording.records_dir.as_ref().unwrap();
        let files = record_files(records_dir).unwrap_or_else(|err| {
            tracing::warn!(%err, ?records_dir, "Failed to read the directory");
            vec![]
        });
        for (name, path) in files {
            if imported.contains(&name) {
                continue;
            }
            match read_json(&path).await {
                Ok(Some(record)) => {
                    records.push(record);
                    names.push(name);
                }
                Ok(None) => (),
                Err(err) => {
                    tracing::warn!(%err, ?path, "Failed to import");
                    summary.broken.push(path);
                }
            }
        }
    }

    if !names.is_empty() {
        summary.schedules = schedules.len();
        summary.records = records.len();
        store.import(config, &schedules, &records, names).await?;
        tracing::info!(
            schedules.len = summary.schedules,
            records.len = summary.records,
            "Imported JSON files",
        );
    }
    if !summary.broken.is_empty() {
        tracing::warn!(
            broken.len = summary.broken.len(),
            "Some JSON files have not been imported",
        );
    }

    Ok(summary)
}

// `None` if the file doesn't exist.
async fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> std::io::Result<Option<T>> {
    let data = match tokio::fs::read(path).await {
        Ok(data) => data,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err),
    };
    Ok(Some(serde_json::from_slice(&data)?))
}

// The names and paths of `*.record.json` files, in the order of the names.
fn record_files(records_dir: &Path) -> std::io::Result<Vec<(String, PathBuf)>> {
    let mut files = vec![];
    for entry in std::fs::read_dir(records_dir)? {
        let path = entry?.path();
        let name = match path.file_name().and_then(|name| name.to_str()) {
            Some(name) if name.ends_with(".record.json") => name.to_string(),
            _ => continue,
        };
        if path.is_file() {
            files.push((name, path));
        }
    }
    files.sort();
    Ok(files)
}

#[derive(Debug, Default, PartialEq)]
pub(super) struct Mismatches {
    /// Content files of records which don't exist.
    pub missing: Vec<PathBuf>,
    /// Files in `basedir` which don't belong to any record.
    pub unreferenced: Vec<PathBuf>,
}

impl Mismatches {
    /// Nothing is changed.  Removing files is up to the user.
    pub fn report(&self) {
        for (paths, message) in [
            (&self.missing, "No content file for a record"),
            (&self.unreferenced, "No record for a file"),
        ] {
            if paths.is_empty() {
                continue;
            }
            for path in paths.iter().take(MAX_LOGGED_PATHS) {
                tracing::warn!(?path, "{message}");
            }
            tracing::warn!(count = paths.len(), "{message}");
        }
    }
}

/// Compares the content files of the records with the files in `basedir`.
///
/// Files modified after `since` are ignored.  They belong to recordings which have started after
/// `contents` were listed.
pub(super) fn find_mismatches(
    basedir: &Path,
    records_dir: &Path,
    contents: &HashSet<PathBuf>,
    since: SystemTime,
) -> Mismatches {
    let mut missing: Vec<PathBuf> = contents
        .iter()
        .filter(|path| !path.is_file())
        .cloned()
        .collect();
    missing.sort();

    // Log files are next to their content files.
    let logs: HashSet<PathBuf> = contents
        .iter()
        .map(|path| super::make_log_path_from_content_path(path))
        .collect();

    let mut unreferenced = vec![];
    let mut dirs = vec![basedir.to_owned()];
    while let Some(dir) = dirs.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(err) => {
                tracing::warn!(%err, ?dir, "Failed to read, skip");
                continue;
            }
        };
        for entry in entries.flatten() {
            let path = entry.path();
            // Symbolic links to directories are not followed.
            if entry.file_type().is_ok_and(|file_type| file_type.is_dir()) {
                dirs.push(path);
                continue;
            }
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let is_storage = (dir == basedir
                && (name.starts_with("mirakc.sqlite3") || name.starts_with(SCHEDULES_FILE)))
                || (dir == records_dir && name.ends_with(".record.json"));
            let is_new = || {
                entry
                    .metadata()
                    .and_then(|metadata| metadata.modified())
                    .is_ok_and(|modified| modified > since)
            };
            if !is_storage && !contents.contains(&path) && !logs.contains(&path) && !is_new() {
                unreferenced.push(path);
            }
        }
    }
    unreferenced.sort();

    Mismatches {
        missing,
        unreferenced,
    }
}
