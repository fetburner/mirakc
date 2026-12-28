mod clock_synchronizer;
mod eit_feeder;
mod job;
mod models;
mod service_scanner;
mod store;

#[cfg(test)]
pub(crate) mod stub;

use std::collections::HashMap;
use std::collections::HashSet;
use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::Arc;

use actlet::prelude::*;
use chrono::DateTime;
use chrono::Duration;
use chrono::NaiveDate;
use chrono_jst::Jst;
use chrono_jst::serde::duration_milliseconds_option;
use chrono_jst::serde::ts_milliseconds_option;
use indexmap::IndexMap;
use itertools::Itertools;
use serde::Deserialize;
use serde::Serialize;

use crate::config::ChannelConfig;
use crate::config::Config;
use crate::error::Error;
use crate::models::*;
use crate::tuner::*;

use eit_feeder::EitFeeder;
use job::JobManager;
use store::JsonArray;
use store::SegmentKey;
use store::Services;
use store::Store;

pub use clock_synchronizer::SyncClock;
pub use models::AudioComponentDescriptor;
pub use models::ComponentDescriptor;
pub use models::EitDescriptor;
pub use models::EitEvent;
pub use models::EitSection;
pub use models::EventGroupDescriptor;
pub use models::SeriesDescriptor;

pub struct Epg<T> {
    config: Arc<Config>,
    tuner_manager: T,

    services: Arc<IndexMap<ServiceId, EpgService>>, // keeps insertion order
    clocks: Arc<HashMap<ServiceId, Clock>>,
    // Allocate EpgSchedule in the heap in order to avoid stack overflow in
    // serialization using serde_json.
    //
    // With the database, this holds only the services which are being collected, or whose
    // changes could not be saved.  Without it, this holds all the services.
    schedules: HashMap<ServiceId, Arc<EpgSchedule>>,
    // With the database, which holds the programs, this holds only the programs which have not
    // been saved yet.
    programs: HashMap<ServiceId, Arc<IndexMap<Eid, EpgProgram>>>,
    // `None` if `cache_dir` is not specified or the database cannot be used.
    store: Option<Store>,
    // The changed segments.
    unsaved: HashSet<SegmentKey>,
    // The day when the programs of a service have last been compared with the database and
    // written.  Unless a section is changed or the day changes, they are the same.
    programs_written: HashMap<ServiceId, NaiveDate>,

    service_updated: EmitterRegistry<ServicesUpdated>,
    clocks_updated: EmitterRegistry<ClocksUpdated>,
    programs_updated: EmitterRegistry<ProgramsUpdated>,
}

impl<T> Epg<T> {
    pub fn new(config: Arc<Config>, tuner_manager: T) -> Self {
        Epg {
            config,
            tuner_manager,
            services: Default::default(),
            clocks: Default::default(),
            schedules: Default::default(),
            store: None,
            unsaved: Default::default(),
            programs_written: Default::default(),
            programs: Default::default(),
            service_updated: Default::default(),
            clocks_updated: Default::default(),
            programs_updated: Default::default(),
        }
    }

    async fn update_services(
        &mut self,
        results: Vec<(EpgChannel, Option<IndexMap<ServiceId, EpgService>>)>,
    ) {
        let mut services = IndexMap::new();

        for (channel, result) in results.into_iter() {
            match result {
                Some(new_services) => {
                    services.extend(new_services);
                }
                None => {
                    // Failed to scan services for some reason.  Reuse old
                    // services if properties of the channel hasn't changed.
                    for service in self.services.values() {
                        if service.channel == channel {
                            tracing::warn!(
                                channel.name,
                                %service.id,
                                "Reuse result of previous scan-services"
                            );
                            services.insert(service.id, service.clone());
                        }
                    }
                }
            }
        }

        self.services = Arc::new(services);

        let msg = ServicesUpdated {
            services: self.services.clone(),
        };
        self.service_updated.emit(msg).await;

        // Their rows in the database are removed with them.
        self.save_services().await;

        // Remove garbage.
        // clocks will be updated in update_clocks().
        self.schedules
            .retain(|service_id, _| self.services.contains_key(service_id));
        self.programs
            .retain(|service_id, _| self.services.contains_key(service_id));
        self.unsaved
            .retain(|key| self.services.contains_key(&key.service_id));
        self.programs_written
            .retain(|service_id, _| self.services.contains_key(service_id));
    }

    async fn update_clocks(
        &mut self,
        results: Vec<(EpgChannel, Option<HashMap<ServiceId, Clock>>)>,
    ) {
        let mut clocks = HashMap::new();

        for (channel, result) in results.into_iter() {
            match result {
                Some(new_clocks) => clocks.extend(new_clocks),
                None => {
                    // Failed to synchronize clocks for some reason.  Reuse old
                    // clocks if exist.
                    //
                    // Assumed that services has been updated at least once
                    // after launch.
                    for (service_id, service) in self.services.iter() {
                        if service.channel == channel {
                            if let Some(clock) = self.clocks.get(service_id) {
                                clocks.insert(*service_id, clock.clone());
                            }
                        }
                    }
                }
            }
        }

        self.clocks = Arc::new(clocks);

        let msg = ClocksUpdated {
            clocks: self.clocks.clone(),
        };
        self.clocks_updated.emit(msg).await;

        self.save_services().await;
    }

    async fn prepare_schedule(&mut self, service_id: ServiceId, today: NaiveDate) {
        if !self.schedules.contains_key(&service_id) {
            let schedule = match self.store {
                Some(ref store) => store.load(service_id).await.unwrap_or_else(|err| {
                    tracing::error!(%err, %service_id, "Failed to load the schedule");
                    EpgSchedule::new(service_id)
                }),
                None => EpgSchedule::new(service_id),
            };
            self.schedules.insert(service_id, Arc::new(schedule));
        }
        if let Some(sched) = self.schedules.get_mut(&service_id) {
            Arc::make_mut(sched).update_start_index(today);
        }
    }

    fn update_schedule(&mut self, section: EitSection) {
        let service_id = section.service_id();
        let Some(sched) = self.schedules.get_mut(&service_id) else {
            return;
        };
        // Most of the sections are the same as those of the previous collection.
        if !sched.is_changed_by(&section) {
            return;
        }
        let (unit, segment) = Arc::make_mut(sched).update(section);
        self.unsaved.insert(SegmentKey {
            service_id,
            unit,
            segment,
        });
    }

    async fn flush_schedule(&mut self, service_id: ServiceId) {
        let num_programs = self.collect_programs(service_id);
        self.save_schedule_of(Some(service_id)).await;

        let service = self.services.get(&service_id).expect("Service must exist");

        if num_programs > 0 {
            tracing::info!(%service.id, programs.len = num_programs, "Collected programs");
        }

        let msg = ProgramsUpdated { service_id };
        self.programs_updated.emit(msg).await;
    }

    fn collect_programs(&mut self, service_id: ServiceId) -> usize {
        let Some(schedule) = self.schedules.get_mut(&service_id) else {
            return 0;
        };
        let schedule = Arc::make_mut(schedule);
        schedule.collect_programs();
        // With the database, they are released once they have been written there.
        self.programs.insert(service_id, schedule.programs.clone());
        schedule.programs.len()
    }

    // An error must not be treated as no programs, which would remove the recording schedules.
    async fn programs_of(
        &self,
        service_id: ServiceId,
    ) -> Result<Arc<IndexMap<Eid, EpgProgram>>, Error> {
        if let Some(programs) = self.programs.get(&service_id) {
            return Ok(programs.clone());
        }
        match self.store {
            Some(ref store) => {
                let programs = store
                    .programs(service_id)
                    .await
                    .map_err(anyhow::Error::from)?;
                Ok(Arc::new(programs))
            }
            None => Ok(Default::default()),
        }
    }

    async fn find_program(&self, program_id: ProgramId) -> Result<EpgProgram, Error> {
        let (service_id, eid) = program_id.into();
        let program = match (self.programs.get(&service_id), &self.store) {
            (Some(programs), _) => programs.get(&eid).cloned(),
            (None, Some(store)) => store
                .program(program_id)
                .await
                .map_err(anyhow::Error::from)?,
            (None, None) => None,
        };
        program.ok_or(Error::ProgramNotFound)
    }

    async fn programs_by_ids(
        &self,
        program_ids: Vec<ProgramId>,
    ) -> Result<HashMap<ProgramId, EpgProgram>, Error> {
        let mut programs = HashMap::new();
        let mut in_database = vec![];
        for program_id in program_ids.into_iter() {
            let (service_id, eid) = program_id.into();
            match self.programs.get(&service_id) {
                Some(unsaved) => {
                    if let Some(program) = unsaved.get(&eid) {
                        programs.insert(program_id, program.clone());
                    }
                }
                None => in_database.push(program_id),
            }
        }
        if let Some(ref store) = self.store {
            programs.extend(
                store
                    .programs_by_ids(in_database)
                    .await
                    .map_err(anyhow::Error::from)?,
            );
        }
        Ok(programs)
    }

