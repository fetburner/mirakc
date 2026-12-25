//! Keeps the EIT sections and the programs in JSON files of each service, in order to compare
//! them with the database of the configuration D3, see docs/sqlite-evaluation.md.
//!
//! The sections of a service are read into memory only while they are collected, and the programs
//! are read at every query.  A file is written as a whole, and only when it changes.
//!
//! `epg-files/sections/<service id>.json` holds the sections of a service.  A line of
//! `epg-files/programs/<service id>.tsv` holds a program and the JSON which the web API returns,
//! separated by a tab.

use std::collections::HashMap;
use std::collections::HashSet;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc;

use anyhow::Result;
use anyhow::anyhow;
use indexmap::IndexMap;
use serde::Deserialize;
use tokio::sync::oneshot;

use super::EpgProgram;
use super::EpgSchedule;
use super::EpgSegment;
use crate::config::SqliteConfig;
use crate::file_util;
use crate::models::Eid;
use crate::models::MirakurunProgram;
use crate::models::ProgramId;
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
    /// Services whose files are removed before the others are written.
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

// A thread which runs jobs one by one, like the threads of the database, so that the large buffers
// are allocated and reused by the same thread.
#[derive(Clone)]
struct Worker(mpsc::Sender<Box<dyn FnOnce() + Send>>);

impl Worker {
    fn spawn(name: &str) -> Result<Self> {
        let (sender, receiver) = mpsc::channel::<Box<dyn FnOnce() + Send>>();
        std::thread::Builder::new()
            .name(name.to_string())
            .spawn(move || receiver.into_iter().for_each(|job| job()))?;
        Ok(Worker(sender))
    }

    async fn run<T: Send + 'static>(
        &self,
        f: impl FnOnce() -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let (sender, receiver) = oneshot::channel();
        self.0
            .send(Box::new(move || {
                let _ = sender.send(f());
            }))
            .map_err(|_| anyhow!("The thread has stopped"))?;
        receiver.await?
    }
}

#[derive(Clone)]
pub(super) struct Store {
    dir: Arc<PathBuf>,
    // The same division of work as the database.
    reader: Worker,
    bulk: Worker,
    writer: Worker,
}

impl Store {
    /// `path` is that of the database, which is not used.
    pub fn open(path: &Path, _config: &SqliteConfig) -> Result<Self> {
        let dir = path.with_file_name("epg-files");
        std::fs::create_dir_all(dir.join("sections"))?;
        std::fs::create_dir_all(dir.join("programs"))?;
        Ok(Store {
            dir: Arc::new(dir),
            reader: Worker::spawn("epg-reader")?,
            bulk: Worker::spawn("epg-bulk")?,
            writer: Worker::spawn("epg-writer")?,
        })
    }

    /// Whether `schedules.json` has been imported, or there was nothing to import.
    pub async fn is_imported(&self) -> Result<bool> {
        Ok(self.dir.join("imported").exists())
    }

    pub async fn service_ids(&self) -> Result<Vec<ServiceId>> {
        list_service_ids(&self.dir.join("sections"), ".json")
    }

    /// Services which have programs.
    pub async fn program_service_ids(&self) -> Result<Vec<ServiceId>> {
        list_service_ids(&self.dir.join("programs"), ".tsv")
    }

    pub async fn programs(&self, service_id: ServiceId) -> Result<IndexMap<Eid, EpgProgram>> {
        self.run(&self.reader, move |store| store.read_programs(service_id))
            .await
    }

    /// The programs of the services in the order of `service_ids`.  The programs in `unsaved` are
    /// returned instead of those in the files.
    pub async fn programs_of_services(
        &self,
        service_ids: Vec<ServiceId>,
        unsaved: HashMap<ServiceId, Arc<IndexMap<Eid, EpgProgram>>>,
    ) -> Result<Vec<Arc<IndexMap<Eid, EpgProgram>>>> {
        self.run(&self.bulk, move |store| {
            service_ids
                .iter()
                .map(|service_id| match unsaved.get(service_id) {
                    Some(programs) => Ok(programs.clone()),
                    None => store.read_programs(*service_id).map(Arc::new),
                })
                .collect()
        })
        .await
    }

