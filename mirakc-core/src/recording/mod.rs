mod content_source;
mod sha256;

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) mod stub;

use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::hash_map::Entry;
use std::path::Path;
use std::path::PathBuf;
use std::pin::Pin;
use std::process::ExitStatus;
use std::sync::Arc;

use actlet::prelude::*;
use bytes::Bytes;
use chrono::DateTime;
use chrono::Duration;
use chrono_jst::Jst;
use chrono_jst::serde::duration_milliseconds_option;
use chrono_jst::serde::ts_milliseconds;
use chrono_jst::serde::ts_milliseconds_option;
use indexmap::IndexMap;
use itertools::Itertools;
use path_dedot::ParseDot;
use serde::Deserialize;
use serde::Serialize;
use tokio::io::BufWriter;
use tokio::sync::watch;
use tokio_stream::Stream;
use tokio_util::sync::CancellationToken;
use utoipa::ToSchema;

use crate::command_util::CommandPipeline;
use crate::command_util::CommandPipelineBuilder;
use crate::command_util::CommandPipelineProcessModel;
use crate::config::Config;
use crate::epg;
use crate::epg::EpgProgram;
use crate::epg::EpgService;
use crate::epg::QueryClock;
use crate::epg::QueryPrograms;
use crate::epg::QueryService;
use crate::error::Error;
use crate::file_util;
use crate::filter::FilterPipelineBuilder;
use crate::models::ChannelType;
use crate::models::ContentRange;
use crate::models::ProgramId;
use crate::models::ServiceId;
use crate::models::TunerUser;
use crate::models::TunerUserInfo;
use crate::mpeg_ts_stream::MpegTsStream;
use crate::onair;
use crate::tuner;
use crate::tuner::StartStreaming;
use crate::tuner::StopStreaming;
use crate::tuner::TunerAvailable;
use crate::tuner::TunerSubscriptionId;

use content_source::open_content_stream;
use content_source::write_content;
use sha256::BackfillSha256;
use sha256::CalculateSha256;
use sha256::Sha256Calculator;

const EXIT_RETRY: i32 = 222;

// chrono::Duration has no const function which can be used for defining
// compile-time constants.
const PREP_SECS: i64 = 15;
const MAX_DELAY_HOURS: i64 = 15;
const MAX_HISTORY_RETAIN_HOURS: i64 = 72;
const SAVE_RETRY_SECS: u64 = 10;

pub struct RecordingManager<T, E, O> {
    config: Arc<Config>,
    tuner_manager: T,
    epg: E,
    onair_program_tracker: O,

    sha256_calculator: Option<Address<Sha256Calculator>>,

    // We use two types for managing recording schedules.  `std` provides
    // `BTreeMap` for representing an ordered map, but it cannot provides the
    // following two functionalities:
    //
    // * A priority queue sorted by the start time of each recording schedule
    // * A hash map for a quick access to each recording schedule by a program
    //   ID
    queue: BinaryHeap<QueueItem>,
    schedules: HashMap<ProgramId, RecordingSchedule>,
    history: Vec<RecordingSchedule>,
    recorders: HashMap<ProgramId, Recorder>,
    timer_token: Option<CancellationToken>,
    // Set while the schedules or records in memory have not been saved and a retry is waiting.
    save_retry_token: Option<CancellationToken>,
    // Set if the schedules file exists but cannot be loaded.  It's renamed before saving.
    unreadable_schedules: bool,
    // Records which have not been saved.
    unsaved_records: IndexMap<RecordId, UnsavedRecord>,
    // Events about changes which may not have been saved.  They are sent after everything is saved,
    // so that clients never see what a restart would lose.  See `commit()`.
    pending_events: Vec<PendingEvent>,

    // Services which the EPG has listed since startup.  Only these can be removed from the EPG.
    // The EPG may not have a service yet, e.g. when it starts without its cache.
    listed_services: HashSet<ServiceId>,

    recording_started: EmitterRegistry<RecordingStarted>,
    recording_stopped: EmitterRegistry<RecordingStopped>,
    recording_failed: EmitterRegistry<RecordingFailed>,
    recording_rescheduled: EmitterRegistry<RecordingRescheduled>,
    record_saved: EmitterRegistry<RecordSaved>,
    record_removed: EmitterRegistry<RecordRemoved>,
    content_removed: EmitterRegistry<ContentRemoved>,
    record_broken: EmitterRegistry<RecordBroken>,
    content_sha256_calculated: EmitterRegistry<ContentSha256Calculated>,
}