    // Loads what has been saved in `cache_dir`.
    async fn load_cache(&mut self) -> Result<(), Error> {
        let Some(cache_dir) = self.config.epg.cache_dir.clone() else {
            return Ok(());
        };
        let path = cache_dir.join("epg.sqlite3");
        let saved = match self.open_store(&path).await {
            Ok(saved) => saved,
            Err(err) => {
                tracing::warn!(%err, ?path, "Remove the database, which cannot be read");
                self.store = None;
                remove_database(&path);
                self.open_store(&path).await.map_err(anyhow::Error::from)?
            }
        };
        self.load_services(&cache_dir, saved).await?;
        self.load_schedules(&cache_dir).await
    }

    async fn open_store(&mut self, path: &Path) -> Result<Option<Services>, crate::sqlite::Error> {
        let store = Store::open(path, &self.config.epg.sqlite)?;
        let saved = store.load_services().await?;
        self.store = Some(store);
        Ok(saved)
    }

    // `saved` is `None` if the database doesn't have the services yet.
    async fn load_services(
        &mut self,
        cache_dir: &Path,
        saved: Option<Services>,
    ) -> Result<(), Error> {
        let imported = saved.is_some();
        let Services { services, clocks } = saved.unwrap_or_else(|| Services {
            services: Arc::new(import_list(&cache_dir.join("services.json"))),
            clocks: Arc::new(import_list(&cache_dir.join("clocks.json"))),
        });

        let channels: Vec<EpgChannel> = self
            .config
            .channels
            .iter()
            .cloned()
            .map(EpgChannel::from)
            .collect();
        // Drop a service if the channel of the service has been changed.
        let iter = services.iter().filter(|(_, service)| {
            let not_changed = channels.iter().any(|ch| ch == &service.channel);
            if !not_changed {
                // if changed
                tracing::debug!(
                    %service.id,
                    "Drop the service due to changes of the channel config"
                );
            }
            not_changed
        });
        self.services = Arc::new(iter.map(|(&id, sv)| (id, sv.clone())).collect());
        // Drop a clock if the service ID of the clock is not contained in `self::services`.
        let iter = clocks.iter().filter(|(service_id, _)| {
            let contained = self.services.contains_key(*service_id);
            if !contained {
                tracing::debug!(
                    service.id = %service_id,
                    "Drop clock for missing service"
                );
            }
            contained
        });
        self.clocks = Arc::new(iter.map(|(&id, clock)| (id, clock.clone())).collect());
        tracing::info!(
            services.len = self.services.len(),
            clocks.len = self.clocks.len(),
            "Loaded services"
        );

        if let Some(ref store) = self.store {
            // The rows of the dropped services are removed with them.
            let result = if imported {
                store.save_services(self.services_to_save()).await
            } else {
                store.import_services(self.services_to_save()).await
            };
            result.map_err(anyhow::Error::from)?;
        }
        Ok(())
    }

    async fn load_schedules(&mut self, cache_dir: &Path) -> Result<(), Error> {
        let imported = match self.store {
            Some(ref store) => store.is_imported().await.map_err(anyhow::Error::from)?,
            None => true,
        };
        if imported {
            let (service_ids, program_service_ids) = match self.store {
                Some(ref store) => (
                    store.service_ids().await.map_err(anyhow::Error::from)?,
                    store
                        .program_service_ids()
                        .await
                        .map_err(anyhow::Error::from)?,
                ),
                None => Default::default(),
            };
            // One service at a time, so that only its sections are in memory.
            for service_id in service_ids {
                // Made only if the database has none, which has been made by an older version.
                if !program_service_ids.contains(&service_id) {
                    self.prepare_schedule(service_id, Jst::today()).await;
                    self.collect_programs(service_id);
                    self.save_schedule_of(Some(service_id)).await;
                }
            }
        } else {
            let schedules = self.import_schedules(&cache_dir.join("schedules.json"));
            self.set_schedules(schedules);
            let service_ids = self.schedules.keys().copied().collect_vec();
            for service_id in service_ids {
                self.collect_programs(service_id);
            }
            self.save_schedules().await;
        }
        tracing::info!("Loaded schedules");
        Ok(())
    }

    // The file of the configurations which don't use the database.  It's not updated any more.
    fn import_schedules(&mut self, path: &Path) -> HashMap<ServiceId, Arc<EpgSchedule>> {
        let result = File::open(path).map_err(Error::from).and_then(|file| {
            let reader = BufReader::new(file);
            let schedules: Vec<(ServiceId, Arc<EpgSchedule>)> = serde_json::from_reader(reader)?;
            Ok(schedules)
        });
        match result {
            Ok(schedules) => {
                tracing::info!(?path, schedules.len = schedules.len(), "Import schedules");
                for (service_id, schedule) in schedules.iter() {
                    self.unsaved.extend(schedule.segment_keys(*service_id));
                }
                schedules.into_iter().collect()
            }
            Err(err) => {
                tracing::warn!(%err, ?path, "Nothing to import");
                Default::default()
            }
        }
    }

    fn set_schedules(&mut self, schedules: HashMap<ServiceId, Arc<EpgSchedule>>) {
        let today = Jst::today();
        self.schedules = schedules
            .into_iter()
            .filter(|(service_id, _)| {
                let contained = self.services.contains_key(service_id);
                if !contained {
                    tracing::debug!(
                        service.id = %service_id,
                        "Drop schedule for missing service"
                    );
                }
                contained
            })
            .map(|(service_id, mut sched)| {
                Arc::make_mut(&mut sched).update_start_index(today);
                (service_id, sched)
            })
            .collect();
    }

    fn services_to_save(&self) -> Services {
        Services {
            services: self.services.clone(),
            clocks: self.clocks.clone(),
        }
    }

    // What could not be saved is saved again with the next one, or with the schedules.
    async fn save_services(&self) {
        let Some(ref store) = self.store else {
            return;
        };
        match store.save_services(self.services_to_save()).await {
            Ok(()) => tracing::info!(
                services.len = self.services.len(),
                clocks.len = self.clocks.len(),
                "Saved services"
            ),
            Err(err) => tracing::error!(%err, "Failed to save services"),
        }
    }

    async fn save_schedules(&mut self) {
        self.save_schedule_of(None).await;
    }

    // Writes the changes of a service or of all the services, and releases their sections.
    // What could not be saved is kept and saved again later.
    async fn save_schedule_of(&mut self, target: Option<ServiceId>) {
        let Some(store) = self.store.clone() else {
            return;
        };
        let is_target = |service_id: ServiceId| target.is_none_or(|target| target == service_id);
        let segments = self
            .unsaved
            .iter()
            .filter(|key| is_target(key.service_id))
            .copied()
            .collect_vec();
        let service_ids = self
            .schedules
            .keys()
            .copied()
            .filter(|&service_id| is_target(service_id))
            .collect_vec();
        let schedules: HashMap<_, _> = service_ids
            .iter()
            .filter(|&service_id| self.services.contains_key(service_id))
            .filter_map(|service_id| {
                let sched = self.schedules.get(service_id)?;
                Some((*service_id, sched.clone()))
            })
            .collect();
        let num_segments = segments.len();
        let today = Jst::today();
        let write_programs_of: HashSet<ServiceId> = schedules
            .iter()
            .filter(|&(service_id, schedule)| {
                schedule.collected
                    && (self.programs_written.get(service_id) != Some(&today)
                        || segments.iter().any(|key| key.service_id == *service_id))
            })
            .map(|(&service_id, _)| service_id)
            .collect();
        let result = store
            .save(
                self.services_to_save(),
                schedules,
                segments.clone(),
                write_programs_of.clone(),
            )
            .await;
        match result {
            Ok(()) => {
                for key in segments.iter() {
                    self.unsaved.remove(key);
                }
                for service_id in write_programs_of {
                    self.programs_written.insert(service_id, today);
                }
                for service_id in service_ids {
                    let schedule = self.schedules.remove(&service_id);
                    // The programs have been written only if they are of the saved sections.
                    if schedule.is_some_and(|schedule| schedule.collected) {
                        self.programs.remove(&service_id);
                    }
                }
                if target.is_none() {
                    tracing::info!(segments.len = num_segments, "Saved schedules");
                }
            }
            Err(err) => tracing::error!(%err, "Failed to save schedules"),
        }
    }
}

#[async_trait]
impl<T> Actor for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn started(&mut self, ctx: &mut Context<Self>) {
        // It's guaranteed that no response is sent before cached EPG data is loaded.
        tracing::debug!("Started");
        if let Err(err) = self.load_cache().await {
            tracing::warn!(%err, "Failed to load the cache");
        }
        // Without the database, the schedules have been loaded from the JSON file.
        let service_ids = self.schedules.keys().copied().collect_vec();
        for service_id in service_ids {
            self.collect_programs(service_id);
        }

