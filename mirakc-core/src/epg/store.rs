//! Keeps the EIT sections in a JSON file of each service, in order to compare it with the database
//! of the configuration D1, see docs/sqlite-evaluation.md.
//!
//! The sections of a service are read into memory only while they are collected.  A file is
//! written as a whole, and only when a section of the service has been changed.  The programs are
//! still kept in memory.

use std::collections::HashMap;
use std::collections::HashSet;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use anyhow::anyhow;
use serde::Deserialize;

use super::EpgSchedule;
use super::EpgSegment;
use crate::config::SqliteConfig;
use crate::file_util;
use crate::models::ServiceId;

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

// The parts of `EpgSchedule` which are read back.
#[derive(Deserialize)]
struct SavedSchedule {
    units: Vec<SavedUnit>,
}

#[derive(Deserialize)]
struct SavedUnit {
    segments: Vec<EpgSegment>,
}

#[derive(Clone)]
pub(super) struct Store {
    dir: Arc<PathBuf>,
}

impl Store {
    /// `path` is that of the database, which is not used.
    pub fn open(path: &Path, _config: &SqliteConfig) -> Result<Self> {
        let dir = path.with_file_name("epg-sections");
        std::fs::create_dir_all(&dir)?;
        Ok(Store { dir: Arc::new(dir) })
    }

    /// Whether `schedules.json` has been imported, or there was nothing to import.
    pub async fn is_imported(&self) -> Result<bool> {
        Ok(self.dir.join("imported").exists())
    }

    pub async fn service_ids(&self) -> Result<Vec<ServiceId>> {
        let mut service_ids = vec![];
        for entry in std::fs::read_dir(self.dir.as_path())? {
            let name = entry?.file_name();
            let id = name.to_str().and_then(|name| name.strip_suffix(".json"));
            if let Some(id) = id.and_then(|id| id.parse::<u64>().ok()) {
                service_ids.push(ServiceId::from(id));
            }
        }
        Ok(service_ids)
    }

    /// Returns an empty schedule if the service has no file.
    pub async fn load(&self, service_id: ServiceId) -> Result<EpgSchedule> {
        let path = self.path_of(service_id);
        tokio::task::spawn_blocking(move || {
            let file = match File::open(&path) {
                Ok(file) => file,
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                    return Ok(EpgSchedule::new(service_id));
                }
                Err(err) => return Err(err.into()),
            };
            // Deserializing `EpgSchedule` directly overflows the stack of the thread.
            let saved: SavedSchedule = serde_json::from_reader(BufReader::new(file))?;
            let mut schedule = EpgSchedule::new(service_id);
            for (unit, saved) in schedule.units.iter_mut().zip(saved.units) {
                for (segment, saved) in unit.segments.iter_mut().zip(saved.segments) {
                    *segment = saved;
                }
            }
            Ok(schedule)
        })
        .await?
    }

    /// Writes the files of the services which have a changed segment, and marks the directory as
    /// imported.  Segments of the services which are not in `schedules` are ignored.
    pub async fn save(
        &self,
        schedules: HashMap<ServiceId, Arc<EpgSchedule>>,
        segments: Vec<SegmentKey>,
        removed: Vec<ServiceId>,
    ) -> Result<()> {
        let store = self.clone();
        tokio::task::spawn_blocking(move || {
            for service_id in removed.into_iter() {
                match std::fs::remove_file(store.path_of(service_id)) {
                    Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
                        return Err(err.into());
                    }
                    _ => (),
                }
            }
            let changed: HashSet<ServiceId> = segments.iter().map(|key| key.service_id).collect();
            for service_id in changed.into_iter() {
                let Some(schedule) = schedules.get(&service_id) else {
                    continue;
                };
                let path = store.path_of(service_id);
                if !file_util::save_json_streamed(schedule.as_ref(), &path) {
                    return Err(anyhow!("Failed to write {path:?}"));
                }
            }
            let imported = store.dir.join("imported");
            if !imported.exists() && !file_util::save_data(b"", &imported) {
                return Err(anyhow!("Failed to write {imported:?}"));
            }
            Ok(())
        })
        .await?
    }

    fn path_of(&self, service_id: ServiceId) -> PathBuf {
        self.dir.join(format!("{}.json", service_id.value()))
    }
}
