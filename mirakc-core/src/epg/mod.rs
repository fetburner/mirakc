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
use chrono::Days;
use chrono::Duration;
use chrono::NaiveDate;
use chrono::Timelike;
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
use crate::file_util;
use crate::models::*;
use crate::tuner::*;

use eit_feeder::EitFeeder;
use job::JobManager;
use store::SegmentKey;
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
    // This holds only the services which are being collected.
    schedules: HashMap<ServiceId, Arc<EpgSchedule>>,
    // Holds the sections and the programs.  In memory if `cache_dir` cannot be used.
    store: Store,
    // The segments of `schedules` which differ from the saved ones.
    changed: HashSet<SegmentKey>,
    // What the collections of `schedules` have received.
    observations: HashMap<ServiceId, Observation>,
    // The day when the programs of a service have last been compared with the database and
    // written.  Unless a section is changed or the day changes, they are the same.
    programs_written: HashMap<ServiceId, NaiveDate>,

    service_updated: EmitterRegistry<ServicesUpdated>,
    clocks_updated: EmitterRegistry<ClocksUpdated>,
    programs_updated: EmitterRegistry<ProgramsUpdated>,
}

impl<T> Epg<T> {
    pub fn new(config: Arc<Config>, tuner_manager: T) -> Self {
        let store = Store::open_in_memory(&config.epg.sqlite).expect("SQLite must be usable");
        Epg {
            config,
            tuner_manager,
            services: Default::default(),
            clocks: Default::default(),
            schedules: Default::default(),
            store,
            changed: Default::default(),
            observations: Default::default(),
            programs_written: Default::default(),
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

        self.save_services();

        // Remove garbage.
        // clocks will be updated in update_clocks().
        self.schedules
            .retain(|service_id, _| self.services.contains_key(service_id));
        self.changed
            .retain(|key| self.services.contains_key(&key.service_id));
        self.programs_written
            .retain(|service_id, _| self.services.contains_key(service_id));
        self.retain_stored_services().await;
    }

    // Retried at the next update of the services if it fails.
    async fn retain_stored_services(&self) {
        let service_ids = self.services.keys().copied().collect_vec();
        if let Err(err) = self.store.retain_services(service_ids).await {
            tracing::error!(%err, "Failed to remove services");
        }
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

        self.save_clocks();
    }

    async fn prepare_schedule(&mut self, service_id: ServiceId, today: NaiveDate) {
        if !self.schedules.contains_key(&service_id) {
            // An empty schedule in place of one which cannot be read would remove programs, so
            // this collection is discarded.
            match self.store.load(service_id).await {
                Ok(schedule) => {
                    self.schedules.insert(service_id, Arc::new(schedule));
                }
                Err(err) => tracing::error!(%err, %service_id, "Failed to load the schedule"),
            }
        }
        if let Some(sched) = self.schedules.get_mut(&service_id) {
            Arc::make_mut(sched).update_start_index(today);
            self.observations
                .insert(service_id, Observation::new(Jst::now()));
        }
    }

    fn update_schedule(&mut self, section: EitSection) {
        let service_id = section.service_id();
        let Some(sched) = self.schedules.get_mut(&service_id) else {
            return;
        };
        if let Some(observation) = self.observations.get_mut(&service_id) {
            observation.observe(&section);
        }
        // Most of the sections are the same as those of the previous collection.
        if !sched.is_changed_by(&section) {
            return;
        }
        let (unit, segment) = Arc::make_mut(sched).update(section);
        self.changed.insert(SegmentKey {
            service_id,
            unit,
            segment,
        });
    }

    // Writes what has been collected, and releases it whether it has been written or not.  The
    // next collection starts from what is in the database.
    async fn flush_schedule(&mut self, service_id: ServiceId) {
        let Some(mut schedule) = self.schedules.remove(&service_id) else {
            return;
        };
        Arc::make_mut(&mut schedule).collect_programs();
        let num_programs = schedule.programs.len();
        let segments = self
            .changed
            .iter()
            .filter(|key| key.service_id == service_id)
            .copied()
            .collect_vec();
        self.changed.retain(|key| key.service_id != service_id);
        let today = Jst::today();
        // The units dropped as old ones have to be removed from the database too.
        let write_programs = self.programs_written.get(&service_id) != Some(&today)
            || !segments.is_empty()
            || !schedule.dropped_units.is_empty();
        let complete_from = self
            .observations
            .remove(&service_id)
            .and_then(|observation| observation.complete_from(Jst::now()));
        match self
            .store
            .save(schedule, segments, write_programs, complete_from)
            .await
        {
            Ok(()) => {
                self.programs_written.insert(service_id, today);
            }
            // Not notified, so that nobody takes what is in the database for the new programs.
            Err(err) => {
                tracing::error!(%err, %service_id, "Failed to save the schedule");
                self.programs_written.remove(&service_id);
                return;
            }
        }

        let service = self.services.get(&service_id).expect("Service must exist");

        if num_programs > 0 {
            tracing::info!(%service.id, programs.len = num_programs, "Collected programs");
        }

        let msg = ProgramsUpdated { service_id };
        self.programs_updated.emit(msg).await;
    }

    // An error must not be treated as no programs, which would remove the recording schedules.
    async fn programs_of(
        &self,
        service_id: ServiceId,
    ) -> Result<Arc<IndexMap<Eid, EpgProgram>>, Error> {
        let programs = self
            .store
            .programs(service_id)
            .await
            .map_err(anyhow::Error::from)?;
        Ok(Arc::new(programs))
    }

    async fn find_program(&self, program_id: ProgramId) -> Result<EpgProgram, Error> {
        let program = self
            .store
            .program(program_id)
            .await
            .map_err(anyhow::Error::from)?;
        program.ok_or(Error::ProgramNotFound)
    }

    // A program which is not in the database has been removed only if the last collection has
    // received every section which could hold it.  Otherwise, e.g. just after the database was
    // rebuilt or when the collection was stopped halfway, nothing is known about it.
    async fn programs_by_ids(
        &self,
        programs: Vec<(ProgramId, Option<DateTime<Jst>>)>,
    ) -> Result<ProgramsByIds, Error> {
        let found = self
            .store
            .programs_by_ids(programs.iter().map(|&(id, _)| id).collect())
            .await
            .map_err(anyhow::Error::from)?;
        let mut unknown = HashSet::new();
        let mut complete_from: HashMap<ServiceId, Option<DateTime<Jst>>> = HashMap::new();
        for (program_id, start_at) in programs {
            if found.contains_key(&program_id) {
                continue;
            }
            let service_id = ServiceId::from(program_id);
            if let std::collections::hash_map::Entry::Vacant(entry) =
                complete_from.entry(service_id)
            {
                let from = self
                    .store
                    .complete_from(service_id)
                    .await
                    .map_err(anyhow::Error::from)?;
                entry.insert(from);
            }
            let removed = matches!((complete_from[&service_id], start_at), (Some(from), Some(at)) if at >= from);
            if !removed {
                unknown.insert(program_id);
            }
        }
        Ok(ProgramsByIds { found, unknown })
    }

    // Must be called before other load functions.
    fn load_services(&mut self) -> Result<(), Error> {
        let channels: Vec<EpgChannel> = self
            .config
            .channels
            .iter()
            .cloned()
            .map(EpgChannel::from)
            .collect();

        if let Some(ref cache_dir) = self.config.epg.cache_dir {
            let json_path = cache_dir.join("services.json");
            tracing::debug!(path = %json_path.display(), "Loading schedules...");
            let reader = BufReader::new(File::open(&json_path)?);
            let services: Vec<(ServiceId, EpgService)> = serde_json::from_reader(reader)?;
            // Drop a service if the channel of the service has been changed.
            let iter = services.into_iter().filter(|(_, service)| {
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
            self.services = Arc::new(IndexMap::from_iter(iter));
            tracing::info!(services.len = self.services.len(), "Loaded services");
        }
        Ok(())
    }

    fn load_clocks(&mut self) -> Result<(), Error> {
        if let Some(ref cache_dir) = self.config.epg.cache_dir {
            let json_path = cache_dir.join("clocks.json");
            tracing::debug!(path = %json_path.display(), "Loading clocks...");
            let reader = BufReader::new(File::open(&json_path)?);
            let clocks: Vec<(ServiceId, Clock)> = serde_json::from_reader(reader)?;
            // Drop a clock if the service ID of the clock is not contained in `self::services`.
            let iter = clocks.into_iter().filter(|(service_id, _)| {
                let contained = self.services.contains_key(service_id);
                if !contained {
                    tracing::debug!(
                        service.id = %service_id,
                        "Drop clock for missing service"
                    );
                }
                contained
            });
            self.clocks = Arc::new(HashMap::from_iter(iter));
            tracing::info!(clocks.len = self.clocks.len(), "Loaded clocks");
        }
        Ok(())
    }

    async fn load_schedules(&mut self) -> Result<(), Error> {
        let Some(cache_dir) = self.config.epg.cache_dir.clone() else {
            return Ok(());
        };
        let path = cache_dir.join("epg.sqlite3");
        let opened = match Store::open(&path, &self.config.epg.sqlite) {
            Err(err) if is_disposable(&err) => {
                tracing::warn!(%err, ?path, "Remove the database, which cannot be read");
                remove_database(&path);
                Store::open(&path, &self.config.epg.sqlite)
            }
            opened => opened,
        };
        match opened {
            Ok(store) => self.store = store,
            // The file is kept, because the error may be temporary.
            Err(err) => tracing::error!(%err, ?path, "Keep the schedules in memory"),
        }
        self.retain_stored_services().await;
        tracing::info!("Loaded schedules");
        Ok(())
    }

    fn save_services(&self) {
        if let Some(ref cache_dir) = self.config.epg.cache_dir {
            // Serialize as a list of tuples in order to avoid failures in serialization to JSON.
            //
            // We can implement `Serialize` for `Wrapper(Iterator<Item = (&K, &V)>)`,
            // but we simply create `Vec<(&K, &V)>` in order to reduce maintenance cost.
            let services = self.services.iter().collect_vec();
            if file_util::save_json(services, cache_dir.join("services.json")) {
                tracing::info!(services.len = self.services.len(), "Saved services");
            } else {
                tracing::error!("Failed to save services");
            }
        }
    }

    fn save_clocks(&self) {
        if let Some(ref cache_dir) = self.config.epg.cache_dir {
            // Serialize as a list of tuples in order to avoid failures in serialization to JSON.
            //
            // We can implement `Serialize` for `Wrapper(Iterator<Item = (&K, &V)>)`,
            // but we simply create `Vec<(&K, &V)>` in order to reduce maintenance cost.
            let clocks = self.clocks.iter().collect_vec();
            if file_util::save_json(clocks, cache_dir.join("clocks.json")) {
                tracing::info!(clocks.len = self.clocks.len(), "Saved clocks");
            } else {
                tracing::error!("Failed to save clocks");
            }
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
        if let Err(err) = self.load_services() {
            tracing::warn!(%err, "Failed to load services");
        }
        if let Err(err) = self.load_clocks() {
            tracing::warn!(%err, "Failed to load clocks");
        }
        if let Err(err) = self.load_schedules().await {
            tracing::warn!(%err, "Failed to load schedules");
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
            store: self.store.clone(),
        }
    }
}

/// Reads programs outside the actor, which doesn't have to wait for the database.
pub struct ProgramsReader {
    store: Store,
}

impl ProgramsReader {
    #[cfg(test)]
    pub(crate) async fn with_programs(programs: Vec<IndexMap<Eid, EpgProgram>>) -> Self {
        let store = Store::open_in_memory(&Default::default()).unwrap();
        for programs in programs.into_iter() {
            store.insert_programs(programs).await.unwrap();
        }
        ProgramsReader { store }
    }

    /// Returns the JSON array of the programs of the services in the order of `service_ids`.
    pub async fn read_json(self, service_ids: Vec<ServiceId>) -> Result<Vec<u8>, Error> {
        Ok(self
            .store
            .programs_json(service_ids)
            .await
            .map_err(anyhow::Error::from)?)
    }

    /// Returns the JSON of the program.
    pub async fn read_program_json(self, program_id: ProgramId) -> Result<Vec<u8>, Error> {
        let json = self
            .store
            .program_json(program_id)
            .await
            .map_err(anyhow::Error::from)?;
        json.ok_or(Error::ProgramNotFound)
    }

    /// Returns the programs of each service in the order of `service_ids`.
    pub async fn read(
        self,
        service_ids: Vec<ServiceId>,
    ) -> Result<Vec<Arc<IndexMap<Eid, EpgProgram>>>, Error> {
        Ok(self
            .store
            .programs_of_services(service_ids)
            .await
            .map_err(anyhow::Error::from)?)
    }
}

// query programs by IDs

#[derive(Message)]
#[reply(Result<ProgramsByIds, Error>)]
pub struct QueryProgramsByIds {
    /// Program IDs and their start times which the caller knows.
    pub programs: Vec<(ProgramId, Option<DateTime<Jst>>)>,
}

pub struct ProgramsByIds {
    pub found: HashMap<ProgramId, EpgProgram>,
    /// Programs which are not found but may still exist.
    pub unknown: HashSet<ProgramId>,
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
        tracing::debug!(msg.name = "QueryProgramsByIds", len = msg.programs.len());
        self.programs_by_ids(msg.programs).await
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
                    let service_ids =
                        self.store
                            .program_service_ids()
                            .await
                            .unwrap_or_else(|err| {
                                tracing::error!(%err, "Failed to read programs");
                                Vec::new()
                            });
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

// Whether the database can be thrown away.  Errors such as I/O errors may be temporary.
fn is_disposable(err: &crate::sqlite::Error) -> bool {
    use rusqlite::ErrorCode;
    match err {
        crate::sqlite::Error::UnsupportedSchema(_) => true,
        crate::sqlite::Error::Sqlite(err) => matches!(
            err.sqlite_error_code(),
            Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase)
        ),
        _ => false,
    }
}

// Removes an SQLite database together with its journals.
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

// What one collection has received of H-EIT[schedule basic] of a service.  Only this tells that a
// program does not exist any longer: a program which has moved is found in its new place only if
// every segment which can hold it has been received.
struct Observation {
    started_at: DateTime<Jst>,
    // table_id 0x50 and 0x51, which hold 4 days each.
    tables: [TableObservation; 2],
}

#[derive(Default)]
struct TableObservation {
    last_segment: Option<usize>,
    segments: [Option<SegmentObservation>; 32],
}

#[derive(Clone, Copy)]
struct SegmentObservation {
    version: u8,
    num_sections: u8,
    // The sections which have been received, one bit for each.
    received: u8,
}

impl Observation {
    fn new(started_at: DateTime<Jst>) -> Self {
        Observation {
            started_at,
            tables: Default::default(),
        }
    }

    fn observe(&mut self, section: &EitSection) {
        if !section.is_basic() {
            return;
        }
        let Some(table) = self.tables.get_mut(section.table_id as usize - 0x50) else {
            return;
        };
        let last_segment = section.last_section_number as usize / 8;
        table.last_segment = table.last_segment.max(Some(last_segment));
        let slot = &mut table.segments[section.section_number as usize / 8];
        let num_sections = section.segment_last_section_number % 8 + 1;
        // Sections of another version don't tell about the same segment.
        let received = match slot {
            Some(segment)
                if segment.version == section.version_number
                    && segment.num_sections == num_sections =>
            {
                segment.received
            }
            _ => 0,
        };
        *slot = Some(SegmentObservation {
            version: section.version_number,
            num_sections,
            received: received | (1 << (section.section_number % 8)),
        });
    }

    /// Returns the time after which every program is known, if every segment from the one in
    /// which the collection started to the last one has been received.
    fn complete_from(&self, now: DateTime<Jst>) -> Option<DateTime<Jst>> {
        // The tables are relative to the day.
        if now.date_naive() != self.started_at.date_naive() {
            return None;
        }
        // Sections of the past may not be sent.
        let first_segment = self.started_at.hour() as usize / 3;
        for (i, table) in self.tables.iter().enumerate() {
            let first = if i == 0 { first_segment } else { 0 };
            let complete = (first..=table.last_segment?).all(|n| {
                table.segments[n].is_some_and(|segment| {
                    segment.received == u8::MAX >> (8 - segment.num_sections)
                })
            });
            if !complete {
                return None;
            }
        }
        self.started_at
            .date_naive()
            .and_hms_opt(first_segment as u32 * 3, 0, 0)?
            .and_local_timezone(Jst)
            .single()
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
    // The indexes of the units which have been dropped since it was loaded.
    #[serde(skip)]
    dropped_units: Vec<usize>,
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
            dropped_units: Default::default(),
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

        // Units which have not been collected for a long time come back as the ring buffer
        // rotates.  Drop the ones older than yesterday (#135).
        for (index, unit) in self.units.iter_mut().enumerate() {
            if unit.date().is_some_and(|date| date + Days::new(1) < today) {
                *unit = Default::default();
                self.dropped_units.push(index);
            }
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
    async fn test_what_is_not_saved_is_collected_again() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        let program_id = ProgramId::from((id, Eid::from(1)));
        collect(&mut epg, id, &[(1, 30)]).await;

        let conn = rusqlite::Connection::open(temp_dir.path().join("epg.sqlite3")).unwrap();
        conn.execute_batch(
            "CREATE TRIGGER fail BEFORE UPDATE ON segments \
             BEGIN SELECT RAISE(ABORT, 'injected'); END",
        )
        .unwrap();
        collect(&mut epg, id, &[(1, 45)]).await;
        // What was collected is discarded, and the saved program is returned.
        assert!(epg.schedules.is_empty());
        assert!(epg.changed.is_empty());
        assert_matches!(epg.find_program(program_id).await, Ok(program) => {
            assert_eq!(program.duration, Some(Duration::minutes(30)));
        });

        conn.execute_batch("DROP TRIGGER fail").unwrap();
        collect(&mut epg, id, &[(1, 45)]).await;
        assert_matches!(epg.find_program(program_id).await, Ok(program) => {
            assert_eq!(program.duration, Some(Duration::minutes(45)));
        });

        // An error is not treated as no programs.
        conn.execute_batch("ALTER TABLE programs RENAME TO renamed")
            .unwrap();
        assert!(epg.programs_of(id).await.is_err());
    }

    // An empty schedule in place of it would remove the programs.
    #[test(tokio::test)]
    async fn test_schedule_which_cannot_be_read_is_not_written() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        collect(&mut epg, id, &[(1, 30), (2, 30)]).await;

        let conn = rusqlite::Connection::open(temp_dir.path().join("epg.sqlite3")).unwrap();
        conn.execute_batch("ALTER TABLE segments RENAME TO renamed")
            .unwrap();
        epg.prepare_schedule(id, Jst::today()).await;
        assert!(epg.schedules.is_empty());
        conn.execute_batch("ALTER TABLE renamed RENAME TO segments")
            .unwrap();
        epg.update_schedule(create_eit_section(id, 2));
        epg.flush_schedule(id).await;
        assert_eq!(epg.programs_of(id).await.unwrap().len(), 2);
    }

    #[test(tokio::test)]
    async fn test_programs_without_cache_dir() {
        let id = ServiceId::from((1, 2));
        let mut epg = Epg::new(Arc::new(Default::default()), TunerManagerStub);
        epg.services = Arc::new(indexmap::indexmap! {
            id => create_epg_service(id, ChannelType::GR),
        });
        epg.load_schedules().await.unwrap();
        collect(&mut epg, id, &[(1, 30), (2, 30)]).await;
        assert!(epg.schedules.is_empty());
        assert_eq!(epg.programs_of(id).await.unwrap().len(), 2);
        collect(&mut epg, id, &[(2, 30)]).await;
        assert_eq!(epg.programs_of(id).await.unwrap().len(), 1);
    }

    #[test(tokio::test)]
    async fn test_save_only_changed_segments() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        epg.prepare_schedule(id, Jst::today()).await;
        epg.update_schedule(create_eit_section(id, 1));
        assert_eq!(epg.changed.len(), 1);
        epg.flush_schedule(id).await;
        assert!(epg.changed.is_empty());
        epg.prepare_schedule(id, Jst::today()).await;

        // The same section as the saved one.
        epg.update_schedule(create_eit_section(id, 1));
        assert!(epg.changed.is_empty());

        // Another section in the same segment.
        let mut section = create_eit_section(id, 1);
        section.section_number = 1;
        section.segment_last_section_number = 1;
        epg.update_schedule(section);
        assert_eq!(epg.changed.len(), 1);
        epg.changed.clear();

        // It's removed by a section which says that the segment has only one section.
        epg.update_schedule(create_eit_section(id, 1));
        assert_eq!(epg.changed.len(), 1);
    }

    #[test(tokio::test)]
    async fn test_remove_schedules_of_removed_service() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        collect(&mut epg, id, &[(1, 30)]).await;

        epg.update_services(Vec::new()).await;
        assert_eq!(saved_version(temp_dir.path(), id).await, None);
        assert!(epg.programs_of(id).await.unwrap().is_empty());
    }

    #[test(tokio::test)]
    async fn test_broken_database_is_removed() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        std::fs::write(temp_dir.path().join("epg.sqlite3"), [0xFF; 4096]).unwrap();

        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        epg.prepare_schedule(id, Jst::today()).await;
        epg.update_schedule(create_eit_section(id, 1));
        epg.flush_schedule(id).await;
        assert_eq!(saved_version(temp_dir.path(), id).await, Some(1));
    }

    #[test(tokio::test)]
    async fn test_database_of_another_version_is_removed() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let path = temp_dir.path().join("epg.sqlite3");
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute_batch("PRAGMA user_version = 2")
            .unwrap();

        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        collect(&mut epg, id, &[(1, 30)]).await;
        assert_eq!(epg.programs_of(id).await.unwrap().len(), 1);
    }