        let eit_feeder = ctx
            .spawn_actor(EitFeeder::new(
                self.config.clone(),
                self.tuner_manager.clone(),
                ctx.address().clone(),
            ))
            .await;

        let _ = ctx
            .spawn_actor(JobManager::new(
                self.config.clone(),
                self.tuner_manager.clone(),
                ctx.address().clone(),
                eit_feeder,
            ))
            .await;
    }

    async fn stopping(&mut self, _ctx: &mut Context<Self>) {
        tracing::debug!("Stopping...");
    }

    async fn stopped(&mut self, _ctx: &mut Context<Self>) {
        tracing::debug!("Stopped");
    }
}

// query channels

#[derive(Message)]
#[reply(Vec<MirakurunChannel>)]
pub struct QueryChannels;

#[async_trait]
impl<T> Handler<QueryChannels> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(
        &mut self,
        _msg: QueryChannels,
        _ctx: &mut Context<Self>,
    ) -> <QueryChannels as Message>::Reply {
        tracing::debug!(msg.name = "QueryChannels");
        self.config
            .channels
            .iter()
            .map(|config| MirakurunChannel {
                channel_type: config.channel_type,
                channel: config.channel.clone(),
                name: config.name.clone(),
                services: self
                    .services
                    .values()
                    .filter(|sv| {
                        sv.channel.channel_type == config.channel_type
                            && sv.channel.channel == config.channel
                    })
                    .cloned()
                    .map(|sv| sv.into())
                    .collect(),
            })
            .collect()
    }
}

// query channel

#[derive(Message)]
#[reply(Result<EpgChannel, Error>)]
pub struct QueryChannel {
    pub channel_type: ChannelType,
    pub channel: String,
}

#[async_trait]
impl<T> Handler<QueryChannel> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(
        &mut self,
        msg: QueryChannel,
        _ctx: &mut Context<Self>,
    ) -> <QueryChannel as Message>::Reply {
        tracing::debug!(
            msg.name = "QueryChannel",
            %msg.channel_type,
            msg.channel,
        );
        self.config
            .channels
            .iter()
            .find(|config| config.channel_type == msg.channel_type && config.channel == msg.channel)
            .cloned()
            .map(EpgChannel::from)
            .ok_or(Error::ChannelNotFound)
    }
}

// query services

#[derive(Message)]
#[reply(Arc<IndexMap<ServiceId, EpgService>>)]
pub struct QueryServices;

#[async_trait]
impl<T> Handler<QueryServices> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(
        &mut self,
        _msg: QueryServices,
        _ctx: &mut Context<Self>,
    ) -> <QueryServices as Message>::Reply {
        tracing::debug!(msg.name = "QueryServices");
        self.services.clone()
    }
}

// query service

#[derive(Message)]
#[reply(Result<EpgService, Error>)]
pub struct QueryService {
    pub service_id: ServiceId,
}

#[async_trait]
impl<T> Handler<QueryService> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(
        &mut self,
        msg: QueryService,
        _ctx: &mut Context<Self>,
    ) -> <QueryService as Message>::Reply {
        tracing::debug!(msg.name = "QueryService", %msg.service_id);
        self.services
            .get(&msg.service_id)
            .cloned()
            .ok_or(Error::ServiceNotFound)
    }
}

// query clock

#[derive(Message)]
#[reply(Result<Clock, Error>)]
pub struct QueryClock {
    pub service_id: ServiceId,
}

#[async_trait]
impl<T> Handler<QueryClock> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(
        &mut self,
        msg: QueryClock,
        _ctx: &mut Context<Self>,
    ) -> <QueryClock as Message>::Reply {
        tracing::debug!(msg.name = "QueryClock", %msg.service_id);
        self.clocks
            .get(&msg.service_id)
            .cloned()
            .ok_or(Error::ClockNotSynced)
    }
}

// query programs

#[derive(Message)]
#[reply(Result<Arc<IndexMap<Eid, EpgProgram>>, Error>)]
pub struct QueryPrograms {
    pub service_id: ServiceId,
}

#[async_trait]
impl<T> Handler<QueryPrograms> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(
        &mut self,
        msg: QueryPrograms,
        _ctx: &mut Context<Self>,
    ) -> <QueryPrograms as Message>::Reply {
        tracing::debug!(msg.name = "QueryPrograms", %msg.service_id);
        self.programs_of(msg.service_id).await
    }
}

// query programs of many services

#[derive(Message)]
#[reply(ProgramsReader)]
pub struct QueryProgramsReader;

#[async_trait]
impl<T> Handler<QueryProgramsReader> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(
        &mut self,
        _msg: QueryProgramsReader,
        _ctx: &mut Context<Self>,
    ) -> <QueryProgramsReader as Message>::Reply {
        tracing::debug!(msg.name = "QueryProgramsReader");
        ProgramsReader {
            programs: self.programs.clone(),
            store: self.store.clone(),
        }
    }
}

/// Reads programs outside the actor, which doesn't have to wait for the database.
pub struct ProgramsReader {
    // The programs which are not in the database.
    programs: HashMap<ServiceId, Arc<IndexMap<Eid, EpgProgram>>>,
    store: Option<Store>,
}

impl ProgramsReader {
    pub fn in_memory(programs: HashMap<ServiceId, Arc<IndexMap<Eid, EpgProgram>>>) -> Self {
        ProgramsReader {
            programs,
            store: None,
        }
    }

    /// Returns the JSON array of the programs of the services in the order of `service_ids`.
    pub async fn read_json(self, service_ids: Vec<ServiceId>) -> Result<Vec<u8>, Error> {
        match self.store {
            Some(store) => Ok(store
                .programs_json(service_ids, self.programs)
                .await
                .map_err(anyhow::Error::from)?),
            None => {
                let mut json = JsonArray::new();
                for programs in service_ids.iter().filter_map(|id| self.programs.get(id)) {
                    for program in programs.values() {
                        json.push(&store::program_json(program)?);
                    }
                }
                Ok(json.finish())
            }
        }
    }

    /// Returns the JSON of the program.
    pub async fn read_program_json(self, program_id: ProgramId) -> Result<Vec<u8>, Error> {
        let (service_id, eid) = program_id.into();
        let json = match (self.programs.get(&service_id), self.store) {
            (Some(programs), _) => programs.get(&eid).map(store::program_json).transpose()?,
            (None, Some(store)) => store
                .program_json(program_id)
                .await
                .map_err(anyhow::Error::from)?,
            (None, None) => None,
        };
        json.ok_or(Error::ProgramNotFound)
    }

    /// Returns the programs of each service in the order of `service_ids`.
    pub async fn read(
        self,
        service_ids: Vec<ServiceId>,
    ) -> Result<Vec<Arc<IndexMap<Eid, EpgProgram>>>, Error> {
        match self.store {
            Some(store) => Ok(store
                .programs_of_services(service_ids, self.programs)
                .await
                .map_err(anyhow::Error::from)?),
            None => Ok(service_ids
                .iter()
                .map(|service_id| self.programs.get(service_id).cloned().unwrap_or_default())
                .collect()),
        }
    }
}

// query programs by IDs

#[derive(Message)]
#[reply(Result<HashMap<ProgramId, EpgProgram>, Error>)]
pub struct QueryProgramsByIds {
    pub program_ids: Vec<ProgramId>,
}

#[async_trait]
impl<T> Handler<QueryProgramsByIds> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(
        &mut self,
        msg: QueryProgramsByIds,
        _ctx: &mut Context<Self>,
    ) -> <QueryProgramsByIds as Message>::Reply {
        tracing::debug!(msg.name = "QueryProgramsByIds", len = msg.program_ids.len());
        self.programs_by_ids(msg.program_ids).await
    }
}

// query program

#[derive(Message)]
#[reply(Result<EpgProgram, Error>)]
pub struct QueryProgram {
    pub program_id: ProgramId,
}

#[async_trait]
impl<T> Handler<QueryProgram> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(
        &mut self,
        msg: QueryProgram,
        _ctx: &mut Context<Self>,
    ) -> <QueryProgram as Message>::Reply {
        tracing::debug!(msg.name = "QueryProgram", %msg.program_id);
        self.find_program(msg.program_id).await
    }
}

// update services

#[derive(Message)]
pub struct UpdateServices {
    pub results: Vec<(EpgChannel, Option<IndexMap<ServiceId, EpgService>>)>,
}

#[async_trait]
impl<T> Handler<UpdateServices> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(&mut self, msg: UpdateServices, _ctx: &mut Context<Self>) {
        tracing::debug!(msg.name = "UpdateServices");
        self.update_services(msg.results).await;
    }
}

// update clocks

#[derive(Message)]
pub struct UpdateClocks {
    pub results: Vec<(EpgChannel, Option<HashMap<ServiceId, Clock>>)>,
}