    /// The JSON array of the programs of the services in the order of `service_ids`, which is made
    /// without parsing the programs.  The programs in `unsaved` are used instead of those in the
    /// files.
    pub async fn programs_json(
        &self,
        service_ids: Vec<ServiceId>,
        unsaved: HashMap<ServiceId, Arc<IndexMap<Eid, EpgProgram>>>,
    ) -> Result<Vec<u8>> {
        let worker = if service_ids.len() > 1 {
            &self.bulk
        } else {
            &self.reader
        };
        self.run(worker, move |store| {
            let mut json = JsonArray::new();
            for service_id in service_ids.iter() {
                if let Some(programs) = unsaved.get(service_id) {
                    for program in programs.values() {
                        json.push(&program_json(program)?);
                    }
                    continue;
                }
                let data = store.read_program_file(*service_id)?;
                for (_, api) in lines(&data) {
                    json.push(api);
                }
            }
            Ok(json.finish())
        })
        .await
    }

    pub async fn program_json(&self, program_id: ProgramId) -> Result<Option<Vec<u8>>> {
        self.run(&self.reader, move |store| {
            let data = store.read_program_file(program_id.into())?;
            Ok(find(&data, program_id).map(|(_, api)| api.to_vec()))
        })
        .await
    }

    pub async fn program(&self, program_id: ProgramId) -> Result<Option<EpgProgram>> {
        self.run(&self.reader, move |store| {
            let data = store.read_program_file(program_id.into())?;
            match find(&data, program_id) {
                Some((program, _)) => Ok(Some(serde_json::from_slice(program)?)),
                None => Ok(None),
            }
        })
        .await
    }