impl<T, E, O> RecordingManager<T, E, O> {
    pub fn new(config: Arc<Config>, tuner_manager: T, epg: E, onair_program_tracker: O) -> Self {
        RecordingManager {
            config,
            tuner_manager,
            epg,
            onair_program_tracker,
            sha256_calculator: None,
            queue: Default::default(),
            schedules: Default::default(),
            history: Default::default(),
            recorders: Default::default(),
            timer_token: None,
            save_retry_token: None,
            unreadable_schedules: false,
            unsaved_records: Default::default(),
            pending_events: Default::default(),
            listed_services: Default::default(),
            recording_started: Default::default(),
            recording_stopped: Default::default(),
            recording_failed: Default::default(),
            recording_rescheduled: Default::default(),
            record_saved: Default::default(),
            record_broken: Default::default(),
            record_removed: Default::default(),
            content_removed: Default::default(),
            content_sha256_calculated: Default::default(),
        }
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    fn load_schedules(&mut self) {
        fn do_load(path: &Path) -> Result<Vec<RecordingSchedule>, Error> {
            let file = std::fs::File::open(path)?;
            Ok(serde_json::from_reader(file)?)
        }

        let path = match make_schedules_path(&self.config) {
            Some(path) if path.exists() => path,
            _ => return,
        };

        match do_load(&path) {
            Ok(schedules) => {
                tracing::info!(?path, "Loaded");
                for schedule in schedules.into_iter() {
                    if schedule.is_done() {
                        self.history.push(schedule);
                    } else {
                        let program_id = schedule.program.id;
                        // Some of schedules may be expired, but `add_schedule()` doesn't check
                        // that.
                        match self.add_schedule(schedule) {
                            Ok(_) => (),
                            Err(err @ Error::AlreadyExists) => {
                                // This error may happen when user changes schedules.json by hand.
                                // We just output the warning message, ignore the schedule and
                                // don't emit a RecordingFailed message.
                                tracing::warn!(%err, %program_id, "Already added, ignore");
                            }
                            Err(_) => unreachable!(),
                        }
                    }
                }
            }
            Err(err) => {
                tracing::error!(%err, ?path, "Failed to load");
                self.unreadable_schedules = true;
            }
        }
    }

    // Saving schedules must not destroy the file which could not be loaded.  Someone may be able to
    // recover the schedules from it.
    fn preserve_unreadable_schedules(&mut self, path: &Path) -> Result<(), Error> {
        let extension = format!("json.unreadable-{}", Jst::now().timestamp_millis());
        let preserved = path.with_extension(extension);
        match std::fs::rename(path, &preserved) {
            Ok(_) => tracing::warn!(
                ?path,
                ?preserved,
                "Preserved the file which cannot be loaded"
            ),
            // Someone has removed it.
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => (),
            Err(err) => {
                tracing::error!(%err, ?path, "Failed to preserve the file which cannot be loaded");
                return Err(Error::SaveFailed("schedules"));
            }
        }
        self.unreadable_schedules = false;
        Ok(())
    }

    fn save_schedules(&mut self) -> Result<(), Error> {
        let path = match make_schedules_path(&self.config) {
            Some(path) => path,
            None => return Ok(()),
        };

        if self.unreadable_schedules {
            self.preserve_unreadable_schedules(&path)?;
        }

        let schedules = self
            .schedules
            .values()
            .chain(self.history.iter())
            .collect_vec();
        if !file_util::save_json(&schedules, &path) {
            tracing::error!("Failed to save schedules");
            return Err(Error::SaveFailed("schedules"));
        }
        tracing::info!(schedules.len = schedules.len(), "Saved schedules");
        Ok(())
    }

    // Saves the records and the schedules, and then sends the pending events.
    //
    // Records are saved first.  A schedule stays in the `recording` state until the final state of
    // its record is saved, so `recover_interrupted_recordings()` can make them agree with each other
    // after the process dies at any point.
    async fn commit(&mut self) -> Result<(), Error> {
        let records_saved = self.save_unsaved_records();
        self.save_schedules()?;
        if !records_saved {
            return Err(Error::SaveFailed("records"));
        }

        if let Some(token) = self.save_retry_token.take() {
            token.cancel();
        }
        self.emit_pending_events().await;
        Ok(())
    }

    // Returns `true` if all of them have been saved.
    fn save_unsaved_records(&mut self) -> bool {
        let record_ids = self.unsaved_records.keys().cloned().collect_vec();
        for record_id in record_ids {
            let record_path = make_record_path(&self.config, &record_id).unwrap();
            if file_util::save_json(&self.unsaved_records[&record_id].record, &record_path) {
                tracing::info!(?record_path, "Saved successfully");
                let unsaved = self.unsaved_records.shift_remove(&record_id).unwrap();
                self.finalize_schedule(unsaved);
            } else {
                tracing::error!(?record_path, "Failed to save");
            }
        }
        self.unsaved_records.is_empty()
    }

    fn finalize_schedule(&mut self, unsaved: UnsavedRecord) {
        let (state, failure_reason) = match unsaved.final_state {
            Some(final_state) => final_state,
            None => return,
        };
        let program_id = unsaved.record.program.id;
        // The schedule may have been removed.
        match self.schedules.get(&program_id) {
            Some(schedule) if schedule.is_recording() => (),
            _ => return,
        }
        let mut schedule = self.schedules.remove(&program_id).unwrap();
        schedule.state = state;
        schedule.failure_reason = failure_reason;
        self.history.push(schedule);
    }

    fn has_unsaved_changes(&self) -> bool {
        self.save_retry_token.is_some() || !self.unsaved_records.is_empty()
    }

    async fn emit_pending_events(&mut self) {
        for event in std::mem::take(&mut self.pending_events) {
            match event {
                PendingEvent::Started(program_id) => {
                    let msg = RecordingStarted { program_id };
                    self.recording_started.emit(msg).await;
                }
                PendingEvent::Stopped(program_id) => {
                    let msg = RecordingStopped { program_id };
                    self.recording_stopped.emit(msg).await;
                }
                PendingEvent::Failed(program_id, reason) => {
                    self.emit_recording_failed(program_id, reason).await;
                }
                PendingEvent::Rescheduled(program_id) => {
                    self.emit_recording_rescheduled(program_id).await;
                }
                PendingEvent::RecordSaved(record_id, recording_status) => {
                    self.emit_record_saved(record_id, recording_status).await;
                }
                PendingEvent::CalculateSha256(request) => {
                    if let Some(ref addr) = self.sha256_calculator {
                        addr.emit(request).await;
                    }
                }
            }
        }
    }

    // Used for changes which mirakc makes by itself.  They cannot be rejected, so the saving is
    // retried until it succeeds.  Requests from clients are rejected instead.
    //
    // Also used after rejecting a request, because the file may have been replaced with the
    // rejected change before the saving failed.  See `file_util::save_data()`.
    async fn commit_or_retry<C>(&mut self, ctx: &C)
    where
        C: Spawn + EmitterFactory<SaveSchedules>,
    {
        if self.commit().await.is_ok() || self.save_retry_token.is_some() {
            return;
        }
        let emitter = ctx.emitter();
        let (_, token) = ctx.spawn_task(async move {
            tokio::time::sleep(std::time::Duration::from_secs(SAVE_RETRY_SECS)).await;
            emitter.emit(SaveSchedules).await;
        });
        self.save_retry_token = Some(token);
    }

    // There is no recorder right after startup.  Records and schedules in the `recording` state
    // are of recordings which were interrupted by the death of the previous process.  They are
    // not resumed, because that could overwrite what has been recorded.
    async fn recover_interrupted_recordings<C>(&mut self, ctx: &C)
    where
        C: Spawn + EmitterFactory<SaveSchedules>,
    {
        let statuses = self.recover_interrupted_records().await;

        let program_ids = self
            .schedules
            .values()
            .filter(|schedule| schedule.is_recording())
            .map(|schedule| schedule.program.id)
            .collect_vec();
        if program_ids.is_empty() {
            return;
        }

        for program_id in program_ids {
            let mut schedule = self.schedules.remove(&program_id).unwrap();
            let (state, reason) = match statuses.get(&program_id) {
                // The recording stopped and its record was saved, but the schedule was not.
                Some((_, RecordingStatus::Finished)) => (RecordingScheduleState::Finished, None),
                Some((_, RecordingStatus::Failed { reason })) => match reason {
                    RecordingFailureReason::NeedRescheduling => {
                        (RecordingScheduleState::Rescheduling, Some(reason.clone()))
                    }
                    _ => (RecordingScheduleState::Failed, Some(reason.clone())),
                },
                _ => (
                    RecordingScheduleState::Failed,
                    Some(RecordingFailureReason::Interrupted),
                ),
            };
            tracing::warn!(
                schedule.program.id = %program_id,
                ?state,
                "No recorder for the recording schedule",
            );
            schedule.state = state;
            schedule.failure_reason = reason;
            if schedule.is_done() {
                self.history.push(schedule);
            } else {
                self.schedules.insert(program_id, schedule);
            }
        }
        self.commit_or_retry(ctx).await;
    }

    // Returns the status of the latest record of each program.
    async fn recover_interrupted_records(
        &self,
    ) -> HashMap<ProgramId, (DateTime<Jst>, RecordingStatus)> {
        let mut statuses = HashMap::new();
        if !self.config.recording.is_records_api_enabled() {
            return statuses;
        }
        // `check_records()` reports broken records.
        let records = scan_records(&self.config, |record_path, result| {
            result
                .ok()
                .map(|(record, _)| (record_path.to_owned(), record))
        })
        .await;
        let records = match records {
            Ok(records) => records,
            Err(err) => {
                tracing::error!(?err, "Failed to load records");
                return statuses;
            }
        };

        for (record_path, mut record) in records {
            if matches!(record.recording_status, RecordingStatus::Recording) {
                tracing::warn!(?record_path, "Recording was interrupted, mark as failed");
                // The last modification of the content is the best guess of when it stopped.
                let end_time = make_content_path(&self.config, &record)
                    .and_then(|path| path.metadata().and_then(|meta| meta.modified()).ok())
                    .map(|time| DateTime::<chrono::Utc>::from(time).with_timezone(&Jst));
                record.recording_end_time = end_time;
                record.recording_duration =
                    end_time.map(|end_time| end_time - record.recording_start_time);
                record.recording_status = RecordingStatus::Failed {
                    reason: RecordingFailureReason::Interrupted,
                };
                if !file_util::save_json(&record, &record_path) {
                    tracing::error!(?record_path, "Failed to save");
                }
            }

            let status = (record.recording_start_time, record.recording_status);
            match statuses.entry(record.program.id) {
                Entry::Vacant(entry) => {
                    entry.insert(status);
                }
                Entry::Occupied(mut entry) if entry.get().0 < status.0 => {
                    entry.insert(status);
                }
                Entry::Occupied(_) => (),
            }
        }

        statuses
    }

    fn rebuild_queue(&mut self) {
        self.queue.clear();
        let schedules = self
            .schedules
            .values()
            .filter(|schedule| schedule.is_ready_for_recording());
        for schedule in schedules {
            self.queue.push(QueueItem {
                program_id: schedule.program.id,
                start_at: schedule.program.start_at.unwrap(),
                priority: schedule.options.priority,
            });
        }
    }

    fn set_timer<C>(&mut self, ctx: &C)
    where
        C: Spawn + EmitterFactory<ProcessRecording>,
    {
        if let Some(token) = self.timer_token.take() {
            token.cancel();
        }
        if let Some(schedule) = self.queue.peek() {
            let expires_at = schedule.start_at - Duration::try_seconds(PREP_SECS).unwrap();
            let duration = match (expires_at - Jst::now()).to_std() {
                Ok(duration) => {
                    tracing::debug!(%expires_at, "Set timer");
                    duration
                }
                Err(_) => {
                    tracing::warn!(
                        %expires_at,
                        "Preparation time too short, \
                         the beginning of some programs may not be recorded",
                    );
                    std::time::Duration::ZERO
                }
            };
            let emitter = ctx.emitter();
            let (_, token) = ctx.spawn_task(async move {
                tokio::time::sleep(duration).await;
                emitter.emit(ProcessRecording).await;
            });
            self.timer_token = Some(token);
        }
    }

    async fn create_record(&mut self, record_path: &Path, record: &Record) {
        tracing::info!(?record_path, "Creating record...");

        if record_path.exists() {
            tracing::warn!(?record_path, "Already exists, will be overwritten");
        }

        self.save_record(record_path, record.clone()).await;
    }

    // `recording.record-saved` is sent after the schedules are saved too.
    async fn save_record(&mut self, record_path: &Path, record: Record) {
        self.pending_events.push(PendingEvent::RecordSaved(
            record.id.clone(),
            record.recording_status.clone(),
        ));
        if file_util::save_json(&record, record_path) {
            tracing::info!(?record_path, "Saved successfully");
            self.unsaved_records.shift_remove(&record.id);
        } else {
            tracing::error!(?record_path, "Failed to save");
            self.emit_record_broken(record.id.clone(), "Failed to save record")
                .await;
            let record_id = record.id.clone();
            let final_state = None;
            self.unsaved_records.insert(
                record_id,
                UnsavedRecord {
                    record,
                    final_state,
                },
            );
        }
    }

    // Update record aggressively.
    // If the record has been broken, it will be overwritten if possible.
    async fn update_record(&mut self, program_id: ProgramId) {
        let recorder = match self.recorders.get(&program_id) {
            Some(recorder) => recorder,
            None => {
                tracing::error!(
                    schedule.program.id = %program_id,
                    "INCONSISTENT: The recorder stopped before the recording stopped",
                );
                return;
            }
        };

        let record_id = RecordId::from((recorder.started_at, program_id));
        let record_path = match make_record_path(&self.config, &record_id) {
            Some(record_path) => record_path,
            None => {
                // The records feature is disabled.
                return;
            }
        };

        tracing::info!(?record_path, "Updating record...");

        // The one which has not been saved is newer than the file.
        let loaded = match self.unsaved_records.get(&record_id) {
            Some(unsaved) => Ok(unsaved.record.clone()),
            None => load_record(&self.config, &record_path)
                .await
                .map(|(record, _)| record),
        };

        let record = match loaded {
            Ok(mut record) => {
                if !matches!(record.recording_status, RecordingStatus::Recording) {
                    tracing::warn!(
                        ?record_path,
                        "Recording status has been broken, will be overwritten"
                    );
                }
                match self.schedules.get(&program_id) {
                    Some(schedule) => {
                        if matches!(
                            schedule.state,
                            RecordingScheduleState::Scheduled
                                | RecordingScheduleState::Tracking
                                | RecordingScheduleState::Waiting
                        ) {
                            tracing::error!(?record_path, "inconsistent");
                        }
                        record.update_by_schedule(schedule).await;
                    }
                    None => {
                        // The schedule may have been removed before this method is called.
                        // For example, `clear_schedules()` clears schedules before the
                        // recordings stop.
                        tracing::warn!(?record_path, "No recording schedule, maybe canceled");
                        record.recording_status = RecordingStatus::Canceled;
                        record.recording_end_time = None;
                        record.recording_duration = None;
                    }
                }
                record
            }
            Err(err) => match self.schedules.get(&program_id) {
                Some(schedule) => {
                    tracing::error!(
                        ?err,
                        ?record_path,
                        "Broken record, will be overwritten with new record"
                    );
                    let content_path =
                        make_content_path_from_schedule(&self.config, &record_id, schedule);
                    let content_path = make_relative_content_path(&self.config, &content_path);
                    Record::new(
                        record_id,
                        recorder.started_at,
                        schedule,
                        content_path,
                        recorder.content_type.clone(),
                    )
                }
                None => {
                    tracing::error!(?err, ?record_path, "Broken record, skip updating");
                    self.emit_record_broken(record_id, "Broken record").await;
                    return;
                }
            },
        };

        let request = if record.is_done() {
            let content_path = make_content_path(&self.config, &record).unwrap();
            Some(CalculateSha256 {
                record_id: record.id.clone(),
                content_path,
            })
        } else {
            None
        };

        self.save_record(&record_path, record).await;
        // It reads the record, so it has to be saved before.
        if let Some(request) = request {
            self.pending_events
                .push(PendingEvent::CalculateSha256(request));
        }
    }

    // Returns requests for the records whose SHA-256 has not yet been calculated.
    async fn check_records(&self) -> Vec<CalculateSha256> {
        debug_assert!(self.config.recording.is_records_api_enabled());
        const MSG: &str = "Failed to load, maybe broken";

        let config = self.config.clone();
        // `Err` is the ID of a broken record.
        let results = scan_records(&self.config, move |record_path, result| match result {
            Ok((record, _)) if record.content_sha256.is_some() => {
                // The content SHA-256 has already been calculated.
                None
            }
            Ok((record, Some(_))) => {
                // The content file exists, but its SHA-256 has not yet been calculated.
                let content_path = make_content_path(&config, &record).unwrap();
                Some(Ok(CalculateSha256 {
                    record_id: record.id,
                    content_path,
                }))
            }
            Ok((_record, None)) => {
                // No content file, nothing to do.
                None
            }
            Err(err) => {
                // The record has been broken.
                tracing::error!(?record_path, ?err, MSG);
                Some(Err(RecordId::from_record_path(record_path)))
            }
        })
        .await;
        let results = match results {
            Ok(results) => results,
            Err(err) => {
                tracing::error!(?err, "Failed to check records");
                return vec![];
            }
        };

        let mut requests = vec![];
        for result in results {
            match result {
                Ok(request) => requests.push(request),
                Err(record_id) => self.emit_record_broken(record_id, MSG).await,
            }
        }

        requests
    }
}

// actor

#[async_trait]
impl<T, E, O> Actor for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn started(&mut self, ctx: &mut Context<Self>) {
        tracing::debug!("Started");

        if !self.config.recording.is_enabled() {
            tracing::info!("Recording is disabled");
            return;
        }

        if self.config.recording.is_records_api_enabled() {
            self.sha256_calculator =
                Some(ctx.spawn_actor(Sha256Calculator::new(ctx.emitter())).await);
        }

        if let Err(err) = self
            .tuner_manager
            .call(tuner::RegisterEmitter::TunerAvailable(ctx.emitter()))
            .await
        {
            tracing::error!(?err, "Failed to register emitter for tuner::TunerAvailable");
            return;
        }

        if let Err(err) = self
            .epg
            .call(epg::RegisterEmitter::ServicesUpdated(ctx.emitter()))
            .await
        {
            tracing::error!(?err, "Failed to register emitter for epg::ServicesUpdated");
            return;
        }

        if let Err(err) = self
            .epg
            .call(epg::RegisterEmitter::ProgramsUpdated(ctx.emitter()))
            .await
        {
            tracing::error!(?err, "Failed to register emitter for epg::ProgramsUpdated");
            return;
        }

        if let Err(err) = self
            .onair_program_tracker
            .call(onair::RegisterEmitter(ctx.emitter()))
            .await
        {
            tracing::error!(?err, "Failed to register emitter for OnairProgramUpdated");
            return;
        }

        self.load_schedules();
        self.recover_interrupted_recordings(ctx).await;
        self.rebuild_queue();
        self.set_timer(ctx);

        if self.config.recording.is_records_api_enabled() {
            let calculator = self.sha256_calculator.clone().unwrap();
            let requests = self.check_records().await;
            // Don't wait for them here.  `Sha256Calculator` sends the results back to this actor,
            // which cannot receive them until this method returns.
            ctx.spawn_task(async move {
                for request in requests {
                    if let Err(err) = calculator.call(BackfillSha256(request)).await {
                        tracing::warn!(?err, "Stop calculating SHA-256 of the remaining records");
                        break;
                    }
                }
            });
        }
    }

    async fn stopping(&mut self, _ctx: &mut Context<Self>) {
        tracing::debug!("Stopping...");
        if self.has_unsaved_changes() {
            // The last chance.  The error has been logged.
            let _ = self.commit().await;
        }
    }

    async fn stopped(&mut self, _ctx: &mut Context<Self>) {
        tracing::debug!("Stopped");
    }
}

// query recording schedules

#[derive(Message)]
#[reply(Vec<RecordingSchedule>)]
pub struct QueryRecordingSchedules;

#[async_trait]
impl<T, E, O> Handler<QueryRecordingSchedules> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(
        &mut self,
        _msg: QueryRecordingSchedules,
        _ctx: &mut Context<Self>,
    ) -> <QueryRecordingSchedules as Message>::Reply {
        tracing::debug!(msg.name = "QueryRecordingSchedules");
        self.query_schedules()
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    fn query_schedules(&self) -> Vec<RecordingSchedule> {
        self.schedules
            .values()
            .sorted_by(|s1, s2| {
                let e1 = QueueItem {
                    program_id: s1.program.id,
                    start_at: s1.program.start_at.unwrap(),
                    priority: s1.options.priority,
                };
                let e2 = QueueItem {
                    program_id: s2.program.id,
                    start_at: s2.program.start_at.unwrap(),
                    priority: s2.options.priority,
                };
                e1.cmp(&e2).reverse()
            })
            .cloned()
            .collect_vec()
    }
}

// query recording schedule

#[derive(Message)]
#[reply(Result<RecordingSchedule, Error>)]
pub struct QueryRecordingSchedule {
    pub program_id: ProgramId,
}