#[async_trait]
impl<T> Handler<UpdateClocks> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(&mut self, msg: UpdateClocks, _ctx: &mut Context<Self>) {
        tracing::debug!(msg.name = "UpdateClocks");
        self.update_clocks(msg.results).await;
    }
}

// prepare schedule

#[derive(Message)]
pub struct PrepareSchedule {
    pub service_id: ServiceId,
}

#[async_trait]
impl<T> Handler<PrepareSchedule> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(&mut self, msg: PrepareSchedule, _ctx: &mut Context<Self>) {
        tracing::debug!(msg.name = "PrepareSchedule", %msg.service_id);
        self.prepare_schedule(msg.service_id, Jst::today()).await;
    }
}

// update schedule

#[derive(Message)]
pub struct UpdateSchedule {
    pub section: EitSection,
}

#[async_trait]
impl<T> Handler<UpdateSchedule> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(&mut self, msg: UpdateSchedule, _ctx: &mut Context<Self>) {
        tracing::debug!(
            msg.name = "UpdateSchedule",
            msg.service_id = %msg.section.service_id(),
            msg.section.table_id,
            msg.section.section_number,
            msg.section.last_section_number,
            msg.section.segment_last_section_number,
            msg.section.version_number,
        );
        self.update_schedule(msg.section);
    }
}

// flush schedule

#[derive(Message)]
pub struct FlushSchedule {
    pub service_id: ServiceId,
}

#[async_trait]
impl<T> Handler<FlushSchedule> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(&mut self, msg: FlushSchedule, _ctx: &mut Context<Self>) {
        tracing::debug!(msg.name = "FlushSchedule", %msg.service_id);
        self.flush_schedule(msg.service_id).await;
    }
}

// save schedules

#[derive(Message)]
pub struct SaveSchedules;

#[async_trait]
impl<T> Handler<SaveSchedules> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(&mut self, _msg: SaveSchedules, _ctx: &mut Context<Self>) {
        tracing::debug!(msg.name = "SaveSchedules");
        self.save_schedules().await;
    }
}

// register emitter

#[derive(Message)]
#[reply(usize)]
pub enum RegisterEmitter {
    ServicesUpdated(Emitter<ServicesUpdated>),
    ClocksUpdated(Emitter<ClocksUpdated>),
    ProgramsUpdated(Emitter<ProgramsUpdated>),
}

#[async_trait]
impl<T> Handler<RegisterEmitter> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(
        &mut self,
        msg: RegisterEmitter,
        ctx: &mut Context<Self>,
    ) -> <RegisterEmitter as Message>::Reply {
        match msg {
            RegisterEmitter::ServicesUpdated(emitter) => {
                let msg = ServicesUpdated {
                    services: self.services.clone(),
                };
                emitter.emit(msg).await;
                let id = self.service_updated.register(emitter);
                tracing::debug!(msg.name = "RegisterEmitter::ServicesUpdated", id);
                id
            }
            RegisterEmitter::ClocksUpdated(emitter) => {
                let msg = ClocksUpdated {
                    clocks: self.clocks.clone(),
                };
                emitter.emit(msg).await;
                let id = self.clocks_updated.register(emitter);
                tracing::debug!(msg.name = "RegisterEmitter::ClocksUpdated", id);
                id
            }
            RegisterEmitter::ProgramsUpdated(emitter) => {
                // Create a task to send messages.
                //
                // Sending many messages in the message handler may cause a dead lock
                // when the number of messages to be sent is larger than the capacity
                // of the emitter's channel.  See the issue #705 for example.
                let task = {
                    let mut service_ids = self.programs.keys().cloned().collect_vec();
                    if let Some(ref store) = self.store {
                        match store.program_service_ids().await {
                            Ok(ids) => service_ids.extend(ids),
                            Err(err) => tracing::error!(%err, "Failed to read programs"),
                        }
                        service_ids = service_ids.into_iter().unique().collect_vec();
                    }
                    let emitter = emitter.clone();
                    async move {
                        for service_id in service_ids.into_iter() {
                            emitter.emit(ProgramsUpdated { service_id }).await;
                        }
                    }
                };
                ctx.spawn_task(task);
                let id = self.programs_updated.register(emitter);
                tracing::debug!(msg.name = "RegisterEmitter::ProgramsUpdated", id);
                id
            }
        }
    }
}

// unregister emitter

#[derive(Message)]
pub enum UnregisterEmitter {
    ServicesUpdated(usize),
    ClocksUpdated(usize),
    ProgramsUpdated(usize),
}

#[async_trait]
impl<T> Handler<UnregisterEmitter> for Epg<T>
where
    T: Clone + Send + Sync + 'static,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
{
    async fn handle(&mut self, msg: UnregisterEmitter, _ctx: &mut Context<Self>) {
        match msg {
            UnregisterEmitter::ServicesUpdated(id) => {
                tracing::debug!(msg.name = "UnregisterEmitter::ServicesUpdated", id);
                self.service_updated.unregister(id);
            }
            UnregisterEmitter::ClocksUpdated(id) => {
                tracing::debug!(msg.name = "UnregisterEmitter::ClocksUpdated", id);
                self.clocks_updated.unregister(id);
            }
            UnregisterEmitter::ProgramsUpdated(id) => {
                tracing::debug!(msg.name = "UnregisterEmitter::ProgramsUpdated", id);
                self.programs_updated.unregister(id);
            }
        }
    }
}

// notifications

#[derive(Clone, Message)]
pub struct ServicesUpdated {
    pub services: Arc<IndexMap<ServiceId, EpgService>>,
}

#[derive(Clone, Message)]
pub struct ClocksUpdated {
    pub clocks: Arc<HashMap<ServiceId, Clock>>,
}

#[derive(Clone, Message)]
pub struct ProgramsUpdated {
    pub service_id: ServiceId,
}

// Removes an SQLite database together with its journals.
// A file of the older versions, which is a list of pairs.  It's not updated any more.
fn import_list<T, C>(path: &Path) -> C
where
    T: serde::de::DeserializeOwned,
    C: Default + FromIterator<(ServiceId, T)>,
{
    let result = File::open(path).map_err(Error::from).and_then(|file| {
        let list: Vec<(ServiceId, T)> = serde_json::from_reader(BufReader::new(file))?;
        Ok(list)
    });
    match result {
        Ok(list) => list.into_iter().collect(),
        Err(err) => {
            tracing::warn!(%err, ?path, "Nothing to import");
            Default::default()
        }
    }
}

fn remove_database(path: &Path) {
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let mut name = path.as_os_str().to_owned();
        name.push(suffix);
        if let Err(err) = std::fs::remove_file(&name) {
            if err.kind() != std::io::ErrorKind::NotFound {
                tracing::warn!(%err, ?name, "Failed to remove");
            }
        }
    }
}

// EpgSchedule holds sections of H-EIT[schedule basic] and H-EIT[schedule extended]
// for a particular service.  See ARIB TR-B14 for details.
#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct EpgSchedule {
    service_id: ServiceId,
    // EpgScheduleUnits are stored in chronological order.
    units: [EpgScheduleUnit; Self::MAX_DAYS],
    #[serde(skip)]
    start_index: usize, // used for implementing a ring buffer on `units`.
    #[serde(skip)]
    programs: Arc<IndexMap<Eid, EpgProgram>>,
    // Whether `programs` has been made from the current sections.
    #[serde(skip)]
    collected: bool,
}

impl EpgSchedule {
    const MAX_DAYS: usize = 9;

    fn new(service_id: ServiceId) -> Self {
        EpgSchedule {
            service_id,
            units: Default::default(),
            start_index: 0,
            programs: Default::default(),
            collected: false,
        }
    }

    fn update_start_index(&mut self, today: NaiveDate) {
        let result = self
            .units
            .iter()
            .map(|unit| unit.date())
            .enumerate()
            .filter_map(|(index, date)| date.map(|date| (index, date)))
            .min_by_key(|(_, date)| *date);

        match result {
            Some((index, date)) => {
                let delta = (today - date).num_days();
                let delta = delta % (Self::MAX_DAYS as i64);
                // `delta` may be a negative value.
                let delta = if delta >= 0 {
                    delta as usize
                } else {
                    (delta + (Self::MAX_DAYS as i64)) as usize
                };
                self.start_index = (index + delta) % Self::MAX_DAYS;
                debug_assert!((0..Self::MAX_DAYS).contains(&self.start_index));
            }
            None => self.start_index = 0,
        }
    }

    fn unit_of(&self, section: &EitSection) -> usize {
        (self.start_index + section.unit_index()) % Self::MAX_DAYS
    }

    fn is_changed_by(&self, section: &EitSection) -> bool {
        let unit = &self.units[self.unit_of(section)];
        unit.segments[section.segment_index_in_unit()].is_changed_by(section)
    }