    /// Returns an empty schedule if the service has no file.
    pub async fn load(&self, service_id: ServiceId) -> Result<EpgSchedule> {
        self.run(&self.reader, move |store| {
            let file = match File::open(store.sections_path(service_id)) {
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
        .await
    }

    /// Writes the files of the services which have a changed segment and the programs of the
    /// services in `write_programs_of`, and marks the directory as imported.  Segments of the
    /// services which are not in `schedules` are ignored.
    ///
    /// Unlike the database, the files of a service are not replaced at once.  If the programs are
    /// left older than the sections, they are written at the next collection.
    pub async fn save(
        &self,
        schedules: HashMap<ServiceId, Arc<EpgSchedule>>,
        segments: Vec<SegmentKey>,
        removed: Vec<ServiceId>,
        write_programs_of: HashSet<ServiceId>,
    ) -> Result<()> {
        self.run(&self.writer, move |store| {
            for service_id in removed.into_iter() {
                remove_file(&store.programs_path(service_id))?;
                remove_file(&store.sections_path(service_id))?;
            }
            let changed: HashSet<ServiceId> = segments.iter().map(|key| key.service_id).collect();
            for service_id in changed.into_iter() {
                let Some(schedule) = schedules.get(&service_id) else {
                    continue;
                };
                let path = store.sections_path(service_id);
                if !file_util::save_json_streamed(schedule.as_ref(), &path) {
                    return Err(anyhow!("Failed to write {path:?}"));
                }
            }
            for service_id in write_programs_of.into_iter() {
                if let Some(schedule) = schedules.get(&service_id) {
                    store.write_programs(schedule)?;
                }
            }
            let imported = store.dir.join("imported");
            if !imported.exists() && !file_util::save_data(b"", &imported) {
                return Err(anyhow!("Failed to write {imported:?}"));
            }
            Ok(())
        })
        .await
    }

    async fn run<T, F>(&self, worker: &Worker, f: F) -> Result<T>
    where
        F: FnOnce(&Store) -> Result<T> + Send + 'static,
        T: Send + 'static,
    {
        let store = self.clone();
        worker.run(move || f(&store)).await
    }

    // Empty if the service has no file.
    fn read_program_file(&self, service_id: ServiceId) -> Result<Vec<u8>> {
        match std::fs::read(self.programs_path(service_id)) {
            Ok(data) => Ok(data),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(err) => Err(err.into()),
        }
    }

    fn read_programs(&self, service_id: ServiceId) -> Result<IndexMap<Eid, EpgProgram>> {
        let data = self.read_program_file(service_id)?;
        let mut programs = IndexMap::new();
        for (program, _) in lines(&data) {
            let program: EpgProgram = serde_json::from_slice(program)?;
            programs.insert(program.id.eid(), program);
        }
        Ok(programs)
    }

    // The file is written only if the programs differ from the saved ones.
    fn write_programs(&self, schedule: &EpgSchedule) -> Result<()> {
        let path = self.programs_path(schedule.service_id);
        let programs = schedule
            .programs
            .values()
            .map(|program| Ok((program, serde_json::to_vec(program)?)))
            .collect::<Result<Vec<_>>>()?;
        if path.exists() {
            let data = self.read_program_file(schedule.service_id)?;
            let saved: Vec<_> = lines(&data).map(|(program, _)| program).collect();
            // Parsed only if the text differs, because the order of the keys of a map in JSON is
            // not stable.
            let same = saved.len() == programs.len()
                && saved
                    .iter()
                    .zip(&programs)
                    .all(|(&saved, (program, json))| {
                        saved == json.as_slice()
                            || serde_json::from_slice::<EpgProgram>(saved)
                                .is_ok_and(|saved| saved == **program)
                    });
            if same {
                return Ok(());
            }
        }
        let mut data = Vec::new();
        for (program, json) in programs {
            data.extend_from_slice(&json);
            data.push(b'\t');
            data.extend_from_slice(&program_json(program)?);
            data.push(b'\n');
        }
        if !file_util::save_data(&data, &path) {
            return Err(anyhow!("Failed to write {path:?}"));
        }
        Ok(())
    }

    fn sections_path(&self, service_id: ServiceId) -> PathBuf {
        self.dir
            .join("sections")
            .join(format!("{}.json", service_id.value()))
    }

    fn programs_path(&self, service_id: ServiceId) -> PathBuf {
        self.dir
            .join("programs")
            .join(format!("{}.tsv", service_id.value()))
    }
}

fn list_service_ids(dir: &Path, suffix: &str) -> Result<Vec<ServiceId>> {
    let mut service_ids = vec![];
    for entry in std::fs::read_dir(dir)? {
        let name = entry?.file_name();
        let id = name.to_str().and_then(|name| name.strip_suffix(suffix));
        if let Some(id) = id.and_then(|id| id.parse::<u64>().ok()) {
            service_ids.push(ServiceId::from(id));
        }
    }
    Ok(service_ids)
}

fn remove_file(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => Err(err.into()),
        _ => Ok(()),
    }
}

// The program and the JSON for the web API of each line.  Neither of them contains a tab or a
// newline, because they are escaped in JSON strings.
fn lines(data: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    data.split(|&c| c == b'\n').filter_map(|line| {
        let tab = line.iter().position(|&c| c == b'\t')?;
        Some((&line[..tab], &line[tab + 1..]))
    })
}

fn find(data: &[u8], program_id: ProgramId) -> Option<(&[u8], &[u8])> {
    // `id` is the first field of a program.
    let prefix = format!("{{\"id\":{},", program_id.value());
    lines(data).find(|(program, _)| program.starts_with(prefix.as_bytes()))
}

/// The JSON of a program which the web API returns.
pub(super) fn program_json(program: &EpgProgram) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(&MirakurunProgram::from(program.clone()))
}

/// Builds a JSON array from the JSON of the elements.
pub(super) struct JsonArray(Vec<u8>);

impl JsonArray {
    pub fn new() -> Self {
        JsonArray(vec![b'['])
    }

    pub fn push(&mut self, element: &[u8]) {
        if self.0.len() > 1 {
            self.0.push(b',');
        }
        self.0.extend_from_slice(element);
    }

    pub fn finish(mut self) -> Vec<u8> {
        self.0.push(b']');
        self.0
    }
}