#[async_trait]
impl<T, E, O> Handler<QueryRecordingSchedule> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(
        &mut self,
        msg: QueryRecordingSchedule,
        _ctx: &mut Context<Self>,
    ) -> <QueryRecordingSchedule as Message>::Reply {
        tracing::debug!(msg.name = "QueryRecordingSchedule", %msg.program_id);
        self.query_schedule(msg.program_id)
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    fn query_schedule(&self, program_id: ProgramId) -> Result<RecordingSchedule, Error> {
        self.schedules
            .get(&program_id)
            .cloned()
            .ok_or(Error::ScheduleNotFound)
    }
}

// add recording schedule

#[derive(Message)]
#[reply(Result<RecordingSchedule, Error>)]
pub struct AddRecordingSchedule {
    pub schedule: RecordingSchedule,
}

#[async_trait]
impl<T, E, O> Handler<AddRecordingSchedule> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::QueryOnairProgram>,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(
        &mut self,
        msg: AddRecordingSchedule,
        ctx: &mut Context<Self>,
    ) -> <AddRecordingSchedule as Message>::Reply {
        tracing::debug!(
            msg.name = "AddRecordingSchedule",
            %msg.schedule.program.id,
            ?msg.schedule.options.content_path,
            %msg.schedule.options.priority,
            ?msg.schedule.options.pre_filters,
            ?msg.schedule.options.post_filters,
        );
        let program_id = msg.schedule.program.id;
        self.add_schedule(msg.schedule)?;
        if let Err(err) = self.save_schedules() {
            self.schedules.remove(&program_id);
            self.commit_or_retry(ctx).await;
            return Err(err);
        }
        // TODO: `schedule` should be updated before adding it.
        if self
            .update_schedule_with_onair_program(program_id.into())
            .await
        {
            self.commit_or_retry(ctx).await;
        }
        self.rebuild_queue();
        self.set_timer(ctx);
        self.query_schedule(program_id)
    }
}

impl<T, E, O> RecordingManager<T, E, O>
where
    O: Call<onair::QueryOnairProgram>,
{
    // Returns `true` if any schedule may have been updated.
    async fn update_schedule_with_onair_program(&mut self, service_id: ServiceId) -> bool {
        let mut updated = false;
        let msg = onair::QueryOnairProgram { service_id };
        match self.onair_program_tracker.call(msg).await {
            Ok(Ok(onair_program)) => {
                if let Some(program) = onair_program.current {
                    // The start time in EIT[p/f] may be undefined.
                    if program.start_at.is_some() {
                        updated |= self.schedules.contains_key(&program.id);
                        self.update_schedule_by_onair_program(program).await;
                    }
                }
                if let Some(program) = onair_program.next {
                    // The start time in EIT[p/f] may be undefined.
                    if program.start_at.is_some() {
                        updated |= self.schedules.contains_key(&program.id);
                        self.update_schedule_by_onair_program(program).await;
                    }
                }
            }
            Ok(Err(_)) => {
                // No tracker, nothing to do.
            }
            Err(err) => {
                tracing::error!(
                    %err,
                    %service_id,
                    "Failed to get on-air TV programs",
                );
            }
        }
        updated
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    fn add_schedule(&mut self, schedule: RecordingSchedule) -> Result<(), Error> {
        let program_id = schedule.program.id;

        if self.schedules.contains_key(&program_id) {
            let err = Error::AlreadyExists;
            tracing::warn!(%err, %schedule.program.id);
            return Err(err);
        }

        // We don't check the start and end times of the TV program here and
        // simply add a schedule for it.  Additional checks will be performed
        // in later stages.
        self.schedules.insert(program_id, schedule);
        tracing::info!(
            schedule.program.id = %program_id,
            "Added",
        );

        Ok(())
    }
}

// remove recording schedule

#[derive(Message)]
#[reply(Result<RecordingSchedule, Error>)]
pub struct RemoveRecordingSchedule {
    pub program_id: ProgramId,
}

#[async_trait]
impl<T, E, O> Handler<RemoveRecordingSchedule> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(
        &mut self,
        msg: RemoveRecordingSchedule,
        ctx: &mut Context<Self>,
    ) -> <RemoveRecordingSchedule as Message>::Reply {
        tracing::debug!(msg.name = "RemoveRecordingSchedule", %msg.program_id);
        let program_id = msg.program_id;
        match self.schedules.remove(&program_id) {
            Some(schedule) => {
                if let Err(err) = self.save_schedules() {
                    self.schedules.insert(program_id, schedule);
                    self.commit_or_retry(ctx).await;
                    return Err(err);
                }
                // Stop it only after the removal is saved, because it cannot be undone.
                if schedule.is_recording() {
                    let _ = self.stop_recorder(program_id);
                }
                self.rebuild_queue();
                self.set_timer(ctx);
                Ok(schedule)
            }
            None => {
                tracing::warn!(
                    schedule.program.id = %program_id,
                    "No such schedule added",
                );
                Err(Error::ScheduleNotFound)
            }
        }
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    fn stop_recorder(&mut self, program_id: ProgramId) -> Result<(), Error> {
        match self.recorders.get_mut(&program_id) {
            Some(recorder) => {
                match recorder.stop_trigger.take() {
                    Some(_) => {
                        tracing::info!(
                            schedule.program.id = %program_id,
                            recorder.pipeline.id = %recorder.pipeline.id(),
                            "Stop recorder pipeline",
                        );
                    }
                    None => {
                        tracing::warn!(
                            schedule.program.id = %program_id,
                            recorder.pipeline.id = %recorder.pipeline.id(),
                            "Recorder pipeline already stopped",
                        );
                    }
                }
                Ok(())
            }
            None => {
                tracing::error!(
                    schedule.program.id = %program_id,
                    "No such recorder found, maybe already stopped",
                );
                Err(Error::RecorderNotFound)
            }
        }
    }
}

// remove recording schedules

#[derive(Message)]
#[reply(Result<(), Error>)]
pub struct RemoveRecordingSchedules {
    pub target: RemovalTarget,
}

#[derive(Debug)]
pub enum RemovalTarget {
    All,
    Tag(String),
}

#[async_trait]
impl<T, E, O> Handler<RemoveRecordingSchedules> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(
        &mut self,
        msg: RemoveRecordingSchedules,
        ctx: &mut Context<Self>,
    ) -> <RemoveRecordingSchedules as Message>::Reply {
        tracing::debug!(msg.name = "RemoveRecordingSchedules", ?msg.target);
        let removed = self.remove_schedules(msg.target, Jst::now());
        if let Err(err) = self.save_schedules() {
            let removed = removed.into_iter().map(|s| (s.program.id, s));
            self.schedules.extend(removed);
            self.commit_or_retry(ctx).await;
            return Err(err);
        }
        // Stop them only after the removal is saved, because it cannot be undone.
        for schedule in removed.iter().filter(|s| s.is_recording()) {
            let _ = self.stop_recorder(schedule.program.id);
        }
        self.rebuild_queue();
        self.set_timer(ctx);
        Ok(())
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    // Returns the removed schedules.  Recorders of them are not stopped.
    fn remove_schedules(
        &mut self,
        target: RemovalTarget,
        now: DateTime<Jst>,
    ) -> Vec<RecordingSchedule> {
        match target {
            RemovalTarget::All => self.clear_schedules(),
            RemovalTarget::Tag(tag) => self.remove_schedules_by_tag(&tag, now),
        }
    }

    fn clear_schedules(&mut self) -> Vec<RecordingSchedule> {
        tracing::info!("Remove all schedules");
        std::mem::take(&mut self.schedules).into_values().collect()
    }

    fn remove_schedules_by_tag(&mut self, tag: &str, now: DateTime<Jst>) -> Vec<RecordingSchedule> {
        use RecordingScheduleState::*;

        // No notification message will be emitted.
        // Users know what they are doing.

        let prep_time = Duration::try_seconds(PREP_SECS).unwrap();
        tracing::info!(tag, "Remove tagged schedules");
        let removable = |schedule: &RecordingSchedule| {
            if !schedule.tags.contains(tag) {
                return false;
            }
            // Schedules in "Tracking", "Waiting" and "Recording" are retained.
            match schedule.state {
                Scheduled => {
                    let start_time = schedule.program.start_at.unwrap();
                    // Always retain schedules which will start soon
                    // (or have already started).
                    start_time - now > prep_time
                }
                Tracking | Waiting | Recording => {
                    // Always retained.
                    false
                }
                Rescheduling | Finished | Failed => {
                    // Always removed.
                    true
                }
            }
        };
        let program_ids = self
            .schedules
            .iter()
            .filter(|(_, schedule)| removable(schedule))
            .map(|(&program_id, _)| program_id)
            .collect_vec();
        program_ids
            .into_iter()
            .filter_map(|program_id| self.schedules.remove(&program_id))
            .collect()
    }
}

// query recording history

#[derive(Message)]
#[reply(Vec<RecordingSchedule>)]
pub struct QueryRecordingHistory;

#[async_trait]
impl<T, E, O> Handler<QueryRecordingHistory> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(
        &mut self,
        _msg: QueryRecordingHistory,
        _ctx: &mut Context<Self>,
    ) -> <QueryRecordingSchedules as Message>::Reply {
        tracing::debug!(msg.name = "QueryRecordingHistory");
        self.query_history()
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    fn query_history(&self) -> Vec<RecordingSchedule> {
        self.history.clone()
    }
}

// delete recording history

#[derive(Message)]
#[reply(Result<(), Error>)]
pub struct DeleteRecordingHistory;

#[async_trait]
impl<T, E, O> Handler<DeleteRecordingHistory> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(
        &mut self,
        _msg: DeleteRecordingHistory,
        ctx: &mut Context<Self>,
    ) -> <DeleteRecordingHistory as Message>::Reply {
        tracing::debug!(msg.name = "DeleteRecordingHistory");
        let history = std::mem::take(&mut self.history);
        if let Err(err) = self.save_schedules() {
            self.history = history;
            self.commit_or_retry(ctx).await;
            return Err(err);
        }
        Ok(())
    }
}

// query recording recorders

#[derive(Message)]
#[reply(Vec<RecorderModel>)]
pub struct QueryRecordingRecorders;

#[async_trait]
impl<T, E, O> Handler<QueryRecordingRecorders> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(
        &mut self,
        _msg: QueryRecordingRecorders,
        _ctx: &mut Context<Self>,
    ) -> <QueryRecordingRecorders as Message>::Reply {
        tracing::debug!(msg.name = "QueryRecordingRecorders");
        self.recorders
            .iter()
            .map(|(&program_id, recorder)| recorder.get_model(program_id))
            .collect()
    }
}

// query recording recorder

#[derive(Message)]
#[reply(Result<RecorderModel, Error>)]
pub struct QueryRecordingRecorder {
    pub program_id: ProgramId,
}

#[async_trait]
impl<T, E, O> Handler<QueryRecordingRecorder> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(
        &mut self,
        msg: QueryRecordingRecorder,
        _ctx: &mut Context<Self>,
    ) -> <QueryRecordingRecorder as Message>::Reply {
        tracing::debug!(msg.name = "QueryRecordingRecorder", %msg.program_id);
        self.recorders
            .get(&msg.program_id)
            .map(|recorder| recorder.get_model(msg.program_id))
            .ok_or(Error::RecorderNotFound)
    }
}

// start recording

#[derive(Message)]
#[reply(Result<(), Error>)]
pub struct StartRecording {
    pub schedule: RecordingSchedule,
}

#[async_trait]
impl<T, E, O> Handler<StartRecording> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(
        &mut self,
        msg: StartRecording,
        ctx: &mut Context<Self>,
    ) -> <StartRecording as Message>::Reply {
        tracing::debug!(
            msg.name = "StartRecording",
            %msg.schedule.program.id,
            ?msg.schedule.options.content_path,
            %msg.schedule.options.priority,
            ?msg.schedule.options.pre_filters,
            ?msg.schedule.options.post_filters,
        );
        let program_id = msg.schedule.program.id;
        if self.recorders.contains_key(&program_id) {
            return Err(Error::AlreadyExists);
        }
        self.add_schedule(msg.schedule)?;
        // Don't start recording unless the schedule is saved.
        if let Err(err) = self.save_schedules() {
            self.schedules.remove(&program_id);
            self.commit_or_retry(ctx).await;
            return Err(err);
        }
        self.start_recording(program_id, ctx.address().clone(), ctx)
            .await;
        // The request succeeds only if the schedule and the record have been saved.
        let record_saved = match self.recorders.get(&program_id) {
            Some(recorder) => {
                let record_id = RecordId::from((recorder.started_at, program_id));
                !self.unsaved_records.contains_key(&record_id)
            }
            None => true,
        };
        let result = if record_saved {
            self.save_schedules()
        } else {
            Err(Error::SaveFailed("records"))
        };
        if result.is_err() {
            self.abort_recording(program_id);
        }
        self.commit_or_retry(ctx).await;
        result
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    // Discards a recording which has just been started by a request, together with its schedule and
    // its record.  The content file is left.
    fn abort_recording(&mut self, program_id: ProgramId) {
        tracing::warn!(schedule.program.id = %program_id, "Abort recording");

        if self.schedules.remove(&program_id).is_none() {
            // It has failed to start.
            if self.history.last().map(|s| s.program.id) == Some(program_id) {
                self.history.pop();
            }
        }

        let mut record_id = None;
        if let Some(recorder) = self.recorders.get_mut(&program_id) {
            // The recorder is removed when `RecordingStopped` is received.
            recorder.aborted = true;
            recorder.stop_trigger.take();
            record_id = Some(RecordId::from((recorder.started_at, program_id)));
        }

        if let Some(ref record_id) = record_id {
            self.unsaved_records.shift_remove(record_id);
            if let Some(record_path) = make_record_path(&self.config, record_id) {
                if record_path.exists() {
                    let result = std::fs::remove_file(&record_path)
                        .and_then(|_| file_util::sync_parent_dir(&record_path));
                    if let Err(err) = result {
                        tracing::error!(%err, ?record_path, "Failed to remove");
                    }
                }
            }
        }

        self.pending_events.retain(|event| match event {
            PendingEvent::Started(id)
            | PendingEvent::Stopped(id)
            | PendingEvent::Failed(id, _)
            | PendingEvent::Rescheduled(id) => *id != program_id,
            PendingEvent::RecordSaved(id, _) => Some(id) != record_id.as_ref(),
            PendingEvent::CalculateSha256(request) => {
                Some(&request.record_id) != record_id.as_ref()
            }
        });
    }
}