    /// Returns the indexes of the unit and the segment which have been updated.
    fn update(&mut self, section: EitSection) -> (usize, usize) {
        let i = self.unit_of(&section);
        let segment = section.segment_index_in_unit();
        self.units[i].update(section);
        self.collected = false;
        (i, segment)
    }

    /// The keys of the segments which have any section.
    fn segment_keys(&self, service_id: ServiceId) -> impl Iterator<Item = SegmentKey> + '_ {
        self.units.iter().enumerate().flat_map(move |(unit, u)| {
            u.segments
                .iter()
                .enumerate()
                .filter(|(_, segment)| !segment.is_empty())
                .map(move |(segment, _)| SegmentKey {
                    service_id,
                    unit,
                    segment,
                })
        })
    }

    fn collect_programs(&mut self) {
        let service_id = self.service_id;
        // Start from the previous day in order to collect programs in chronological order.
        let start_index = if self.start_index > 0 {
            self.start_index - 1
        } else {
            Self::MAX_DAYS - 1
        };
        // Pre-allocate the buffer with the previous size in order to reduce the number of re-allocations.
        let mut programs = IndexMap::with_capacity(self.programs.len());
        for n in 0..Self::MAX_DAYS {
            let i = (start_index + n) % Self::MAX_DAYS;
            self.units[i].collect_programs(service_id, &mut programs);
        }
        programs.shrink_to_fit();
        self.programs = Arc::new(programs);
        self.collected = true;
    }
}

// This type holds TV program information for 1 day.
#[derive(Clone, Default, Deserialize, Serialize)]
struct EpgScheduleUnit {
    // Segments are stored in chronological order starting from the midnight.
    segments: [EpgSegment; Self::NUM_SEGMENTS],
}

impl EpgScheduleUnit {
    // 8 segments are used for 1 day.
    const NUM_SEGMENTS: usize = 8;

    fn date(&self) -> Option<NaiveDate> {
        self.segments.iter().find_map(|segment| segment.date())
    }

    fn update(&mut self, section: EitSection) {
        let i = section.segment_index_in_unit();
        self.segments[i].update(section);
    }

    fn collect_programs(&self, service_id: ServiceId, programs: &mut IndexMap<Eid, EpgProgram>) {
        for segment in self.segments.iter() {
            segment.collect_programs(service_id, programs)
        }
    }
}

// This type holds TV program information for 3 hours.
#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct EpgSegment {
    // Sections of EIT[schedule basic].
    // table_id in 0x50..=0x57.
    basic_sections: [Option<EpgSection>; Self::NUM_SECTIONS],
    // Sections of EIT[schedule extended].
    // table_id in 0x58..=0x5F.
    extended_sections: [Option<EpgSection>; Self::NUM_SECTIONS],
}

impl EpgSegment {
    const NUM_SECTIONS: usize = 8;

    fn date(&self) -> Option<NaiveDate> {
        self.basic_sections
            .iter()
            .filter_map(|section| section.as_ref())
            .find_map(|section| section.date())
    }

    fn is_empty(&self) -> bool {
        self.basic_sections
            .iter()
            .chain(self.extended_sections.iter())
            .all(Option::is_none)
    }

    // Whether `update()` changes anything.
    fn is_changed_by(&self, section: &EitSection) -> bool {
        let sections = if section.is_basic() {
            &self.basic_sections
        } else {
            &self.extended_sections
        };
        let n = section.last_section_index() + 1;
        if sections.iter().skip(n).any(Option::is_some) {
            return true;
        }
        match sections[section.section_index()] {
            Some(ref current) => {
                current.version != section.version_number || current.events != section.events
            }
            None => true,
        }
    }

    fn update(&mut self, section: EitSection) {
        let sections = if section.is_basic() {
            &mut self.basic_sections
        } else {
            &mut self.extended_sections
        };

        let n = section.last_section_index() + 1;
        for section in sections.iter_mut().take(Self::NUM_SECTIONS).skip(n) {
            *section = None;
        }

        let i = section.section_index();
        sections[i] = Some(EpgSection::from(section));
    }