    // It may be opened again after a restart.
    #[test(tokio::test)]
    async fn test_database_which_cannot_be_opened_is_kept() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let path = temp_dir.path().join("epg.sqlite3");
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("kept"), "").unwrap();

        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        collect(&mut epg, id, &[(1, 30)]).await;
        assert_eq!(epg.programs_of(id).await.unwrap().len(), 1);
        assert!(path.join("kept").exists());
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

    fn jst(date: NaiveDate, hour: u32) -> DateTime<Jst> {
        date.and_hms_opt(hour, 0, 0)
            .unwrap()
            .and_local_timezone(Jst)
            .unwrap()
    }

    // The section of the segment of the table, which has `num_sections` sections.
    fn basic_section(
        table_id: u16,
        segment: u8,
        section: u8,
        num_sections: u8,
        version_number: u8,
    ) -> EitSection {
        EitSection {
            original_network_id: 1.into(),
            transport_stream_id: 0.into(),
            service_id: 2.into(),
            table_id,
            section_number: segment * 8 + section,
            last_section_number: 0xF8,
            segment_last_section_number: segment * 8 + num_sections - 1,
            version_number,
            events: Vec::new(),
        }
    }

    // Every segment from the one which starts at 6:00 on the first day.
    fn whole_sections() -> Vec<EitSection> {
        let first = (0x50, 2..32);
        let second = (0x51, 0..32);
        [first, second]
            .into_iter()
            .flat_map(|(table_id, segments)| {
                segments.map(move |n| basic_section(table_id, n, 0, 1, 1))
            })
            .collect()
    }

    fn complete_from(sections: &[EitSection]) -> Option<DateTime<Jst>> {
        let today = Jst::today();
        let mut observation = Observation::new(jst(today, 7));
        for section in sections {
            observation.observe(section);
        }
        observation.complete_from(jst(today, 8))
    }

    #[test]
    fn test_observation() {
        let today = Jst::today();
        let sections = whole_sections();
        // The past segments of the day need not be received.
        assert_eq!(complete_from(&sections), Some(jst(today, 6)));

        // A missing segment, e.g. the one to which a program has moved.
        for missing in [0, 10, sections.len() - 1] {
            let mut sections = sections.clone();
            sections.remove(missing);
            assert_eq!(complete_from(&sections), None);
        }
        // Only one of the two tables.
        assert_eq!(complete_from(&sections[..30]), None);
        assert_eq!(complete_from(&sections[30..]), None);

        // A segment which has two sections.
        let mut two = sections.clone();
        two[5] = basic_section(0x50, 7, 0, 2, 1);
        assert_eq!(complete_from(&two), None);
        two.push(basic_section(0x50, 7, 1, 2, 1));
        assert_eq!(complete_from(&two), Some(jst(today, 6)));

        // Sections of different versions don't make a segment, in either order.
        for (first, second) in [(1, 2), (2, 1)] {
            let mut mixed = sections.clone();
            mixed[5] = basic_section(0x50, 7, 0, 2, first);
            mixed.push(basic_section(0x50, 7, 1, 2, second));
            assert_eq!(complete_from(&mixed), None);
        }
        // Until the whole of the new version is received.
        let mut renewed = two.clone();
        renewed.push(basic_section(0x50, 7, 1, 2, 2));
        assert_eq!(complete_from(&renewed), None);
        renewed.push(basic_section(0x50, 7, 0, 2, 2));
        assert_eq!(complete_from(&renewed), Some(jst(today, 6)));

        // The collection which went over midnight.
        let mut observation = Observation::new(jst(today, 23));
        for section in sections.iter() {
            observation.observe(section);
        }
        assert_eq!(
            observation.complete_from(jst(today.succ_opt().unwrap(), 0)),
            None
        );
    }

    #[test(tokio::test)]
    async fn test_dropped_units_are_removed_from_the_database() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let id = ServiceId::from((1, 2));
        let mut epg = create_epg_with_store(temp_dir.path(), id).await;
        collect(&mut epg, id, &[(1, 30)]).await;
        assert_eq!(epg.programs_of(id).await.unwrap().len(), 1);

        // Collected again long after, with nothing about today.
        let later = Jst::today() + Days::new(30);
        epg.prepare_schedule(id, later).await;
        epg.flush_schedule(id).await;
        assert!(epg.programs_of(id).await.unwrap().is_empty());

        // The old sections don't come back.
        let restarted = create_epg_with_store(temp_dir.path(), id).await;
        let schedule = restarted.store.load(id).await.unwrap();
        assert!(schedule.units.iter().all(|unit| unit.date().is_none()));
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
    // Collects programs, which are pairs of an event ID and a duration in minutes.
    async fn collect(epg: &mut Epg<TunerManagerStub>, id: ServiceId, events: &[(u16, i64)]) {
        let mut section = create_eit_section(id, 1);
        section.version_number = events.iter().map(|&(_, minutes)| minutes as u8).sum();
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
        epg.prepare_schedule(id, Jst::today()).await;
        epg.update_schedule(section);
        epg.flush_schedule(id).await;
    }

    async fn create_epg_with_store(cache_dir: &Path, id: ServiceId) -> Epg<TunerManagerStub> {
        let mut epg = create_epg_with_cache_dir(cache_dir);
        epg.services = Arc::new(indexmap::indexmap! {
            id => create_epg_service(id, ChannelType::GR),
        });
        epg.load_schedules().await.unwrap();
        epg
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