// stop recording

#[derive(Message)]
#[reply(Result<(), Error>)]
pub struct StopRecording {
    pub program_id: ProgramId,
}

#[async_trait]
impl<T, E, O> Handler<StopRecording> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(
        &mut self,
        msg: StopRecording,
        _ctx: &mut Context<Self>,
    ) -> <StopRecording as Message>::Reply {
        tracing::debug!(
            msg.name = "StopRecording",
            %msg.program_id,
        );
        // This function doesn't wait for the recorder to stop completely.
        //
        // Dropping the stop trigger will stop the tuner pipeline and this
        // will cause EOF in the recording pipeline.  A `RecordingStopped`
        // signal will be emitted, and then it will be handled in the handler
        // as usual.
        self.recorders
            .get_mut(&msg.program_id)
            .ok_or(Error::RecorderNotFound)?
            .stop_trigger
            .take();
        Ok(())
    }
}

// save schedules

#[derive(Message)]
struct SaveSchedules;

#[async_trait]
impl<T, E, O> Handler<SaveSchedules> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(&mut self, _msg: SaveSchedules, ctx: &mut Context<Self>) {
        tracing::debug!(msg.name = "SaveSchedules");
        self.save_retry_token = None;
        self.commit_or_retry(ctx).await;
    }
}

// process recording

#[derive(Message)]
struct ProcessRecording;

#[async_trait]
impl<T, E, O> Handler<ProcessRecording> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(&mut self, _msg: ProcessRecording, ctx: &mut Context<Self>) {
        tracing::debug!(msg.name = "ProcessRecording");
        let now = Jst::now();

        let mut changed = false;

        if self.maintain_schedules(now).await {
            self.rebuild_queue();
            changed = true;
        }

        let program_ids = self.dequeue_next_schedules(now);
        if !program_ids.is_empty() {
            changed = true;
        }

        for program_id in program_ids.into_iter() {
            self.start_recording(program_id, ctx.address().clone(), ctx)
                .await;
        }

        if self.maintain_history(now) {
            changed = true;
        }

        self.set_timer(ctx);
        if changed || !self.pending_events.is_empty() {
            self.commit_or_retry(ctx).await;
        }
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    async fn maintain_schedules(&mut self, now: DateTime<Jst>) -> bool {
        use RecordingScheduleState::*;

        let max_delay = Duration::try_hours(MAX_DELAY_HOURS).unwrap();

        let mut expired = vec![];
        let mut ended = vec![];

        for schedule in self.schedules.values() {
            if schedule.is_recording() {
                continue;
            }

            if matches!(schedule.state, Finished | Failed) {
                tracing::error!(%schedule.program.id, ?schedule.state, "INCONSISTENT: Invalid state");
                continue;
            }

            if schedule.program.start_at.unwrap() + max_delay <= now {
                expired.push(schedule.program.id);
                continue;
            }

            if matches!(schedule.state, Scheduled | Tracking | Waiting) {
                if let Some(end_at) = schedule.program.end_at() {
                    if end_at <= now {
                        ended.push((schedule.program.id, schedule.state != Waiting));
                    }
                }
            }
        }

        let changed = !expired.is_empty() || !ended.is_empty();

        for program_id in expired.into_iter() {
            tracing::error!(schedule.program.id = %program_id, "Schedule has expired");
            let mut schedule = self.schedules.remove(&program_id).unwrap();
            schedule.state = Failed;
            schedule.failure_reason = Some(RecordingFailureReason::ScheduleExpired);
            self.history.push(schedule);
            self.pending_events.push(PendingEvent::Failed(
                program_id,
                RecordingFailureReason::ScheduleExpired,
            ));
        }

        for (program_id, rescheduling) in ended.into_iter() {
            tracing::error!(schedule.program.id = %program_id, "TV program has alraedy ended");
            if rescheduling {
                tracing::warn!(schedule.program.id = %program_id, "Need rescheduling");
                let schedule = self.schedules.get_mut(&program_id).unwrap();
                schedule.state = Rescheduling;
                schedule.failure_reason = Some(RecordingFailureReason::ProgramEnded);
            } else {
                let mut schedule = self.schedules.remove(&program_id).unwrap();
                schedule.state = Failed;
                debug_assert!(schedule.failure_reason.is_some());
                self.history.push(schedule);
            }
            self.pending_events.push(PendingEvent::Failed(
                program_id,
                RecordingFailureReason::ProgramEnded,
            ));
        }

        changed
    }

    fn dequeue_next_schedules(&mut self, now: DateTime<Jst>) -> Vec<ProgramId> {
        let mut program_ids = vec![];
        let prep_secs = Duration::try_seconds(PREP_SECS).unwrap();
        while let Some(schedule) = self.queue.peek() {
            if schedule.start_at - now <= prep_secs {
                let schedule = self.queue.pop().unwrap();
                debug_assert!(self.schedules.contains_key(&schedule.program_id));
                program_ids.push(schedule.program_id);
            } else {
                break;
            }
        }
        program_ids
    }

    fn maintain_history(&mut self, now: DateTime<Jst>) -> bool {
        let max_delay = Duration::try_hours(MAX_HISTORY_RETAIN_HOURS).unwrap();

        let len = self.history.len();

        self.history.retain(|schedule| {
            use RecordingScheduleState::*;
            debug_assert!(matches!(schedule.state, Finished | Failed));
            schedule.program.start_at.unwrap() + max_delay > now
        });

        // No SSE event is sent.

        self.history.len() != len
    }
}

impl<T, E, O> RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn start_recording<C: Spawn>(
        &mut self,
        program_id: ProgramId,
        addr: Address<Self>,
        ctx: &C,
    ) {
        if !self.schedules.contains_key(&program_id) {
            tracing::error!(schedule.program.id = %program_id, "No such schedule");
            return;
        }

        match self.do_start_recording(program_id, addr, ctx).await {
            Ok(_) => {
                tracing::info!(
                    schedule.program.id = %program_id,
                    "Start recording",
                );
            }
            Err(err) => {
                tracing::error!(%err, schedule.program.id = %program_id, "Failed to start recording");
                let reason = RecordingFailureReason::StartRecordingFailed {
                    message: format!("{err}"),
                };
                if matches!(err, Error::TunerUnavailable) {
                    // A recording.failed event will be sent, but the recording schedule continues
                    // waiting for a tuner to become available.
                    tracing::warn!(schedule.program.id = %program_id, "Wait for tuner to become available");
                    let schedule = self.schedules.get_mut(&program_id).unwrap();
                    schedule.state = RecordingScheduleState::Waiting;
                    schedule.failure_reason = Some(reason.clone());
                } else {
                    let mut schedule = self.schedules.remove(&program_id).unwrap();
                    schedule.state = RecordingScheduleState::Failed;
                    schedule.failure_reason = Some(reason.clone());
                    self.history.push(schedule);
                }
                self.pending_events
                    .push(PendingEvent::Failed(program_id, reason));
            }
        }
    }

    async fn do_start_recording<C: Spawn>(
        &mut self,
        program_id: ProgramId,
        addr: Address<Self>,
        ctx: &C,
    ) -> Result<(), Error> {
        if self.recorders.contains_key(&program_id) {
            return Err(Error::AlreadyExists);
        }

        // TODO: copied from web::program_stream_g().

        let service_id = program_id.into();
        let schedule = self.schedules.get(&program_id).unwrap();

        let clock = self.epg.call(QueryClock { service_id }).await??;

        let stream = self
            .tuner_manager
            .call(StartStreaming {
                channel: schedule.service.channel.clone(),
                user: TunerUser {
                    info: TunerUserInfo::Recorder(program_id),
                    priority: schedule.options.priority.into(),
                },
                stream_id: None,
            })
            .await??;

        // stop_trigger must be created here in order to stop streaming when
        // an error occurs.
        let msg = StopStreaming { id: stream.id() };
        let stop_trigger = self.tuner_manager.trigger(msg);

        let video_tags: Vec<u8> = schedule
            .program
            .video
            .iter()
            .map(|video| video.component_tag)
            .collect();

        let audio_tags: Vec<u8> = schedule
            .program
            .audios
            .values()
            .map(|audio| audio.component_tag)
            .collect();

        let mut builder = mustache::MapBuilder::new();
        builder = builder
            .insert_str("channel_name", &schedule.service.channel.name)
            .insert("channel_type", &schedule.service.channel.channel_type)?
            .insert_str("channel", &schedule.service.channel.channel)
            .insert("sid", &program_id.sid().value())?
            .insert("eid", &program_id.eid().value())?
            .insert("clock_pid", &clock.pid)?
            .insert("clock_pcr", &clock.pcr)?
            .insert("clock_time", &clock.time)?
            .insert("video_tags", &video_tags)?
            .insert("audio_tags", &audio_tags)?;
        let data = builder.build();

        let mut builder = FilterPipelineBuilder::new(data, false);
        builder.add_pre_filters(&self.config.pre_filters, &schedule.options.pre_filters)?;
        if !stream.is_decoded() {
            builder.add_decode_filter(&self.config.filters.decode_filter)?;
        }
        builder.add_program_filter(&self.config.filters.program_filter)?;
        builder.add_post_filters(&self.config.post_filters, &schedule.options.post_filters)?;
        let (filters, content_type, _) = builder.build();

        let now = Jst::now();
        let record_id = RecordId::from((now, program_id));

        let content_path = make_content_path_from_schedule(&self.config, &record_id, schedule);
        // We assumed that schedule.content_path has already been normalized.
        if let Some(dir) = content_path.parent() {
            // Create missing directories if they don't exist.
            tokio::fs::create_dir_all(dir).await?;
        }

        let log_filter = schedule.options.log_filter.as_ref().or(self
            .config
            .recording
            .log_filter
            .as_ref());

        let mut builder = CommandPipelineBuilder::new(filters, stream.id(), "recording");
        match log_filter {
            Some(log_filter) => {
                builder.set_log_filter(log_filter);
                match log_filter.as_str() {
                    "" | "off" => {
                        builder.set_logging(false); // Disable logging
                    }
                    _ => {
                        builder.set_logging(true); // Enable logging
                        let log_path = make_log_path_from_content_path(&content_path);
                        builder.set_log_file(log_path);
                    }
                }
            }
            None => {
                // logging to STDOUT (compatible with 3.x and older).
            }
        }
        let mut pipeline = builder.build(ctx)?;
        let (input, output) = pipeline.take_endpoints();

        let fut = async move {
            let _ = stream.pipe(input).await;
        };
        ctx.spawn_task(fut);

        // `true` once everything has been flushed to the content file.  Streams opened during the
        // recording follow the file through this channel, see `content_stream()`.
        let (progress_tx, progress) = watch::channel(false);

        // Inner future in order to capture the result in an outer future.
        let inner_fut = {
            let content_path = content_path.clone();
            async move { write_content(output, &content_path, progress_tx).await }
        };
        // Outer future emits messages to observers.
        let fut = {
            async move {
                addr.emit(RecordingStarted { program_id }).await;
                let _stopped = addr.trigger(RecordingStopped { program_id });
                let result = inner_fut.await;
                if let Err(err) = result {
                    addr.emit(RecordingFailed {
                        program_id,
                        reason: RecordingFailureReason::IoError {
                            message: format!("{err}"),
                            os_error: err.raw_os_error(),
                        },
                    })
                    .await;
                }
            }
        };

        let recorder = Recorder {
            progress,
            started_at: now,
            pipeline,
            stop_trigger: Some(stop_trigger),
            content_type: content_type.clone(),
            failure: None,
            aborted: false,
        };
        self.recorders.insert(program_id, recorder);
        self.schedules.get_mut(&program_id).unwrap().state = RecordingScheduleState::Recording;

        // Spawn the following task after the recorder is inserted so that
        // actors receiving RecordingStarted messages can access the recorder.
        ctx.spawn_task(fut);

        let record_path = make_record_path(&self.config, &record_id);
        if let Some(record_path) = record_path {
            let schedule = self.schedules.get(&program_id).unwrap();
            let content_path = make_relative_content_path(&self.config, &content_path);
            let record = Record::new(record_id, now, schedule, content_path, content_type);
            self.create_record(&record_path, &record).await;
        }

        Ok(())
    }
}