    fn collect_programs(&self, service_id: ServiceId, programs: &mut IndexMap<Eid, EpgProgram>) {
        let sections = self
            .extended_sections
            .iter()
            .chain(self.basic_sections.iter());
        for section in sections.flatten() {
            section.collect_programs(service_id, programs)
        }
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct EpgSection {
    version: u8,
    // Events are stored in chronological order.
    events: Vec<EitEvent>,
}

impl EpgSection {
    fn date(&self) -> Option<NaiveDate> {
        self.events
            .first()
            .map(|event| event.start_time().unwrap().date_naive())
    }

    fn collect_programs(&self, service_id: ServiceId, programs: &mut IndexMap<Eid, EpgProgram>) {
        let events = self
            .events
            .iter()
            // Remove programs with undefined start time.
            .filter(|event| event.start_time.is_some())
            // Remove programs with undefined duration.
            // TODO: Undefined duration in EIT[schedule] might be allowed?
            .filter(|event| event.duration.is_some());
        for event in events {
            let program_id = ProgramId::from((service_id, event.event_id));
            programs
                .entry(event.event_id)
                .or_insert(EpgProgram::new(program_id))
                .update(event);
        }
    }
}

impl From<EitSection> for EpgSection {
    fn from(section: EitSection) -> Self {
        EpgSection {
            version: section.version_number,
            events: section.events,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct EpgChannel {
    pub name: String,
    #[serde(rename = "type")]
    pub channel_type: ChannelType,
    pub channel: String,
    #[serde(default)]
    pub extra_args: String,
    pub services: Vec<Sid>,
    pub excluded_services: Vec<Sid>,
}

impl fmt::Display for EpgChannel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.channel_type, self.channel)
    }
}

impl From<ChannelConfig> for EpgChannel {
    fn from(config: ChannelConfig) -> Self {
        EpgChannel {
            name: config.name,
            channel_type: config.channel_type,
            channel: config.channel,
            extra_args: config.extra_args,
            services: config.services,
            excluded_services: config.excluded_services,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EpgService {
    pub id: ServiceId,
    #[serde(rename = "type")]
    pub service_type: u16,
    #[serde(default)]
    pub logo_id: i16,
    #[serde(default)]
    pub remote_control_key_id: u16,
    pub name: String,
    pub channel: EpgChannel,
}

impl EpgService {
    pub fn nid(&self) -> Nid {
        self.id.nid()
    }

    pub fn sid(&self) -> Sid {
        self.id.sid()
    }
}

impl From<EpgService> for MirakurunChannelService {
    fn from(val: EpgService) -> Self {
        Self {
            id: val.id,
            service_id: val.sid(),
            network_id: val.nid(),
            name: val.name,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct EpgProgram {
    pub id: ProgramId,
    #[serde(with = "ts_milliseconds_option")]
    pub start_at: Option<DateTime<Jst>>,
    #[serde(with = "duration_milliseconds_option")]
    pub duration: Option<Duration>,
    pub scrambled: bool,
    pub name: Option<String>,
    pub description: Option<String>,
    pub extended: Option<IndexMap<String, String>>,
    pub video: Option<ComponentDescriptor>,
    pub audios: HashMap<u8, AudioComponentDescriptor>, // component_tag -> value
    pub genres: Option<Vec<EpgGenre>>,
    pub series: Option<SeriesDescriptor>,
    pub event_group: Option<EventGroupDescriptor>,
}

impl EpgProgram {
    pub fn new(id: ProgramId) -> Self {
        Self {
            id,
            start_at: None,
            duration: None,
            scrambled: false,
            name: None,
            description: None,
            extended: None,
            video: None,
            audios: HashMap::new(), // assumed that component_tag is unique in the same event
            genres: None,
            series: None,
            event_group: None,
        }
    }

    pub fn eid(&self) -> Eid {
        self.id.eid()
    }

    pub fn name(&self) -> &str {
        self.name.as_deref().unwrap_or("NO TITLE")
    }

    pub fn end_at(&self) -> Option<DateTime<Jst>> {
        self.start_at
            .zip(self.duration)
            .map(|(start_at, duration)| start_at + duration)
    }

    pub fn update(&mut self, event: &EitEvent) {
        debug_assert!(event.start_time().is_some());
        debug_assert!(event.duration().is_some());
        self.start_at = event.start_time();
        self.duration = event.duration();
        self.scrambled = event.scrambled;
        for desc in event.descriptors.iter() {
            match desc {
                EitDescriptor::ShortEvent { event_name, text } => {
                    self.name.clone_from(event_name);
                    self.description.clone_from(text);
                }
                EitDescriptor::Component(value) => {
                    self.video = Some(value.clone());
                }
                EitDescriptor::AudioComponent(value) => {
                    self.audios
                        .entry(value.component_tag)
                        .and_modify(|entry| *entry = value.clone())
                        .or_insert_with(|| value.clone());
                }
                EitDescriptor::Content { nibbles } => {
                    self.genres = Some(
                        nibbles
                            .iter()
                            .map(|nibble| EpgGenre::new(*nibble))
                            .collect(),
                    );
                }
                EitDescriptor::Series(value) => {
                    self.series = Some(value.clone());
                }
                EitDescriptor::EventGroup(value) => {
                    self.event_group = Some(value.clone());
                }
                EitDescriptor::ExtendedEvent { items } => {
                    let mut map = IndexMap::new();
                    map.extend(items.clone());
                    self.extended = Some(map);
                }
            }
        }
    }
}

impl EitSection {
    fn unit_index(&self) -> usize {
        // A single table holds TV program information for 4 days.
        (self.table_id as usize % 8) * 4 + self.segment_index() / EpgScheduleUnit::NUM_SEGMENTS
    }

    fn segment_index_in_unit(&self) -> usize {
        self.segment_index() % EpgScheduleUnit::NUM_SEGMENTS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_util;
    use assert_matches::assert_matches;
    use chrono::Datelike;
    use test_log::test;

    #[test(tokio::test)]
    async fn test_update_services() {
        let mut epg = Epg::new(Arc::new(Default::default()), TunerManagerStub);

        let ch1 = channel!("ch1", ChannelType::GR, "1");
        let ch2 = channel!("ch2", ChannelType::GR, "2");

        let id1_1 = ServiceId::from((1, 1));
        let id1_2 = ServiceId::from((1, 2));
        let id2_3 = ServiceId::from((2, 3));
        let id2_4 = ServiceId::from((2, 4));

        // initial update

        let results = vec![
            (
                ch1.clone(),
                Some(indexmap::indexmap! {
                    id1_1 => service!(id1_1, "sv1", ch1.clone()),
                    id1_2 => service!(id1_2, "sv2", ch1.clone()),
                }),
            ),
            (
                ch2.clone(),
                Some(indexmap::indexmap! {
                    id2_3 => service!(id2_3, "sv3", ch2.clone()),
                    id2_4 => service!(id2_4, "sv4", ch2.clone()),
                }),
            ),
        ];

        epg.update_services(results).await;
        {
            let iter = epg.services.values().map(|sv| &sv.name);
            assert!(iter.eq(["sv1", "sv2", "sv3", "sv4"].iter()));
        }

        // update with a complete list

        let results = vec![
            (
                ch1.clone(),
                Some(indexmap::indexmap! {
                    id1_1 => service!(id1_1, "sv1", ch1.clone()),
                    id1_2 => service!(id1_2, "sv2", ch1.clone()),
                }),
            ),
            (
                ch2.clone(),
                Some(indexmap::indexmap! {
                    id2_3 => service!(id2_3, "sv3", ch2.clone()),
                    id2_4 => service!(id2_4, "sv4", ch2.clone()),
                }),
            ),
        ];

        epg.update_services(results).await;
        {
            let iter = epg.services.values().map(|sv| &sv.name);
            assert!(iter.eq(["sv1", "sv2", "sv3", "sv4"].iter()));
        }

        // update with an incomplete list

        let results = vec![
            (ch1.clone(), None),
            (
                ch2.clone(),
                Some(indexmap::indexmap! {
                    id2_3 => service!(id2_3, "sv3", ch2.clone()),
                    id2_4 => service!(id2_4, "sv4", ch2.clone()),
                }),
            ),
        ];

        epg.update_services(results).await;
        {
            let iter = epg.services.values().map(|sv| &sv.name);
            assert!(iter.eq(["sv1", "sv2", "sv3", "sv4"].iter()));
        }

        // update with a new service

        let results = vec![
            (
                ch1.clone(),
                Some(indexmap::indexmap! {
                    id1_1 => service!(id1_1, "sv1.new", ch1.clone()),
                }),
            ),
            (ch2.clone(), None),
        ];

        epg.update_services(results).await;
        {
            let iter = epg.services.values().map(|sv| &sv.name);
            assert!(iter.eq(["sv1.new", "sv3", "sv4"].iter()));
        }
    }

    #[test(tokio::test)]
    async fn test_update_services_purge_garbage_schedules() {
        let mut epg = Epg::new(Arc::new(Default::default()), TunerManagerStub);
        let id = ServiceId::from((1, 2));
        epg.schedules.insert(id, Arc::new(EpgSchedule::new(id)));
        assert!(!epg.schedules.is_empty());
        let id = ServiceId::from((1, 1));
        let sv = create_epg_service(id, ChannelType::GR);
        let ch = sv.channel.clone();
        epg.update_services(vec![(
            ch,
            Some(indexmap::indexmap! {
                id => sv,
            }),
        )])
        .await;
        assert!(epg.schedules.is_empty());
    }

    #[test(tokio::test)]
    async fn test_sections_are_in_memory_only_while_collected() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        epg.prepare_schedule(id, Jst::today()).await;
        epg.update_schedule(create_eit_section(id, 1));
        epg.flush_schedule(id).await;
        assert!(epg.schedules.is_empty());
        assert!(epg.programs.is_empty());
        assert_eq!(saved_version(temp_dir.path(), id).await, Some(1));

        // Loaded again at the next collection.
        epg.prepare_schedule(id, Jst::today()).await;
        assert_eq!(memory_version(&epg, id), 1);
        epg.update_schedule(create_eit_section(id, 2));
        epg.flush_schedule(id).await;
        assert_eq!(saved_version(temp_dir.path(), id).await, Some(2));
    }

    #[test(tokio::test)]
    async fn test_programs_are_read_from_database() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        let section = |events: &[(u16, i64)]| {
            let mut section = create_eit_section(id, 1);
            section.events = events
                .iter()
                .map(|&(event_id, minutes)| EitEvent {
                    event_id: event_id.into(),
                    start_time: Some(Jst::now().timestamp_millis()),
                    duration: Some(minutes * 60000),
                    scrambled: false,
                    descriptors: Vec::new(),
                })
                .collect();
            section
        };

        epg.prepare_schedule(id, Jst::today()).await;
        epg.update_schedule(section(&[(1, 30), (2, 30)]));
        epg.flush_schedule(id).await;
        assert!(epg.schedules.is_empty());
        let programs = epg.programs_of(id).await.unwrap();
        assert!(programs.keys().copied().eq([1.into(), 2.into()]));
        let program_id = ProgramId::from((id, Eid::from(2)));
        assert_matches!(epg.find_program(program_id).await, Ok(program) => {
            assert_eq!(program.duration, Some(Duration::minutes(30)));
        });

        // The program 1 is removed, and the program 2 is changed.
        epg.prepare_schedule(id, Jst::today()).await;
        epg.update_schedule(section(&[(2, 45), (3, 30)]));
        epg.flush_schedule(id).await;
        let programs = epg.programs_of(id).await.unwrap();
        assert!(programs.keys().copied().eq([2.into(), 3.into()]));
        // The read model is the same as the one made from the programs.
        let reader = ProgramsReader {
            programs: Default::default(),
            store: epg.store.clone(),
        };
        let expected = programs
            .values()
            .cloned()
            .map(crate::models::MirakurunProgram::from)
            .collect_vec();
        assert_eq!(
            reader.read_json(vec![id]).await.unwrap(),
            serde_json::to_vec(&expected).unwrap()
        );
        assert_matches!(epg.find_program(program_id).await, Ok(program) => {
            assert_eq!(program.duration, Some(Duration::minutes(45)));
        });
        assert_matches!(
            epg.find_program(ProgramId::from((id, Eid::from(1)))).await,
            Err(Error::ProgramNotFound)
        );

        // Kept after a restart.
        let restarted = create_epg_with_store(temp_dir.path(), id).await;
        assert!(restarted.schedules.is_empty());
        assert_eq!(restarted.programs_of(id).await.unwrap().len(), 2);
    }

    #[test(tokio::test)]
    async fn test_programs_which_are_not_saved_are_read_from_memory() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        epg.prepare_schedule(id, Jst::today()).await;
        let mut section = create_eit_section(id, 1);
        section.events = vec![EitEvent {
            event_id: 1.into(),
            start_time: Some(Jst::now().timestamp_millis()),
            duration: Some(60000),
            scrambled: false,
            descriptors: Vec::new(),
        }];
        epg.update_schedule(section);

        let conn = rusqlite::Connection::open(temp_dir.path().join("epg.sqlite3")).unwrap();
        conn.execute_batch("ALTER TABLE segments RENAME TO renamed")
            .unwrap();
        epg.flush_schedule(id).await;
        assert_eq!(epg.programs_of(id).await.unwrap().len(), 1);
        assert!(
            epg.find_program(ProgramId::from((id, Eid::from(1))))
                .await
                .is_ok()
        );

        // Released once saved.
        conn.execute_batch("ALTER TABLE renamed RENAME TO segments")
            .unwrap();
        epg.save_schedules().await;
        assert!(epg.programs.is_empty());
        assert_eq!(epg.programs_of(id).await.unwrap().len(), 1);

        // An error is not treated as no programs.
        conn.execute_batch("ALTER TABLE programs RENAME TO renamed")
            .unwrap();
        assert!(epg.programs_of(id).await.is_err());
    }

    #[test(tokio::test)]
    async fn test_save_only_changed_segments() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        epg.prepare_schedule(id, Jst::today()).await;
        epg.update_schedule(create_eit_section(id, 1));
        assert_eq!(epg.unsaved.len(), 1);
        epg.save_schedules().await;
        assert!(epg.unsaved.is_empty());
        epg.prepare_schedule(id, Jst::today()).await;

        // The same section as the saved one.
        epg.update_schedule(create_eit_section(id, 1));
        assert!(epg.unsaved.is_empty());

        // Another section in the same segment.
        let mut section = create_eit_section(id, 1);
        section.section_number = 1;
        section.segment_last_section_number = 1;
        epg.update_schedule(section);
        assert_eq!(epg.unsaved.len(), 1);
        epg.unsaved.clear();

        // It's removed by a section which says that the segment has only one section.
        epg.update_schedule(create_eit_section(id, 1));
        assert_eq!(epg.unsaved.len(), 1);
    }

    #[test(tokio::test)]
    async fn test_save_schedules_fails() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        epg.prepare_schedule(id, Jst::today()).await;
        epg.update_schedule(create_eit_section(id, 1));

        let conn = rusqlite::Connection::open(temp_dir.path().join("epg.sqlite3")).unwrap();
        conn.execute_batch("ALTER TABLE segments RENAME TO renamed")
            .unwrap();
        epg.save_schedules().await;
        assert_eq!(epg.unsaved.len(), 1);
        assert_eq!(memory_version(&epg, id), 1);

        // Saved next time.
        conn.execute_batch("ALTER TABLE renamed RENAME TO segments")
            .unwrap();
        epg.save_schedules().await;
        assert!(epg.unsaved.is_empty());
        assert_eq!(saved_version(temp_dir.path(), id).await, Some(1));
    }

    #[test(tokio::test)]
    async fn test_remove_schedules_of_removed_service() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        epg.prepare_schedule(id, Jst::today()).await;
        epg.update_schedule(create_eit_section(id, 1));
        epg.save_schedules().await;

        epg.update_services(Vec::new()).await;
        epg.save_schedules().await;
        assert_eq!(saved_version(temp_dir.path(), id).await, None);
    }

    #[test(tokio::test)]
    async fn test_services_and_clocks_are_kept_in_database() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id1 = ServiceId::from((1, 1));
        let id2 = ServiceId::from((1, 2));
        let mut epg = create_epg_with_store(temp_dir.path(), id1).await;
        let channel = create_epg_service(id1, ChannelType::GR).channel;
        // The order of the scan is kept, not the order of the IDs.
        epg.update_services(vec![(channel.clone(), Some(create_services(&[id2, id1])))])
            .await;
        let unknown = ServiceId::from((9, 9));
        epg.update_clocks(vec![(
            channel.clone(),
            Some(HashMap::from([
                (id1, create_clock(1)),
                (unknown, create_clock(2)),
            ])),
        )])
        .await;
        std::fs::remove_file(temp_dir.path().join("services.json")).unwrap();

        let mut restarted = create_epg_with_cache_dir(temp_dir.path());
        restarted.load_cache().await.unwrap();
        assert!(restarted.services.keys().copied().eq([id2, id1]));
        assert_eq!(restarted.clocks.len(), 1);
        assert_eq!(restarted.clocks[&id1].time, 1);

        // Removed because the channel has been removed from the configuration.
        let mut config = Config::default();
        config.epg.cache_dir = Some(temp_dir.path().to_owned());
        let mut reconfigured = Epg::new(Arc::new(config), TunerManagerStub);
        reconfigured.load_cache().await.unwrap();
        assert!(reconfigured.services.is_empty());
        assert_eq!(count_rows(temp_dir.path(), "services"), 0);
        assert_eq!(count_rows(temp_dir.path(), "clocks"), 0);
    }

    #[test(tokio::test)]
    async fn test_rows_of_removed_service_are_removed_with_it() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        let channel = create_epg_service(id, ChannelType::GR).channel;
        epg.update_clocks(vec![(
            channel.clone(),
            Some(HashMap::from([(id, create_clock(1))])),
        )])
        .await;
        epg.prepare_schedule(id, Jst::today()).await;
        epg.update_schedule(create_eit_section_with_event(id));
        epg.flush_schedule(id).await;
        for table in ["services", "clocks", "segments", "programs"] {
            assert_eq!(count_rows(temp_dir.path(), table), 1, "{table}");
        }

        // Without waiting for the next saving of the schedules.
        epg.update_services(vec![(channel.clone(), Some(Default::default()))])
            .await;
        for table in ["services", "clocks", "segments", "programs"] {
            assert_eq!(count_rows(temp_dir.path(), table), 0, "{table}");
        }

        // It comes back, and is collected again.
        epg.update_services(vec![(channel, Some(create_services(&[id])))])
            .await;
        epg.prepare_schedule(id, Jst::today()).await;
        epg.update_schedule(create_eit_section_with_event(id));
        epg.flush_schedule(id).await;
        for table in ["services", "segments", "programs"] {
            assert_eq!(count_rows(temp_dir.path(), table), 1, "{table}");
        }
    }

    #[test(tokio::test)]
    async fn test_schedule_of_unknown_service_does_not_block_saving() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let unknown = ServiceId::from((9, 9));
        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        for id in [unknown, id] {
            epg.prepare_schedule(id, Jst::today()).await;
            epg.update_schedule(create_eit_section(id, 1));
        }
        epg.save_schedules().await;
        assert_eq!(saved_version(temp_dir.path(), id).await, Some(1));
        assert_eq!(saved_version(temp_dir.path(), unknown).await, None);
    }