// query records

#[derive(Message)]
#[reply(Result<Vec<(Record, Option<u64>)>, Error>)]
pub struct QueryRecords;

#[async_trait]
impl<T, E, O> Handler<QueryRecords> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(
        &mut self,
        _msg: QueryRecords,
        _ctx: &mut Context<Self>,
    ) -> <QueryRecords as Message>::Reply {
        tracing::debug!(msg.name = "QueryRecords");
        self.query_records().await
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    async fn query_records(&self) -> Result<Vec<(Record, Option<u64>)>, Error> {
        if self.config.recording.records_dir.is_none() {
            return Err(Error::WrongConfig("config.recording.records-dir"));
        }

        scan_records(&self.config, |record_path, result| match result {
            Ok(tuple) => Some(tuple),
            Err(err) => {
                tracing::warn!(?record_path, ?err, "Failed to load, skip");
                None
            }
        })
        .await
    }
}

// query record

#[derive(Message)]
#[reply(Result<(Record, Option<u64>), Error>)]
pub struct QueryRecord {
    pub id: RecordId,
}

#[async_trait]
impl<T, E, O> Handler<QueryRecord> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(
        &mut self,
        msg: QueryRecord,
        _ctx: &mut Context<Self>,
    ) -> <QueryRecord as Message>::Reply {
        tracing::debug!(msg.name = "QueryRecord", %msg.id);
        self.query_record(&msg.id).await
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    async fn query_record(&self, id: &RecordId) -> Result<(Record, Option<u64>), Error> {
        let record_path = match make_record_path(&self.config, id) {
            Some(record_path) => record_path,
            None => return Err(Error::WrongConfig("config.recording.records-dir")),
        };

        load_record(&self.config, &record_path).await
    }
}

// remove record

#[derive(Message)]
#[reply(Result<(bool, bool), Error>)]
pub struct RemoveRecord {
    pub id: RecordId,
    pub purge: bool,
}

#[async_trait]
impl<T, E, O> Handler<RemoveRecord> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(
        &mut self,
        msg: RemoveRecord,
        ctx: &mut Context<Self>,
    ) -> <RemoveRecord as Message>::Reply {
        tracing::debug!(msg.name = "RemoveRecord", %msg.id, msg.purge);
        let result = self.remove_record(&msg.id, msg.purge).await;
        if self.save_retry_token.is_none() && !self.pending_events.is_empty() {
            self.commit_or_retry(ctx).await;
        }
        result
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    async fn remove_record(&mut self, id: &RecordId, purge: bool) -> Result<(bool, bool), Error> {
        let record_path = match make_record_path(&self.config, id) {
            Some(record_path) => record_path,
            None => return Err(Error::WrongConfig("config.recording.records-dir")),
        };

        let (record, _) = load_record(&self.config, &record_path).await?;

        // The status is not enough, because it's left as `recording` if it cannot be saved.
        let recording = self
            .recorders
            .get(&record.program.id)
            .is_some_and(|recorder| {
                RecordId::from((recorder.started_at, record.program.id)) == record.id
            });
        if recording {
            tracing::warn!(
                ?record_path,
                "Cannot remove the record while it's recording"
            );
            return Err(Error::InvalidRequest("Now recording"));
        }

        let mut record_removed = false;
        let mut content_removed = false;

        if purge {
            let content_path = make_content_path(&self.config, &record).unwrap();
            // The record is kept unless the content is removed.  Otherwise, the content could
            // never be removed with the API, and the same request can be retried.
            match content_path.try_exists() {
                Ok(true) => match tokio::fs::remove_file(&content_path).await {
                    Ok(_) => {
                        content_removed = true;
                        self.emit_content_removed(id.clone()).await;
                    }
                    Err(err) => {
                        tracing::error!(?err, ?content_path, "Failed to remove");
                        return Ok((false, false));
                    }
                },
                Ok(false) => {
                    tracing::warn!(?record_path, ?content_path, "No content file");
                    content_removed = true;
                }
                Err(err) => {
                    tracing::error!(?err, ?content_path, "Failed to check");
                    return Ok((false, false));
                }
            }
            // The removal of the record must not be more durable than that of the content.
            if content_path.parent().is_some_and(|dir| dir.is_dir()) {
                if let Err(err) = file_util::sync_parent_dir(&content_path) {
                    tracing::error!(?err, ?content_path, "Failed to sync");
                    return Ok((false, content_removed));
                }
            }

            let log_path = make_log_path_from_content_path(&content_path);
            if log_path.exists() {
                if let Err(err) = tokio::fs::remove_file(&log_path).await {
                    tracing::error!(?err, ?log_path, "Failed to remove");
                }
            }
        }

        debug_assert!(record_path.exists());
        match tokio::fs::remove_file(&record_path).await {
            Ok(_) => {
                // Otherwise it would be saved again.
                if let Some(unsaved) = self.unsaved_records.shift_remove(id) {
                    self.finalize_schedule(unsaved);
                }
                self.pending_events.retain(
                    |event| !matches!(event, PendingEvent::RecordSaved(record_id, _) if record_id == id),
                );
                // The removal may be lost by a power failure until the directory is synced.
                match file_util::sync_parent_dir(&record_path) {
                    Ok(_) => {
                        record_removed = true;
                        self.emit_record_removed(id.clone()).await;
                    }
                    Err(err) => tracing::error!(?err, ?record_path, "Failed to sync"),
                }
            }
            Err(err) => tracing::error!(?err, ?record_path),
        }

        Ok((record_removed, content_removed))
    }
}

// open content

type BoxedStream = Pin<Box<dyn Stream<Item = std::io::Result<Bytes>> + Send>>;
type ContentStream = MpegTsStream<RecordId, BoxedStream>;

#[derive(Message)]
#[reply(Result<ContentStream, Error>)]
pub struct OpenContent {
    pub id: RecordId,
    pub range: Option<ContentRange>,
}

impl OpenContent {
    pub fn new(id: RecordId, range: Option<ContentRange>) -> Self {
        Self { id, range }
    }
}

#[async_trait]
impl<T, E, O> Handler<OpenContent> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(
        &mut self,
        msg: OpenContent,
        _ctx: &mut Context<Self>,
    ) -> <OpenContent as Message>::Reply {
        tracing::debug!(msg.name = "OpenContent", %msg.id);
        self.open_content(&msg.id, msg.range.as_ref()).await
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    async fn open_content(
        &self,
        id: &RecordId,
        range: Option<&ContentRange>,
    ) -> Result<ContentStream, Error> {
        let record_path = match make_record_path(&self.config, id) {
            Some(record_path) => record_path,
            None => return Err(Error::WrongConfig("config.recording.records-dir")),
        };

        let (record, content_length) = load_record(&self.config, &record_path).await?;
        let _content_length = match content_length {
            Some(content_length) if content_length > 0 => content_length,
            _ => return Err(Error::NoContent),
        };

        // Follow only a recording this process is writing.  A range stops at the current end, as
        // `dd` did.  The record ID check keeps a re-recording of the same program from being
        // followed by mistake.
        let progress = self
            .recorders
            .get(&record.program.id)
            .filter(|recorder| {
                range.is_none()
                    && RecordId::from((recorder.started_at, record.program.id)) == record.id
            })
            .map(|recorder| recorder.progress.clone());

        open_content_stream(&self.config, &record, range, progress).await
    }
}

// register emitter

#[derive(Message)]
#[reply(usize)]
pub enum RegisterEmitter {
    RecordingStarted(Emitter<RecordingStarted>),
    RecordingStopped(Emitter<RecordingStopped>),
    RecordingFailed(Emitter<RecordingFailed>),
    RecordingRescheduled(Emitter<RecordingRescheduled>),
    RecordSaved(Emitter<RecordSaved>),
    RecordRemoved(Emitter<RecordRemoved>),
    ContentRemoved(Emitter<ContentRemoved>),
    RecordBroken(Emitter<RecordBroken>),
    ContentSha256Calculated(Emitter<ContentSha256Calculated>),
}

#[async_trait]
impl<T, E, O> Handler<RegisterEmitter> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(
        &mut self,
        msg: RegisterEmitter,
        ctx: &mut Context<Self>,
    ) -> <RegisterEmitter as Message>::Reply {
        debug_assert!(self.config.recording.is_enabled());
        match msg {
            RegisterEmitter::RecordingStarted(emitter) => {
                let id = self.recording_started.register(emitter.clone());
                tracing::debug!(msg.name = "RegisterEmitter::RecordingStarted", id);
                if id != 0 {
                    // Sending many messages in the message handler may cause a dead lock
                    // when the number of messages to be sent is larger than the capacity
                    // of the emitter's channel.  See the issue #705 for example.
                    ctx.set_post_process(RegisterEmitterPostProcess(emitter));
                }
                id
            }
            RegisterEmitter::RecordingStopped(emitter) => {
                let id = self.recording_stopped.register(emitter);
                tracing::debug!(msg.name = "RegisterEmitter::RecordingStopped", id);
                id
            }
            RegisterEmitter::RecordingFailed(emitter) => {
                let id = self.recording_failed.register(emitter);
                tracing::debug!(msg.name = "RegisterEmitter::RecordingFailed", id);
                id
            }
            RegisterEmitter::RecordingRescheduled(emitter) => {
                let id = self.recording_rescheduled.register(emitter);
                tracing::debug!(msg.name = "RegisterEmitter::RecordingRescheduled", id);
                id
            }
            RegisterEmitter::RecordSaved(emitter) => {
                debug_assert!(self.config.recording.is_records_api_enabled());
                // Create a task to send messages.
                //
                // Sending many messages in the message handler may cause a dead lock
                // when the number of messages to be sent is larger than the capacity
                // of the emitter's channel.  See the issue #705 for example.
                let task =
                    Self::emit_record_saved_for_each_record(self.config.clone(), emitter.clone());
                ctx.spawn_task(task);
                let id = self.record_saved.register(emitter);
                tracing::debug!(msg.name = "RegisterEmitter::RecordSaved", id);
                id
            }
            RegisterEmitter::RecordBroken(emitter) => {
                debug_assert!(self.config.recording.is_records_api_enabled());
                let id = self.record_broken.register(emitter);
                tracing::debug!(msg.name = "RegisterEmitter::RecordBroken", id);
                id
            }
            RegisterEmitter::RecordRemoved(emitter) => {
                debug_assert!(self.config.recording.is_records_api_enabled());
                let id = self.record_removed.register(emitter);
                tracing::debug!(msg.name = "RegisterEmitter::RecordRemoved", id);
                id
            }
            RegisterEmitter::ContentRemoved(emitter) => {
                debug_assert!(self.config.recording.is_records_api_enabled());
                let id = self.content_removed.register(emitter);
                tracing::debug!(msg.name = "RegisterEmitter::ContentRemoved", id);
                id
            }
            RegisterEmitter::ContentSha256Calculated(emitter) => {
                debug_assert!(self.config.recording.is_records_api_enabled());
                let id = self.content_sha256_calculated.register(emitter);
                tracing::debug!(msg.name = "RegisterEmitter::ContentSha256Calculated", id);
                id
            }
        }
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    async fn emit_record_saved_for_each_record(config: Arc<Config>, emitter: Emitter<RecordSaved>) {
        let records_dir = config.recording.records_dir.as_ref().unwrap();
        for record_path in glob_records(records_dir) {
            match load_record(&config, &record_path).await {
                Ok((record, _)) => {
                    let msg = RecordSaved {
                        record_id: record.id,
                        recording_status: record.recording_status,
                    };
                    emitter.emit(msg).await;
                }
                Err(err) => tracing::error!(?record_path, ?err, "Failed to load, skip"),
            }
        }
    }
}

#[derive(Message)]
pub struct RegisterEmitterPostProcess(Emitter<RecordingStarted>);

#[async_trait]
impl<T, E, O> Handler<RegisterEmitterPostProcess> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(&mut self, msg: RegisterEmitterPostProcess, _ctx: &mut Context<Self>) {
        let emitter = msg.0;
        for &program_id in self.recorders.keys() {
            let msg = RecordingStarted { program_id };
            emitter.emit(msg).await;
        }
    }
}

// unregister emitter

#[derive(Message)]
pub enum UnregisterEmitter {
    RecordingStarted(usize),
    RecordingStopped(usize),
    RecordingFailed(usize),
    RecordingRescheduled(usize),
    RecordSaved(usize),
    RecordRemoved(usize),
    ContentRemoved(usize),
    RecordBroken(usize),
    ContentSha256Calculated(usize),
}

#[async_trait]
impl<T, E, O> Handler<UnregisterEmitter> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(&mut self, msg: UnregisterEmitter, _ctx: &mut Context<Self>) {
        debug_assert!(self.config.recording.is_enabled());
        match msg {
            UnregisterEmitter::RecordingStarted(id) => {
                tracing::debug!(msg.name = "UnregisterEmitter::RecordingStarted", id);
                self.recording_started.unregister(id);
            }
            UnregisterEmitter::RecordingStopped(id) => {
                tracing::debug!(msg.name = "UnregisterEmitter::RecordingStopped", id);
                self.recording_stopped.unregister(id);
            }
            UnregisterEmitter::RecordingFailed(id) => {
                tracing::debug!(msg.name = "UnregisterEmitter::RecordingFailed", id);
                self.recording_failed.unregister(id);
            }
            UnregisterEmitter::RecordingRescheduled(id) => {
                tracing::debug!(msg.name = "UnregisterEmitter::RecordingRescheduled", id);
                self.recording_rescheduled.unregister(id);
            }
            UnregisterEmitter::RecordSaved(id) => {
                debug_assert!(self.config.recording.is_records_api_enabled());
                tracing::debug!(msg.name = "UnregisterEmitter::RecordSaved", id);
                self.record_saved.unregister(id);
            }
            UnregisterEmitter::RecordBroken(id) => {
                debug_assert!(self.config.recording.is_records_api_enabled());
                tracing::debug!(msg.name = "UnregisterEmitter::RecordBroken", id);
                self.record_broken.unregister(id);
            }
            UnregisterEmitter::RecordRemoved(id) => {
                debug_assert!(self.config.recording.is_records_api_enabled());
                tracing::debug!(msg.name = "UnregisterEmitter::RecordRemoved", id);
                self.record_removed.unregister(id);
            }
            UnregisterEmitter::ContentRemoved(id) => {
                debug_assert!(self.config.recording.is_records_api_enabled());
                tracing::debug!(msg.name = "UnregisterEmitter::ContentRemoved", id);
                self.content_removed.unregister(id);
            }
            UnregisterEmitter::ContentSha256Calculated(id) => {
                debug_assert!(self.config.recording.is_records_api_enabled());
                tracing::debug!(msg.name = "UnregisterEmitter::ContentSha256Calculated", id);
                self.content_sha256_calculated.unregister(id);
            }
        }
    }
}

// recording started

#[derive(Clone, Message)]
pub struct RecordingStarted {
    pub program_id: ProgramId,
}

#[async_trait]
impl<T, E, O> Handler<RecordingStarted> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(&mut self, msg: RecordingStarted, _ctx: &mut Context<Self>) {
        tracing::debug!(msg.name = "RecordingStarted", %msg.program_id);
        self.handle_recording_started(msg.program_id).await;
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    async fn handle_recording_started(&mut self, program_id: ProgramId) {
        if self.recorders.get(&program_id).is_some_and(|r| r.aborted) {
            return;
        }
        tracing::info!(
            schedule.program.id = %program_id,
            "Recording started",
        );
        if self.has_unsaved_changes() {
            self.pending_events.push(PendingEvent::Started(program_id));
        } else {
            let msg = RecordingStarted { program_id };
            self.recording_started.emit(msg).await;
        }
    }
}

// recording stopped

#[derive(Clone, Message)]
pub struct RecordingStopped {
    pub program_id: ProgramId,
}

#[async_trait]
impl<T, E, O> Handler<RecordingStopped> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(&mut self, msg: RecordingStopped, ctx: &mut Context<Self>) {
        tracing::debug!(msg.name = "RecordingStopped", %msg.program_id);
        let changed = self.handle_recording_stopped(msg.program_id).await;
        if changed || !self.pending_events.is_empty() {
            self.commit_or_retry(ctx).await;
        }
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    async fn handle_recording_stopped(&mut self, program_id: ProgramId) -> bool {
        // The schedule is NOT removed for a while so that an external script
        // listening recording events can access the details of the schedule.
        //
        // It will be removed in the `ProcessRecording` message handler.

        // NOTE: `self.schedules.get_mut(&program_id)` may return `None`.
        // The schedule may have been removed before the recording stops.
        // For example, `clear_schedules()` clears schedules before the recordings stop.

        let mut changed = false;
        let mut done = false;

        let recorder = match self.recorders.get_mut(&program_id) {
            Some(recorder) => recorder,
            None => {
                tracing::error!(
                    schedule.program.id = %program_id,
                    "INCONSNSTENT: The recorder stopped before the recording stopped",
                );
                let msg = RecordingStopped { program_id };
                self.recording_stopped.emit(msg).await;
                return changed;
            }
        };

        if recorder.aborted {
            let _ = recorder.pipeline.wait().await;
            self.recorders.remove(&program_id);
            return changed;
        }
        let io_failure = recorder.failure.take();

        // Manually drop the stop trigger so that we get the exit code
        // from the program-filter without killing its process.
        if let Some(stop_trigger) = recorder.stop_trigger.take() {
            drop(stop_trigger);
        }

        let results = recorder.pipeline.wait().await;
        if check_retry(&results) {
            tracing::error!(
                schedule.program.id = %program_id,
                "Recording stopped before the TV program starts",
            );
            if let Some(schedule) = self.schedules.get_mut(&program_id) {
                tracing::warn!(
                    %schedule.program.id,
                    "Need rescheduling",
                );
                schedule.state = RecordingScheduleState::Rescheduling;
                schedule.failure_reason = Some(RecordingFailureReason::NeedRescheduling);
                changed = true;
                self.pending_events.push(PendingEvent::Failed(
                    program_id,
                    RecordingFailureReason::NeedRescheduling,
                ));
            }
        } else if let Some(reason) = io_failure.or_else(|| {
            get_first_error(&results)
                .map(|exit_code| RecordingFailureReason::PipelineError { exit_code })
        }) {
            tracing::error!(
                ?reason,
                schedule.program.id = %program_id,
                "The recording pipeline terminated abnormally",
            );
            if let Some(schedule) = self.schedules.get_mut(&program_id) {
                schedule.state = RecordingScheduleState::Failed;
                schedule.failure_reason = Some(reason.clone());
                changed = true;
                done = true;
            }
            self.pending_events
                .push(PendingEvent::Failed(program_id, reason));
        } else {
            tracing::info!(
                schedule.program.id = %program_id,
                "The recording finished successfully",
            );
            if let Some(schedule) = self.schedules.get_mut(&program_id) {
                schedule.state = RecordingScheduleState::Finished;
                changed = true;
                done = true;
            }
        }

        // Don't move the schedule from `schedules` to `history` at this point.
        // The schedule may be used in `update_record()`.

        let record_id = self
            .recorders
            .get(&program_id)
            .map(|recorder| RecordId::from((recorder.started_at, program_id)));
        self.update_record(program_id).await;

        // Unlike the schedule, the recorder should be removed after the
        // recording stopped.
        self.recorders.remove(&program_id);

        // TODO: Save recording logs to a file.
        self.pending_events.push(PendingEvent::Stopped(program_id));

        if done {
            match record_id.and_then(|id| self.unsaved_records.get_mut(&id)) {
                // Keep the schedule in the `recording` state until the record is saved.
                Some(unsaved) => {
                    if let Some(schedule) = self.schedules.get_mut(&program_id) {
                        unsaved.final_state =
                            Some((schedule.state, schedule.failure_reason.take()));
                        schedule.state = RecordingScheduleState::Recording;
                    }
                }
                None => {
                    if let Some(schedule) = self.schedules.remove(&program_id) {
                        self.history.push(schedule);
                    }
                }
            }
        }

        changed
    }
}

// recording failed

#[derive(Clone, Message)]
pub struct RecordingFailed {
    pub program_id: ProgramId,
    pub reason: RecordingFailureReason,
}

#[derive(Clone, Debug, Deserialize, Serialize, ToSchema)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum RecordingFailureReason {
    #[serde(rename_all = "camelCase")]
    StartRecordingFailed {
        message: String,
    },
    #[serde(rename_all = "camelCase")]
    IoError {
        message: String,
        os_error: Option<i32>,
    },
    #[serde(rename_all = "camelCase")]
    PipelineError {
        exit_code: i32,
    },
    NeedRescheduling,
    ProgramEnded,
    ScheduleExpired,
    RemovedFromEpg,
    /// The process died while recording.
    Interrupted,
}

#[async_trait]
impl<T, E, O> Handler<RecordingFailed> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(&mut self, msg: RecordingFailed, _ctx: &mut Context<Self>) {
        tracing::debug!(msg.name = "RecordingFailed", %msg.program_id, ?msg.reason);
        match self.recorders.get_mut(&msg.program_id) {
            // It's reported after the recording stops and the failure is saved.
            Some(recorder) => recorder.failure = Some(msg.reason),
            None => self.emit_recording_failed(msg.program_id, msg.reason).await,
        }
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    async fn emit_recording_failed(&self, program_id: ProgramId, reason: RecordingFailureReason) {
        let msg = RecordingFailed {
            program_id,
            reason: reason.clone(),
        };
        self.recording_failed.emit(msg).await;
    }
}

// recording rescheduled

#[derive(Clone, Message)]
pub struct RecordingRescheduled {
    pub program_id: ProgramId,
}

impl<T, E, O> RecordingManager<T, E, O> {
    async fn emit_recording_rescheduled(&self, program_id: ProgramId) {
        let msg = RecordingRescheduled { program_id };
        self.recording_rescheduled.emit(msg).await;
    }
}

// record saved

#[derive(Clone, Message)]
pub struct RecordSaved {
    pub record_id: RecordId,
    pub recording_status: RecordingStatus,
}

impl<T, E, O> RecordingManager<T, E, O> {
    async fn emit_record_saved(&self, record_id: RecordId, recording_status: RecordingStatus) {
        let msg = RecordSaved {
            record_id,
            recording_status,
        };
        self.record_saved.emit(msg).await;
    }
}

// record broken

#[derive(Clone, Message)]
pub struct RecordBroken {
    pub record_id: RecordId,
    pub reason: &'static str,
}

impl<T, E, O> RecordingManager<T, E, O> {
    async fn emit_record_broken(&self, record_id: RecordId, reason: &'static str) {
        let msg = RecordBroken { record_id, reason };
        self.record_broken.emit(msg).await;
    }
}

// record removed

#[derive(Clone, Message)]
pub struct RecordRemoved {
    pub record_id: RecordId,
}

impl<T, E, O> RecordingManager<T, E, O> {
    async fn emit_record_removed(&self, record_id: RecordId) {
        let msg = RecordRemoved { record_id };
        self.record_removed.emit(msg).await;
    }
}

// content removed

#[derive(Clone, Message)]
pub struct ContentRemoved {
    pub record_id: RecordId,
}

impl<T, E, O> RecordingManager<T, E, O> {
    async fn emit_content_removed(&self, record_id: RecordId) {
        let msg = ContentRemoved { record_id };
        self.content_removed.emit(msg).await;
    }
}

// content sha256 calculated

#[derive(Clone, Message)]
pub struct ContentSha256Calculated {
    pub record_id: RecordId,
    pub content_sha256: String,
}

#[async_trait]
impl<T, E, O> Handler<ContentSha256Calculated> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(&mut self, msg: ContentSha256Calculated, _ctx: &mut Context<Self>) {
        tracing::debug!(msg.name = "ContentSha256Calculated", %msg.record_id, %msg.content_sha256);
        debug_assert!(self.config.recording.is_records_api_enabled());
        let record_path = make_record_path(&self.config, &msg.record_id).unwrap();
        match load_record(&self.config, &record_path).await {
            Ok((mut record, _)) => {
                record.content_sha256 = Some(msg.content_sha256.clone());
                if file_util::save_json(&record, &record_path) {
                    tracing::info!(?record_path, "Updated successfully");
                    self.content_sha256_calculated.emit(msg).await;
                    self.emit_record_saved(record.id.clone(), record.recording_status.clone())
                        .await;
                }
            }
            // The record is not broken, it has just been removed.
            Err(Error::IoError(err)) if err.kind() == std::io::ErrorKind::NotFound => {
                tracing::debug!(?record_path, "Removed while calculating SHA-256");
            }
            Err(err) => {
                tracing::error!(?err, ?record_path, "Broken record, skip updating");
                self.emit_record_broken(msg.record_id, "Broken record")
                    .await;
            }
        }
    }
}

// TunerAvailable