    #[test(tokio::test)]
    async fn test_save_services_fails() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id1 = ServiceId::from((1, 1));
        let id2 = ServiceId::from((1, 2));
        let mut epg = create_epg_with_store(temp_dir.path(), id1).await;
        let channel = create_epg_service(id1, ChannelType::GR).channel;

        let conn = rusqlite::Connection::open(temp_dir.path().join("epg.sqlite3")).unwrap();
        conn.execute_batch(
            "CREATE TRIGGER fail BEFORE INSERT ON services BEGIN SELECT RAISE(ABORT, 'no'); END",
        )
        .unwrap();
        epg.update_services(vec![(channel, Some(create_services(&[id1, id2])))])
            .await;
        // The latest services are served though they are not saved.
        assert_eq!(epg.services.len(), 2);
        assert_eq!(count_rows(temp_dir.path(), "services"), 1);

        // Saved with the schedules, which refer to them.
        conn.execute_batch("DROP TRIGGER fail").unwrap();
        epg.prepare_schedule(id2, Jst::today()).await;
        epg.update_schedule(create_eit_section(id2, 1));
        epg.save_schedules().await;
        assert_eq!(count_rows(temp_dir.path(), "services"), 2);
        assert_eq!(saved_version(temp_dir.path(), id2).await, Some(1));
    }

    #[test(tokio::test)]
    async fn test_migrate_from_version_3() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let orphan = ServiceId::from((9, 9));
        let mut schedule = EpgSchedule::new(id);
        schedule.update(create_eit_section_with_event(id));
        let data = serde_json::to_string(&schedule.units[0].segments[0]).unwrap();
        let conn = rusqlite::Connection::open(temp_dir.path().join("epg.sqlite3")).unwrap();
        conn.execute_batch(
            "CREATE TABLE segments (service_id INTEGER NOT NULL, unit INTEGER NOT NULL,
                 segment INTEGER NOT NULL, data TEXT NOT NULL,
                 PRIMARY KEY (service_id, unit, segment)) STRICT;
             CREATE TABLE meta (key TEXT PRIMARY KEY) STRICT;
             CREATE TABLE programs (program_id INTEGER PRIMARY KEY, service_id INTEGER NOT NULL,
                 seq INTEGER NOT NULL, data TEXT NOT NULL, api TEXT NOT NULL) STRICT;
             CREATE INDEX programs_service_id ON programs (service_id, seq);
             INSERT INTO meta (key) VALUES ('imported');
             PRAGMA user_version = 3;",
        )
        .unwrap();
        for id in [id, orphan] {
            conn.execute(
                "INSERT INTO segments (service_id, unit, segment, data) VALUES (?1, 0, 0, ?2)",
                rusqlite::params![id.value() as i64, data],
            )
            .unwrap();
        }
        drop(conn);

        let epg = create_epg_with_store(temp_dir.path(), id).await;
        assert_eq!(saved_version(temp_dir.path(), id).await, Some(1));
        assert_eq!(saved_version(temp_dir.path(), orphan).await, None);
        // Made again from the sections.
        assert_eq!(epg.programs_of(id).await.unwrap().len(), 1);
        assert_eq!(count_rows(temp_dir.path(), "services"), 1);
    }

    #[test(tokio::test)]
    async fn test_import_schedules() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let mut schedule = EpgSchedule::new(id);
        schedule.update(create_eit_section(id, 1));
        let json_path = temp_dir.path().join("schedules.json");
        assert!(file_util::save_json(vec![(id, &schedule)], &json_path));

        create_epg_with_store(temp_dir.path(), id).await;
        assert_eq!(saved_version(temp_dir.path(), id).await, Some(1));

        // Imported only once.
        schedule.update(create_eit_section(id, 2));
        assert!(file_util::save_json(vec![(id, &schedule)], &json_path));
        create_epg_with_store(temp_dir.path(), id).await;
        assert_eq!(saved_version(temp_dir.path(), id).await, Some(1));
    }

    #[test(tokio::test)]
    async fn test_broken_database_is_removed() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        std::fs::write(temp_dir.path().join("epg.sqlite3"), [0xFF; 4096]).unwrap();

        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        epg.prepare_schedule(id, Jst::today()).await;
        epg.update_schedule(create_eit_section(id, 1));
        epg.save_schedules().await;
        assert_eq!(saved_version(temp_dir.path(), id).await, Some(1));
    }

    #[test]
    fn test_epg_schedule_update_start_index() {
        let id = ServiceId::from((1, 2));
        let mut sched = EpgSchedule::new(id);
        assert_eq!(sched.start_index, 0);
        assert!(sched.units.iter().all(|unit| unit.date().is_none()));

        sched.update_start_index(Jst::today());
        assert_eq!(sched.start_index, 0);

        let mut date = Jst::today();
        for unit in sched.units.iter_mut().take(EpgSchedule::MAX_DAYS) {
            unit.segments[0].basic_sections[0] = Some(create_epg_section(date));
            assert_matches!(unit.date(), Some(v) => assert_eq!(v, date));
            date = date.succ_opt().unwrap();
        }

        sched.update_start_index(Jst::today());
        assert_eq!(sched.start_index, 0);

        sched.update_start_index(Jst::today().succ_opt().unwrap());
        assert_eq!(sched.start_index, 1);

        sched.update_start_index(Jst::today().pred_opt().unwrap());
        assert_eq!(sched.start_index, 8);

        sched.update_start_index(date); // today + 9 days
        assert_eq!(sched.start_index, 0);
    }

    #[test]
    fn test_epg_schedule_update() {
        let id = ServiceId::from((1, 2));

        let mut sched = EpgSchedule::new(id);
        sched.update(EitSection {
            original_network_id: id.nid(),
            transport_stream_id: 0.into(),
            service_id: id.sid(),
            table_id: 0x50, // unit-index(0)
            section_number: 0x00,
            last_section_number: 0xF8,
            segment_last_section_number: 0x00,
            version_number: 1,
            events: Vec::new(),
        });
        assert!(sched.units[0].segments[0].basic_sections[0].is_some());

        let mut sched = EpgSchedule::new(id);
        sched.update(EitSection {
            original_network_id: id.nid(),
            transport_stream_id: 0.into(),
            service_id: id.sid(),
            table_id: 0x51, // unit-index(4)
            section_number: 0x00,
            last_section_number: 0xF8,
            segment_last_section_number: 0x00,
            version_number: 1,
            events: Vec::new(),
        });
        assert!(sched.units[4].segments[0].basic_sections[0].is_some());

        let mut sched = EpgSchedule::new(id);
        sched.start_index = 5;
        sched.update(EitSection {
            original_network_id: id.nid(),
            transport_stream_id: 0.into(),
            service_id: id.sid(),
            table_id: 0x51, // unit-index(4)
            section_number: 0x00,
            last_section_number: 0xF8,
            segment_last_section_number: 0x00,
            version_number: 1,
            events: Vec::new(),
        });
        // The unit-index of the section must wrap around to 0.
        assert!(sched.units[0].segments[0].basic_sections[0].is_some());
    }

    #[test]
    fn test_epg_segment_update() {
        let mut segment: EpgSegment = Default::default();

        segment.update(EitSection {
            original_network_id: 1.into(),
            transport_stream_id: 0.into(),
            service_id: 2.into(),
            table_id: 0x50,
            section_number: 0x01,
            last_section_number: 0xF8,
            segment_last_section_number: 0x01,
            version_number: 1,
            events: Vec::new(),
        });
        assert!(segment.basic_sections[0].is_none());
        assert!(segment.basic_sections[1].is_some());

        segment.update(EitSection {
            original_network_id: 1.into(),
            transport_stream_id: 0.into(),
            service_id: 2.into(),
            table_id: 0x50,
            section_number: 0x00,
            last_section_number: 0xF8,
            segment_last_section_number: 0x00,
            version_number: 1,
            events: Vec::new(),
        });
        assert!(segment.basic_sections[0].is_some());
        assert!(segment.basic_sections[1].is_none());
    }

    fn create_epg_service(id: ServiceId, channel_type: ChannelType) -> EpgService {
        service!(id, "Service", channel!("Ch", channel_type, "ch"))
    }

    fn create_epg_section(date: NaiveDate) -> EpgSection {
        let start_time = date
            .and_hms_opt(0, 0, 0)
            .unwrap()
            .and_local_timezone(Jst)
            .unwrap()
            .timestamp_millis();
        EpgSection {
            version: 1,
            events: vec![EitEvent {
                event_id: (date.day() as u16).into(),
                start_time: Some(start_time),
                duration: Some(30 * 60000), // 30min
                scrambled: false,
                descriptors: Vec::new(),
            }],
        }
    }

    fn create_epg_with_cache_dir(cache_dir: &Path) -> Epg<TunerManagerStub> {
        let mut config = Config::default();
        config.epg.cache_dir = Some(cache_dir.to_owned());
        config.channels = vec![ChannelConfig {
            name: "Ch".to_string(),
            channel_type: ChannelType::GR,
            channel: "ch".to_string(),
            extra_args: "".to_string(),
            services: vec![],
            excluded_services: vec![],
            disabled: false,
        }];
        Epg::new(Arc::new(config), TunerManagerStub)
    }

    fn create_eit_section(id: ServiceId, version_number: u8) -> EitSection {
        EitSection {
            original_network_id: id.nid(),
            transport_stream_id: 0.into(),
            service_id: id.sid(),
            table_id: 0x50,
            section_number: 0x00,
            last_section_number: 0xF8,
            segment_last_section_number: 0x00,
            version_number,
            events: Vec::new(),
        }
    }

    // An EPG which has the service and has loaded the schedules in `cache_dir`.
    async fn create_epg_with_store(cache_dir: &Path, id: ServiceId) -> Epg<TunerManagerStub> {
        // Ignored once it has been imported.
        let services = vec![(id, create_epg_service(id, ChannelType::GR))];
        assert!(file_util::save_json(
            services,
            cache_dir.join("services.json")
        ));
        let mut epg = create_epg_with_cache_dir(cache_dir);
        epg.load_cache().await.unwrap();
        epg
    }

    fn count_rows(cache_dir: &Path, table: &str) -> i64 {
        rusqlite::Connection::open(cache_dir.join("epg.sqlite3"))
            .unwrap()
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap()
    }

    fn create_services(ids: &[ServiceId]) -> IndexMap<ServiceId, EpgService> {
        ids.iter()
            .map(|&id| (id, create_epg_service(id, ChannelType::GR)))
            .collect()
    }

    fn create_clock(time: i64) -> Clock {
        Clock {
            pid: 0x1FF,
            pcr: 0,
            time,
        }
    }

    fn create_eit_section_with_event(id: ServiceId) -> EitSection {
        let mut section = create_eit_section(id, 1);
        section.events = vec![EitEvent {
            event_id: 1.into(),
            start_time: Some(Jst::now().timestamp_millis()),
            duration: Some(60000),
            scrambled: false,
            descriptors: Vec::new(),
        }];
        section
    }

    // The version of the section in the database, read as at a restart.
    async fn saved_version(cache_dir: &Path, id: ServiceId) -> Option<u8> {
        let path = cache_dir.join("epg.sqlite3");
        let store = Store::open(&path, &Config::default().epg.sqlite).unwrap();
        let schedule = store.load(id).await.unwrap();
        schedule.units[0].segments[0].basic_sections[0]
            .as_ref()
            .map(|section| section.version)
    }

    fn memory_version(epg: &Epg<TunerManagerStub>, id: ServiceId) -> u8 {
        epg.schedules[&id].units[0].segments[0].basic_sections[0]
            .as_ref()
            .unwrap()
            .version
    }

    #[derive(Clone)]
    struct TunerManagerStub;
}