#[async_trait]
impl<T, E, O> Handler<TunerAvailable> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(&mut self, msg: TunerAvailable, ctx: &mut Context<Self>) {
        tracing::debug!(msg.name = "TunerAvailable");
        let changed = self.handle_tuner_available(&msg.channel_types);
        if changed {
            self.commit_or_retry(ctx).await;
            self.rebuild_queue();
            self.set_timer(ctx);
        }
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    fn handle_tuner_available(&mut self, channel_types: &[ChannelType]) -> bool {
        let mut changed = false;
        // Change the state of all recording schedules waiting for a tuner with the same channel
        // type.  However, only the first schedule in the queue matching that channel type will be
        // allocated a tuner; the others will return to waiting.
        for schedule in self
            .schedules
            .values_mut()
            .filter(|schedule| matches!(schedule.state, RecordingScheduleState::Waiting))
            .filter(|schedule| channel_types.contains(&schedule.service.channel.channel_type))
        {
            tracing::info!(%schedule.program.id, "Tuner available, retry recording");
            schedule.state = RecordingScheduleState::Scheduled;
            changed = true;
        }

        changed
    }
}

// services updated

#[async_trait]
impl<T, E, O> Handler<epg::ServicesUpdated> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(&mut self, msg: epg::ServicesUpdated, ctx: &mut Context<Self>) {
        tracing::debug!(msg.name = "ServicesUpdated");
        let changed = self.update_schedules_by_epg_services(&msg.services).await;
        if changed {
            self.commit_or_retry(ctx).await;
            self.rebuild_queue();
            self.set_timer(ctx);
        }
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    async fn update_schedules_by_epg_services(
        &mut self,
        services: &IndexMap<ServiceId, epg::EpgService>,
    ) -> bool {
        let mut changed = false;
        let mut removed = vec![];
        self.listed_services.extend(services.keys().copied());
        self.schedules.retain(|&program_id, schedule| {
            if schedule.is_recording() {
                return true;
            }
            let service_id = ServiceId::from(program_id);
            match services.get(&service_id) {
                Some(service) => {
                    if schedule.service != *service {
                        schedule.service = service.clone();
                        changed = true;
                    }
                    true
                }
                None if self.listed_services.contains(&service_id) => {
                    tracing::warn!(%schedule.program.id, "Removed from EPG");
                    schedule.state = RecordingScheduleState::Failed;
                    schedule.failure_reason = Some(RecordingFailureReason::RemovedFromEpg);
                    self.history.push(schedule.clone());
                    removed.push(program_id);
                    changed = true;
                    false
                }
                None => true,
            }
        });

        for &program_id in removed.iter() {
            if self.recorders.contains_key(&program_id) {
                let _ = self.stop_recorder(program_id);
            }
            self.pending_events.push(PendingEvent::Failed(
                program_id,
                RecordingFailureReason::RemovedFromEpg,
            ));
        }

        changed
    }
}

// programs updated

#[async_trait]
impl<T, E, O> Handler<epg::ProgramsUpdated> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(&mut self, msg: epg::ProgramsUpdated, ctx: &mut Context<Self>) {
        tracing::debug!(msg.name = "ProgramsUpdated", %msg.service_id);
        let now = Jst::now();
        let changed = self
            .update_schedules_by_epg_programs(now, msg.service_id)
            .await;
        if changed {
            self.commit_or_retry(ctx).await;
            self.rebuild_queue();
            self.set_timer(ctx);
        }
    }
}

impl<T, E, O> RecordingManager<T, E, O>
where
    E: Call<QueryPrograms>,
{
    async fn update_schedules_by_epg_programs(
        &mut self,
        now: DateTime<Jst>,
        service_id: ServiceId,
    ) -> bool {
        let programs = match self.epg.call(QueryPrograms { service_id }).await {
            Ok(programs) => programs,
            Err(err) => {
                tracing::error!(%err, %service_id, "Failed to update schedules");
                return false;
            }
        };

        let mut changed = false;
        let mut removed = vec![];
        let mut rescheduled = vec![];

        for (&program_id, schedule) in self.schedules.iter_mut() {
            if ServiceId::from(program_id) != service_id {
                continue;
            }
            if schedule.is_recording() {
                continue;
            }
            let program = match programs.get(&program_id.eid()) {
                Some(program) => program,
                None => {
                    removed.push(program_id);
                    changed = true;
                    continue;
                }
            };
            if let Some(end_time) = program.end_at() {
                // REMARK: `programs` contains TV programs already ended.
                if end_time > now {
                    if program.start_at != schedule.program.start_at {
                        schedule.state = RecordingScheduleState::Scheduled;
                        rescheduled.push(program_id);
                    } else if schedule.state == RecordingScheduleState::Rescheduling
                        && program.start_at.is_some_and(|start_at| start_at > now)
                    {
                        // It hasn't started yet, so wait for it again.  A program which should
                        // have started is left to the on-air program tracker, otherwise recording
                        // it would be retried over and over.
                        tracing::info!(
                            schedule.program.id = %program_id,
                            "Back to the recording queue",
                        );
                        schedule.state = RecordingScheduleState::Scheduled;
                    }
                    schedule.program = program.clone();
                    changed = true;
                }
            }
        }

        for program_id in removed.into_iter() {
            tracing::warn!(schedule.program.id = %program_id, "Removed from EPG");
            let mut schedule = self.schedules.remove(&program_id).unwrap();
            schedule.state = RecordingScheduleState::Failed;
            schedule.failure_reason = Some(RecordingFailureReason::RemovedFromEpg);
            self.history.push(schedule);
            self.pending_events.push(PendingEvent::Failed(
                program_id,
                RecordingFailureReason::RemovedFromEpg,
            ));
        }

        for program_id in rescheduled.into_iter() {
            tracing::info!(schedule.program.id = %program_id, "Start time changed");
            self.pending_events
                .push(PendingEvent::Rescheduled(program_id));
        }

        changed
    }
}

// on-air program changed

#[async_trait]
impl<T, E, O> Handler<onair::OnairProgramChanged> for RecordingManager<T, E, O>
where
    T: Clone + Send + Sync + 'static,
    T: Call<tuner::RegisterEmitter>,
    T: Call<StartStreaming>,
    T: TriggerFactory<StopStreaming>,
    E: Send + Sync + 'static,
    E: Call<QueryClock>,
    E: Call<QueryPrograms>,
    E: Call<QueryService>,
    E: Call<epg::RegisterEmitter>,
    O: Clone + Send + Sync + 'static,
    O: Call<onair::RegisterEmitter>,
{
    async fn handle(&mut self, msg: onair::OnairProgramChanged, ctx: &mut Context<Self>) {
        tracing::debug!(msg.name = "OnairProgramChanged");

        let mut changed = false;

        // The start time in EIT[p/f] may be undefined.
        if let Some(program) = msg.current {
            if program.start_at.is_some() {
                changed |= self.update_schedule_by_onair_program(program).await;
            }
        }
        if let Some(program) = msg.next {
            if program.start_at.is_some() {
                changed |= self.update_schedule_by_onair_program(program).await;
            }
        }

        if changed || !self.pending_events.is_empty() {
            self.commit_or_retry(ctx).await;
            self.rebuild_queue();
            self.set_timer(ctx);
        }
    }
}

impl<T, E, O> RecordingManager<T, E, O> {
    // Returns `true` if the queue has to be rebuilt.
    async fn update_schedule_by_onair_program(&mut self, program: Arc<EpgProgram>) -> bool {
        use RecordingScheduleState::*;

        let mut rescheduled = false;
        let mut back_to_queue = false;

        if let Some(schedule) = self.schedules.get_mut(&program.id) {
            match schedule.state {
                Scheduled | Waiting | Rescheduling => {
                    rescheduled = schedule.program.start_at != program.start_at;
                    back_to_queue = !schedule.is_ready_for_recording();
                    schedule.program = (*program).clone();
                    schedule.state = Tracking;
                    tracing::info!(
                        %schedule.program.id,
                        "Start tracking changes of the schedule",
                    );
                }
                Tracking => {
                    rescheduled = schedule.program.start_at != program.start_at;
                    schedule.program = (*program).clone();
                }
                Recording => {
                    schedule.program = (*program).clone();
                    // There is no recorder while the final record is being saved.
                    if self.recorders.contains_key(&program.id) {
                        self.update_record(program.id).await;
                    }
                }
                Finished | Failed => {
                    tracing::error!("INCONSISTENT: Invalid state");
                }
            }
        }

        if rescheduled {
            tracing::info!(schedule.program.id = %program.id, "Start time changed");
            self.pending_events
                .push(PendingEvent::Rescheduled(program.id));
        }

        rescheduled || back_to_queue
    }
}

// models

#[derive(Debug, Eq)]
struct QueueItem {
    program_id: ProgramId,
    start_at: DateTime<Jst>,
    priority: i32,
}

impl Ord for QueueItem {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.start_at
            .cmp(&other.start_at)
            .reverse()
            .then_with(|| self.priority.cmp(&other.priority))
    }
}

impl PartialEq for QueueItem {
    fn eq(&self, other: &Self) -> bool {
        self.program_id == other.program_id
    }
}

impl PartialOrd for QueueItem {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RecordingSchedule {
    pub state: RecordingScheduleState,
    pub program: EpgProgram,
    pub service: EpgService,
    pub options: RecordingOptions,
    #[serde(default)]
    pub tags: HashSet<String>,
    #[serde(
        default,
        alias = "failed_reason",
        skip_serializing_if = "Option::is_none"
    )]
    pub failure_reason: Option<RecordingFailureReason>,
}

impl RecordingSchedule {
    pub fn new(
        program: EpgProgram,
        service: EpgService,
        options: RecordingOptions,
        tags: HashSet<String>,
    ) -> Self {
        RecordingSchedule {
            state: RecordingScheduleState::Scheduled,
            program,
            service,
            options,
            tags,
            failure_reason: None,
        }
    }

    fn is_ready_for_recording(&self) -> bool {
        use RecordingScheduleState::*;
        matches!(self.state, Scheduled | Tracking)
    }

    fn is_recording(&self) -> bool {
        use RecordingScheduleState::*;
        matches!(self.state, Recording)
    }

    fn is_done(&self) -> bool {
        use RecordingScheduleState::*;
        matches!(self.state, Finished | Failed)
    }
}

/// The state of a recording schedule.
///
/// This represents the lifecycle of a scheduled recording as it transitions through various
/// states during execution until it reaches a final state.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
#[derive(ToSchema)]
#[schema(title = "RecordingScheduleState")]
pub enum RecordingScheduleState {
    /// The recording is scheduled (the initial state).
    ///
    /// ### Transitions
    ///
    /// - No available tuner ([`RecordingManager::start_recording`])
    ///   => [`Waiting`]
    /// - The TV program has started or is about to start
    ///   ([`RecordingManager::update_schedule_by_onair_program`])
    ///   => [`Tracking`] (on-air program trackers are required)
    /// - Recording has started successfully ([`RecordingManager::do_start_recording`])
    ///   => [`Recording`]
    /// - The TV program has already ended ([`RecordingManager::maintain_schedules`])
    ///   => [`Rescheduling`]
    /// - Failed to start recording ([`RecordingManager::start_recording`])
    ///   => [`Failed`]
    /// - Removed from EPG ([`RecordingManager::update_schedules_by_epg_program`])
    ///   => [`Failed`]
    /// - The schedule has expired ([`RecordingManager::maintain_schedules`])
    ///   => [`Failed`]
    Scheduled,

    /// Used only when the on-air program manager is available for the target TV program's service.
    /// In this case, the schedule state always transitions to `Recording` via `Tracking`.
    ///
    /// ### Transitions
    ///
    /// - The start time of the TV program has changed via EPG
    ///   ([`RecordingManager::update_schedules_by_epg_programs`])
    ///   => [`Scheduled`]
    /// - No available tuner ([`RecordingManager::start_recording`])
    ///   => [`Waiting`]
    /// - Recording has started successfully ([`RecordingManager::do_start_recording`])
    ///   => [`Recording`]
    /// - The TV program has already ended ([`RecordingManager::maintain_schedules`])
    ///   => [`Rescheduling`]
    /// - Failed to start recording ([`RecordingManager::start_recording`])
    ///   => [`Failed`]
    /// - Removed from EPG ([`RecordingManager::update_schedules_by_epg_program`])
    ///   => [`Failed`]
    /// - The schedule has expired ([`RecordingManager::maintain_schedules`])
    ///   => [`Failed`]
    Tracking,

    /// Waiting for a tuner to become available. When the status of any tuner changes, the schedule
    /// transitions to `Scheduled` and the recording process is retried.
    ///
    /// ### Transitions
    ///
    /// - A tuner has become available ([`RecordingManager::handle_tuner_available`])
    ///   => [`Scheduled`]
    /// - The start time of the TV program has changed via EPG
    ///   ([`RecordingManager::update_schedules_by_epg_programs`])
    ///   => [`Scheduled`]
    /// - The TV program has started or is about to start
    ///   ([`RecordingManager::update_schedule_by_onair_program`])
    ///   => [`Tracking`] (on-air program trackers are required)
    /// - Removed from EPG ([`RecordingManager::update_schedules_by_epg_program`])
    ///   => [`Failed`]
    /// - The schedule has expired ([`RecordingManager::maintain_schedules`])
    ///   => [`Failed`]
    /// - The TV program has already ended ([`RecordingManager::maintain_schedules`])
    ///   => [`Failed`]
    Waiting,

    /// Recording the TV program.
    ///
    /// ### Transitions
    ///
    /// - Recording stopped before the TV program started
    ///   ([`RecordingManager::handle_recording_stopped`])
    ///   => [`Rescheduling`]
    /// - Recording finished successfully ([`RecordingManager::handle_recording_stopped`])
    ///   => [`Finished`]
    /// - Recording pipeline terminated abnormally
    ///   ([`RecordingManager::handle_recording_stopped`])
    ///   => [`Failed`]
    Recording,

    /// The schedule transitions to this state when recording fails. If the on-air program
    /// tracker is available, the schedule may be rescheduled when an EIT section ([schedule] or
    /// [p/f]) for the target TV program is emitted. Otherwise, it will eventually expire.
    ///
    /// ### Transitions
    ///
    /// - The start time of the TV program has changed via EPG
    ///   ([`RecordingManager::update_schedules_by_epg_programs`])
    ///   => [`Scheduled`]
    /// - The TV program has not started yet according to EPG
    ///   ([`RecordingManager::update_schedules_by_epg_programs`])
    ///   => [`Scheduled`]
    /// - The TV program has started or is about to start
    ///   ([`RecordingManager::update_schedule_by_onair_program`])
    ///   => [`Tracking`] (on-air program trackers are required)
    /// - Removed from EPG ([`RecordingManager::update_schedules_by_epg_program`])
    ///   => [`Failed`]
    /// - The schedule has expired ([`RecordingManager::maintain_schedules`])
    ///   => [`Failed`]
    Rescheduling,

    /// The recording finished successfully.
    Finished,

    /// The recording failed for some reason.
    Failed,
}

/// Recording options.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
#[derive(ToSchema)]
#[schema(title = "RecordingOptions")]
pub struct RecordingOptions {
    /// The path of the content file relative to `config.recording.basedir`.
    ///
    /// The path must be a valid Unicode string.
    ///
    /// ### If `config.recording.records-dir` is NOT specified
    ///
    /// This is a required option.  A response with the status code 401 will be replied if this
    /// option is not specified.
    ///
    /// ### If `config.recording.records-dir` is specified
    ///
    /// An auto-generated filename will be used for the content file if this option is not
    /// specified.
    #[schema(value_type = Option<String>)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_path: Option<PathBuf>,

    /// A priority of tuner usage.
    #[serde(default)]
    pub priority: i32,

    /// A list of pre-filters to use.
    #[serde(default)]
    pub pre_filters: Vec<String>,

    /// A list of post-filters to use.
    #[serde(default)]
    pub post_filters: Vec<String>,

    /// Log filter of the recording schedule.
    ///
    /// If this option is not specified, the value of `config.recording.log-filter` is used when
    /// the recording starts.  The log filter will be set to the environment variable
    /// `MIRAKC_ARIB_LOG` passed to the recording command pipeline.
    ///
    /// If the log filter is neither empty nor `off`, logs coming from the recording command
    /// pipeline will be stored into a log file.  The log file will be placed in the same folder as
    /// the content file and its name is "<content-file>.log".  The environment variable
    /// `MIRAKC_ARIB_LOG_NO_TIMESTAMP` will be disabled and each log will have a timestamp.
    ///
    /// If the log filter is empty or `off`, no log will come from the recording command pipeline.
    /// And the log file won't be created.
    ///
    /// For backward compatibility with 3.x and older versions, the logs will be output to STDOUT
    /// if neither this option nor `recording.log-filter` is specified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log_filter: Option<String>,
}

struct UnsavedRecord {
    record: Record,
    // Set to the schedule after the record is saved.
    final_state: Option<(RecordingScheduleState, Option<RecordingFailureReason>)>,
}

enum PendingEvent {
    Started(ProgramId),
    Stopped(ProgramId),
    Failed(ProgramId, RecordingFailureReason),
    Rescheduled(ProgramId),
    RecordSaved(RecordId, RecordingStatus),
    CalculateSha256(CalculateSha256),
}

struct Recorder {
    // Set if writing the content fails.
    failure: Option<RecordingFailureReason>,
    // Set if the request which started it has failed.
    aborted: bool,
    progress: watch::Receiver<bool>,
    started_at: DateTime<Jst>,
    pipeline: CommandPipeline<TunerSubscriptionId>,
    stop_trigger: Option<Trigger<StopStreaming>>,
    content_type: String,
}

impl Recorder {
    fn get_model(&self, program_id: ProgramId) -> RecorderModel {
        RecorderModel {
            program_id,
            started_at: self.started_at,
            pipeline: self.pipeline.get_model(),
        }
    }
}

pub struct RecorderModel {
    pub program_id: ProgramId,
    pub started_at: DateTime<Jst>,
    pub pipeline: Vec<CommandPipelineProcessModel>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, Hash)]
pub struct RecordId(String);

impl RecordId {
    fn new(timestamp: i64, program_id: u64) -> Self {
        Self(format!("{timestamp:016X}{program_id:016X}"))
    }

    pub fn value(&self) -> &str {
        &self.0
    }

    fn from_record_path(record_path: &Path) -> Self {
        debug_assert!(record_path.to_string_lossy().ends_with(".record.json"));
        let id_str = record_path.file_prefix().unwrap();
        Self::from(id_str.to_str().unwrap().to_owned())
    }
}

impl From<(DateTime<Jst>, ProgramId)> for RecordId {
    fn from(value: (DateTime<Jst>, ProgramId)) -> Self {
        Self::new(value.0.timestamp_millis(), value.1.value())
    }
}

impl From<String> for RecordId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl std::fmt::Display for RecordId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "record#{}", self.0)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Record {
    pub id: RecordId,
    pub program: EpgProgram,
    pub service: EpgService,
    pub options: RecordingOptions,
    #[serde(default)]
    pub tags: HashSet<String>,
    pub recording_status: RecordingStatus,
    #[serde(with = "ts_milliseconds")]
    pub recording_start_time: DateTime<Jst>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(with = "ts_milliseconds_option")]
    pub recording_end_time: Option<DateTime<Jst>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(with = "duration_milliseconds_option")]
    pub recording_duration: Option<Duration>,
    pub content_path: PathBuf,
    pub content_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_sha256: Option<String>,
}

impl Record {
    fn new(
        id: RecordId,
        start_time: DateTime<Jst>,
        schedule: &RecordingSchedule,
        content_path: PathBuf,
        content_type: String,
    ) -> Self {
        debug_assert!(content_path.is_relative());
        debug_assert!(!content_type.is_empty());
        Self {
            id,
            program: schedule.program.clone(),
            service: schedule.service.clone(),
            options: schedule.options.clone(),
            tags: schedule.tags.clone(),
            recording_status: RecordingStatus::Recording,
            recording_start_time: start_time,
            recording_end_time: None,
            recording_duration: None,
            content_path,
            content_type,
            content_sha256: None,
        }
    }

    fn is_done(&self) -> bool {
        matches!(
            self.recording_status,
            RecordingStatus::Finished | RecordingStatus::Failed { .. }
        )
    }

    async fn update_by_schedule(&mut self, schedule: &RecordingSchedule) {
        let now = Jst::now();

        self.program = schedule.program.clone();
        self.options = schedule.options.clone();
        self.tags = schedule.tags.clone();

        self.recording_end_time = Some(now);
        self.recording_duration = Some(now - self.recording_start_time);

        match schedule.state {
            RecordingScheduleState::Scheduled
            | RecordingScheduleState::Tracking
            | RecordingScheduleState::Waiting => unreachable!(),
            RecordingScheduleState::Recording => {
                self.recording_status = RecordingStatus::Recording;
                self.recording_end_time = None;
                self.recording_duration = None;
            }
            RecordingScheduleState::Rescheduling => {
                self.recording_status = RecordingStatus::Failed {
                    reason: RecordingFailureReason::NeedRescheduling,
                };
            }
            RecordingScheduleState::Finished => {
                self.recording_status = RecordingStatus::Finished;
            }
            RecordingScheduleState::Failed => {
                self.recording_status = RecordingStatus::Failed {
                    reason: schedule.failure_reason.clone().unwrap(),
                };
            }
        }
    }
}

/// A recording status.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub enum RecordingStatus {
    Recording,
    Finished,
    Canceled,
    Failed { reason: RecordingFailureReason },
}

// helpers

fn check_retry(results: &[std::io::Result<ExitStatus>]) -> bool {
    results.iter().any(|result| match result {
        Ok(status) => matches!(status.code(), Some(EXIT_RETRY)),
        _ => false,
    })
}

fn get_first_error(results: &[std::io::Result<ExitStatus>]) -> Option<i32> {
    results
        .iter()
        .flat_map(|result| match result {
            Ok(status) => status.code(),
            _ => None,
        })
        .find(|&code| code != 0)
}

pub fn make_schedules_path(config: &Config) -> Option<PathBuf> {
    config
        .recording
        .basedir
        .as_ref()
        .map(|basedir| basedir.join("schedules.v1.json"))
}

fn make_record_path(config: &Config, record_id: &RecordId) -> Option<PathBuf> {
    config
        .recording
        .records_dir
        .as_ref()
        .map(|records_dir| records_dir.join(format!("{}.record.json", record_id.value())))
}

fn make_content_filename(record_id: &RecordId) -> String {
    format!("{}.content", record_id.value())
}

fn make_content_path(config: &Config, record: &Record) -> Option<PathBuf> {
    config
        .recording
        .basedir
        .as_ref()
        .map(|basedir| basedir.join(&record.content_path))
}

fn make_relative_content_path(config: &Config, content_path: &Path) -> PathBuf {
    let basedir = config.recording.basedir.as_ref().unwrap();
    content_path.strip_prefix(basedir).unwrap().to_owned()
}

fn make_content_path_from_schedule(
    config: &Config,
    record_id: &RecordId,
    schedule: &RecordingSchedule,
) -> PathBuf {
    let basedir = config.recording.basedir.as_ref().unwrap();

    match schedule.options.content_path.as_ref() {
        Some(content_path) => {
            debug_assert!(content_path.is_relative());
            basedir.join(content_path).parse_dot().unwrap().into_owned()
        }
        None => {
            assert!(config.recording.is_records_api_enabled());
            basedir.join(make_content_filename(record_id))
        }
    }
}

// content_path + ".log"
fn make_log_path_from_content_path(content_path: &Path) -> PathBuf {
    // TODO(refactor): use PathBuf::add_extension() when it's stabilized.
    let mut path = content_path.to_owned();
    path.as_mut_os_string().push(".log");
    path
}

async fn load_record(config: &Config, record_path: &Path) -> Result<(Record, Option<u64>), Error> {
    let data = tokio::fs::read(record_path).await?;
    parse_record(config, &data)
}

fn parse_record(config: &Config, data: &[u8]) -> Result<(Record, Option<u64>), Error> {
    let record: Record = serde_json::from_slice(data)?;
    let content_path = make_content_path(config, &record).unwrap();
    let size = content_path
        .metadata()
        .ok()
        .filter(|metadata| metadata.is_file())
        .map(|metadata| metadata.len());
    Ok((record, size))
}

/// Loads all the records and collects what `f` returns.
///
/// The whole scan runs on a blocking thread.  Reading the files one by one with `tokio::fs` costs a
/// round trip between threads for each file, which dominates the time when there are many records.
async fn scan_records<T, F>(config: &Arc<Config>, mut f: F) -> Result<Vec<T>, Error>
where
    T: Send + 'static,
    F: FnMut(&Path, Result<(Record, Option<u64>), Error>) -> Option<T> + Send + 'static,
{
    let config = config.clone();
    let task = tokio::task::spawn_blocking(move || {
        let records_dir = config.recording.records_dir.as_ref().unwrap();
        glob_records(records_dir)
            .filter_map(|record_path| {
                let result = std::fs::read(&record_path)
                    .map_err(Error::from)
                    .and_then(|data| parse_record(&config, &data));
                f(&record_path, result)
            })
            .collect()
    });
    task.await.map_err(|err| std::io::Error::other(err).into())
}

fn glob_records(records_dir: &Path) -> impl Iterator<Item = PathBuf> {
    let record_pattern = format!("{}/*.record.json", records_dir.to_str().unwrap());
    glob::glob(&record_pattern)
        .unwrap()
        .filter_map(|record_path| match record_path {
            Ok(record_path) if record_path.is_file() => {
                Some(record_path)
            }
            Ok(record_path) => {
                tracing::warn!(?record_path, "Not a regular file, skip");
                None
            }
            Err(err) => {
                tracing::warn!(record_path = ?err.path(), err = ?err.error(), "Not accessible, skip");
                None
            }
        })
}
