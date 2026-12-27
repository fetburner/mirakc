use super::content_source::ProgressWriter;
use super::content_source::content_stream;
use super::content_source::write_content;
use super::*;
use crate::epg::stub::EpgStub;
use crate::onair::stub::OnairProgramManagerStub;
use crate::tuner::stub::TunerManagerStub;
use assert_matches::assert_matches;
use indexmap::indexmap;
use maplit::hashset;
use rusqlite::OptionalExtension;
use sha2::Digest;
use sha2::Sha256;
use tempfile::TempDir;
use test_log::test;
use tokio::io::AsyncReadExt;
use tokio::sync::Notify;

const RECORDING_DIR: &str = "recording";
const RECORDS_DIR: &str = ".records";

#[test]
fn test_record_id() {
    assert_eq!(
        RecordId::new(0, 0).value(),
        "00000000000000000000000000000000"
    );
}

#[test]
fn deserialize_legacy_failed_reason_field() {
    let json = r#"[
        {
            "state": "failed",
            "program": {
                "id": 1,
                "start_at": 0,
                "end_at": 1,
                "duration": 0,
                "scrambled": false,
                "name": "",
                "audios": {}
            },
            "service": {
                "id": 1,
                "type": 1,
                "name": "",
                "channel": {
                    "name": "test",
                    "type": "BS",
                    "channel": "1",
                    "services": [],
                    "excluded_services": []
                }
            },
            "options": {},
            "failed_reason": {
                "type": "schedule-expired"
            }
        }
    ]"#;

    let schedules: Vec<RecordingSchedule> = serde_json::from_str(json).unwrap();
    assert!(matches!(
        schedules[0].failure_reason,
        Some(RecordingFailureReason::ScheduleExpired)
    ));
}

#[test(tokio::test)]
async fn test_save_and_load() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut manager = recording_manager!(config.clone());

    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!((0, 1, 1), now, "1h"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    let schedule = recording_schedule!(
        RecordingScheduleState::Tracking,
        program!((0, 1, 2), now, "1h"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("2.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    let schedule = recording_schedule!(
        RecordingScheduleState::Recording,
        program!((0, 1, 3), now - Duration::try_hours(1).unwrap(), "2h"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("3.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    let num_schedules = manager.schedules.len();

    assert_matches!(manager.save().await, Ok(()));
    assert!(make_database_path(&config).unwrap().is_file());

    let mut manager = recording_manager!(config.clone());
    manager.load_schedules().await;
    assert_eq!(manager.schedules.len(), num_schedules);
    assert!(manager.schedules.contains_key(&(0, 1, 1).into()));
    assert!(manager.schedules.contains_key(&(0, 1, 2).into()));
    assert!(manager.schedules.contains_key(&(0, 1, 3).into()));
}

#[test(tokio::test)]
async fn test_requests_fail_if_schedules_cannot_be_saved() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());
    let schedule = |eid: u16, state, tags: HashSet<String>| {
        recording_schedule!(
            state,
            program!((0, 1, eid), now + Duration::try_hours(1).unwrap(), "1h"),
            service!((0, 1), "sv", channel_gr!("ch", "ch")),
            recording_options!(format!("{eid}.m2ts"), 0),
            tags
        )
    };
    let tagged = || hashset!["tag".to_string()];

    let mut manager = recording_manager!(config.clone());
    manager
        .add_schedule(schedule(1, RecordingScheduleState::Tracking, tagged()))
        .unwrap();
    manager
        .add_schedule(schedule(2, RecordingScheduleState::Scheduled, tagged()))
        .unwrap();
    manager
        .history
        .push(schedule(3, RecordingScheduleState::Finished, hashset![]));
    manager.save().await.unwrap();
    let saved = dump_database(&config);

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;
        let new_schedule = || schedule(4, RecordingScheduleState::Scheduled, hashset![]);
        let program_id = ProgramId::from((0, 1, 1));

        break_database(&config);

        let result = manager
            .call(AddRecordingSchedule {
                schedule: new_schedule(),
            })
            .await;
        assert_matches!(result, Ok(Err(Error::SaveFailed(_))));

        let result = manager
            .call(StartRecording {
                schedule: new_schedule(),
            })
            .await;
        assert_matches!(result, Ok(Err(Error::SaveFailed(_))));
        let recorders = manager.call(QueryRecordingRecorders).await.unwrap();
        assert!(recorders.is_empty());

        let result = manager.call(RemoveRecordingSchedule { program_id }).await;
        assert_matches!(result, Ok(Err(Error::SaveFailed(_))));

        for target in [RemovalTarget::Tag("tag".to_string()), RemovalTarget::All] {
            let result = manager.call(RemoveRecordingSchedules { target }).await;
            assert_matches!(result, Ok(Err(Error::SaveFailed(_))));
        }

        let result = manager.call(DeleteRecordingHistory).await;
        assert_matches!(result, Ok(Err(Error::SaveFailed(_))));

        // Nothing has changed.
        let schedules = manager
            .call(QueryRecordingSchedules)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(schedules.len(), 2);
        let history = manager.call(QueryRecordingHistory).await.unwrap().unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(dump_database(&config), saved);

        repair_database(&config);

        // The same requests succeed.
        let result = manager
            .call(AddRecordingSchedule {
                schedule: new_schedule(),
            })
            .await;
        assert_matches!(result, Ok(Ok(_)));
        let result = manager.call(RemoveRecordingSchedule { program_id }).await;
        assert_matches!(result, Ok(Ok(_)));
        let result = manager.call(DeleteRecordingHistory).await;
        assert_matches!(result, Ok(Ok(())));

        let mut manager = recording_manager!(config.clone());
        manager.load_schedules().await;
        assert_eq!(manager.schedules.len(), 2);
        assert!(manager.schedules.contains_key(&(0, 1, 2).into()));
        assert!(manager.schedules.contains_key(&(0, 1, 4).into()));
        assert!(manager.query_history(Jst::now()).await.unwrap().is_empty());
    }
}

#[test(tokio::test(start_paused = true))]
async fn test_retry_to_save_schedules() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut manager = recording_manager!(config.clone());
    manager
        .add_schedule(recording_schedule!(
            RecordingScheduleState::Waiting,
            program!((0, 1, 1), now + Duration::try_hours(1).unwrap(), "1h"),
            service!((0, 1), "sv", channel_gr!("ch", "ch")),
            recording_options!("1.m2ts", 0)
        ))
        .unwrap();
    manager.save().await.unwrap();
    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;

        break_database(&config);
        manager
            .emit(TunerAvailable {
                index: 0,
                channel_types: vec![ChannelType::GR],
            })
            .await;
        let schedules = manager
            .call(QueryRecordingSchedules)
            .await
            .unwrap()
            .unwrap();
        // What has been saved is listed, not the change which is being retried.
        assert_eq!(schedules[0].state, RecordingScheduleState::Waiting);
        assert_eq!(saved_state(&config).await, RecordingScheduleState::Waiting);

        repair_database(&config);
        tokio::time::sleep(std::time::Duration::from_secs(SAVE_RETRY_SECS + 1)).await;
        // Wait for the retry to be handled.
        let _ = manager.call(QueryRecordingSchedules).await.unwrap();
        assert_eq!(
            saved_state(&config).await,
            RecordingScheduleState::Scheduled
        );
    }
}

async fn saved_state(config: &Arc<Config>) -> RecordingScheduleState {
    let mut manager = recording_manager!(config.clone());
    manager.load_schedules().await;
    manager.schedules[&(0, 1, 1).into()].state
}

const WRITES: [(&str, &str); 9] = [
    ("schedules", "INSERT"),
    ("schedules", "UPDATE"),
    ("schedules", "DELETE"),
    ("history", "INSERT"),
    ("history", "UPDATE"),
    ("history", "DELETE"),
    ("records", "INSERT"),
    ("records", "UPDATE"),
    ("records", "DELETE"),
];

fn connect_database(config: &Config) -> rusqlite::Connection {
    let conn = rusqlite::Connection::open(make_database_path(config).unwrap()).unwrap();
    conn.busy_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    conn
}

/// Runs `action` whenever a row of schedules or history is written, until
/// `repair_database()` is called.
fn add_triggers(config: &Config, action: &str) {
    let conn = connect_database(config);
    for (table, operation) in WRITES {
        conn.execute_batch(&format!(
            "CREATE TRIGGER test_{table}_{operation} BEFORE {operation} ON {table} \
             BEGIN {action}; END"
        ))
        .unwrap();
    }
}

/// Makes saving of schedules fail until `repair_database()` is called.
fn break_database(config: &Config) {
    add_triggers(config, "SELECT RAISE(ABORT, 'broken')");
}

fn repair_database(config: &Config) {
    let conn = connect_database(config);
    for (table, operation) in WRITES {
        conn.execute_batch(&format!("DROP TRIGGER test_{table}_{operation}"))
            .unwrap();
    }
}

/// Makes saving of records fail until `repair_records()` is called.
fn break_records(config: &Config) {
    // Creates the tables if they don't exist yet.
    crate::sqlite::Database::open(&make_database_path(config).unwrap(), &config.sqlite).unwrap();
    let conn = connect_database(config);
    for operation in ["INSERT", "UPDATE"] {
        conn.execute_batch(&format!(
            "CREATE TRIGGER break_records_{operation} BEFORE {operation} ON records \
             BEGIN SELECT RAISE(ABORT, 'broken'); END"
        ))
        .unwrap();
    }
}

fn repair_records(config: &Config) {
    let conn = connect_database(config);
    for operation in ["INSERT", "UPDATE"] {
        conn.execute_batch(&format!("DROP TRIGGER break_records_{operation}"))
            .unwrap();
    }
}

async fn insert_record(config: &Arc<Config>, record: &Record) {
    let mut manager = recording_manager!(config.clone());
    manager.save_record(record.clone());
    manager.save().await.unwrap();
}

/// Inserts a record whose data cannot be parsed.
async fn insert_broken_record(config: &Arc<Config>, id: &str) {
    insert_record(config, &record!(finished: id)).await;
    connect_database(config)
        .execute("UPDATE records SET data = '{' WHERE id = ?1", [id])
        .unwrap();
}

fn saved_record(config: &Config, id: &str) -> Option<Record> {
    connect_database(config)
        .query_row("SELECT data FROM records WHERE id = ?1", [id], |row| {
            row.get::<_, String>(0)
        })
        .optional()
        .unwrap()
        .map(|data| serde_json::from_str(&data).unwrap())
}

/// The record of a program, which must be the only one.
fn record_of(config: &Config, program_id: ProgramId) -> Record {
    let data: String = connect_database(config)
        .query_row(
            "SELECT data FROM records WHERE program_id = ?1",
            [program_id.value() as i64],
            |row| row.get(0),
        )
        .unwrap();
    serde_json::from_str(&data).unwrap()
}

fn dump_database(config: &Config) -> Vec<String> {
    connect_database(config)
        .prepare("SELECT data FROM schedules UNION ALL SELECT data FROM history ORDER BY data")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}

#[test(tokio::test)]
async fn test_schedules_and_history_are_restored_after_restart() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());
    let schedule = |eid: u16, state| {
        recording_schedule!(
            state,
            program!((0, 1, eid), now + Duration::try_hours(1).unwrap(), "1h"),
            service!((0, 1), "sv", channel_gr!("ch", "ch")),
            recording_options!(format!("{eid}.m2ts"), 1),
            hashset!["a".to_string(), "b".to_string()]
        )
    };

    let mut manager = recording_manager!(config.clone());
    for (eid, state) in [
        (1, RecordingScheduleState::Scheduled),
        (2, RecordingScheduleState::Tracking),
        (3, RecordingScheduleState::Waiting),
        (4, RecordingScheduleState::Rescheduling),
        (5, RecordingScheduleState::Recording),
    ] {
        manager.add_schedule(schedule(eid, state)).unwrap();
    }
    // A program can appear more than once in the history.
    let mut failed = schedule(6, RecordingScheduleState::Failed);
    failed.failure_reason = Some(RecordingFailureReason::ScheduleExpired);
    manager.history.push(failed);
    manager
        .history
        .push(schedule(6, RecordingScheduleState::Finished));
    manager.save().await.unwrap();

    let json = |schedule: &RecordingSchedule| serde_json::to_value(schedule).unwrap();
    let mut restored = recording_manager!(config.clone());
    restored.load_schedules().await;
    assert_eq!(restored.schedules.len(), 5);
    for (program_id, schedule) in manager.schedules.iter() {
        let restored = &restored.schedules[program_id];
        assert_eq!(restored.state, schedule.state);
        assert_eq!(restored.tags, schedule.tags);
        assert_eq!(restored.options.priority, schedule.options.priority);
    }
    let restored_history = restored.query_history(now).await.unwrap();
    let saved_history = manager.query_history(now).await.unwrap();
    assert_eq!(
        restored_history.iter().map(|s| s.state).collect_vec(),
        [
            RecordingScheduleState::Failed,
            RecordingScheduleState::Finished,
        ]
    );
    // Only the order of the tags may differ.
    assert_eq!(
        json(&restored_history[0])["failureReason"],
        json(&saved_history[0])["failureReason"]
    );

    // Expired history entries are not listed.
    let max_retain = Duration::try_hours(MAX_HISTORY_RETAIN_HOURS).unwrap();
    let later = now + max_retain + Duration::try_hours(2).unwrap();
    assert!(restored.query_history(later).await.unwrap().is_empty());
    assert_eq!(restored.schedules.len(), 5);
}

#[test(tokio::test)]
async fn test_only_changed_rows_are_written() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());
    let schedule = |eid: u16| {
        recording_schedule!(
            RecordingScheduleState::Scheduled,
            program!((0, 1, eid), now + Duration::try_hours(1).unwrap(), "1h"),
            service!((0, 1), "sv", channel_gr!("ch", "ch")),
            recording_options!(format!("{eid}.m2ts"), 0),
            hashset!["a".to_string(), "b".to_string()]
        )
    };

    let mut manager = recording_manager!(config.clone());
    for eid in 1..=100 {
        manager.add_schedule(schedule(eid)).unwrap();
    }
    manager.save().await.unwrap();

    connect_database(&config)
        .execute_batch("CREATE TABLE writes (id INTEGER PRIMARY KEY)")
        .unwrap();
    add_triggers(&config, "INSERT INTO writes (id) VALUES (NULL)");
    let count_writes = || -> i64 {
        let conn = connect_database(&config);
        let count = conn
            .query_row("SELECT count(*) FROM writes", [], |row| row.get(0))
            .unwrap();
        conn.execute("DELETE FROM writes", []).unwrap();
        count
    };

    // Nothing has changed.
    manager.save().await.unwrap();
    assert_eq!(count_writes(), 0);

    // Accessed for a change, but not changed.
    let program_id = ProgramId::from((0, 1, 1));
    manager.schedules.get_mut(&program_id).unwrap();
    manager.save().await.unwrap();
    // The UPDATE trigger does not fire for a row excluded by the `WHERE` clause, but the INSERT
    // trigger fires before the conflict is found.
    assert_eq!(count_writes(), 1);

    manager.schedules.get_mut(&program_id).unwrap().state = RecordingScheduleState::Waiting;
    manager.save().await.unwrap();
    // The INSERT and UPDATE triggers for the same row.
    assert_eq!(count_writes(), 2);

    manager.schedules.remove(&program_id);
    manager.save().await.unwrap();
    assert_eq!(count_writes(), 1);

    let mut done = schedule(101);
    done.state = RecordingScheduleState::Finished;
    manager.history.push(done);
    manager.save().await.unwrap();
    assert_eq!(count_writes(), 1);
}

#[test(tokio::test)]
async fn test_history_is_listed_while_it_cannot_be_saved() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut manager = recording_manager!(config.clone());
    manager.load_schedules().await;
    manager.history.push(recording_schedule!(
        RecordingScheduleState::Finished,
        program!((0, 1, 1), now, "1h"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0)
    ));
    break_database(&config);
    assert!(manager.save().await.is_err());
    assert_eq!(manager.query_history(now).await.unwrap().len(), 1);

    repair_database(&config);
    manager.save().await.unwrap();
    assert_eq!(manager.query_history(now).await.unwrap().len(), 1);
}

#[test(tokio::test)]
async fn test_requests_fail_if_database_cannot_be_opened() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());
    let path = make_database_path(&config).unwrap();
    std::fs::write(&path, b"this is not a database, but a broken file").unwrap();

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;
        let result = manager
            .call(AddRecordingSchedule {
                schedule: recording_schedule!(
                    RecordingScheduleState::Scheduled,
                    program!((0, 1, 1), now + Duration::try_hours(1).unwrap(), "1h"),
                    service!((0, 1), "sv", channel_gr!("ch", "ch")),
                    recording_options!("1.m2ts", 0)
                ),
            })
            .await;
        assert_matches!(result, Ok(Err(Error::SaveFailed(_))));
        let result = manager.call(QueryRecordingSchedules).await;
        assert_matches!(result, Ok(Err(_)));
        // A history which cannot be read is not an empty history.
        let result = manager.call(QueryRecordingHistory).await;
        assert_matches!(result, Ok(Err(_)));
    }

    // It's left as it is.
    assert_eq!(
        std::fs::read(&path).unwrap(),
        b"this is not a database, but a broken file"
    );
}

#[test(tokio::test)]
async fn test_recover_interrupted_recordings() {
    let now = Jst::now();
    let start_time = now - Duration::try_minutes(10).unwrap();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());
    let basedir = config.recording.basedir.clone().unwrap();

    // What the previous process left.  Program 1 was being recorded.  The recording of program 2
    // had finished and that of program 3 had needed rescheduling, but the schedules had not been
    // saved.  Program 4 has no record.
    let mut manager = recording_manager!(config.clone());
    for eid in 1..=4 {
        manager
            .add_schedule(recording_schedule!(
                RecordingScheduleState::Recording,
                program!((0, 1, eid), start_time, "1h"),
                service!((0, 1), "sv", channel_gr!("ch", "ch")),
                recording_options!(format!("{eid}.m2ts"), 0)
            ))
            .unwrap();
    }
    manager.save().await.unwrap();

    std::fs::write(basedir.join("1.m2ts"), b"0123456789").unwrap();
    // Only the latest record of a program tells what happened to its schedule.
    let earlier = start_time - Duration::try_hours(1).unwrap();
    let needs_rescheduling = RecordingStatus::Failed {
        reason: RecordingFailureReason::NeedRescheduling,
    };
    for (eid, id, status, start_time) in [
        (1, "1", RecordingStatus::Recording, start_time),
        (2, "2-earlier", RecordingStatus::Recording, earlier),
        (2, "2", RecordingStatus::Finished, start_time),
        (3, "3", needs_rescheduling, start_time),
    ] {
        let mut record = record!(id, status, start_time, Option::<DateTime<Jst>>::None);
        record.program = program!((0, 1, eid), start_time, "1h");
        insert_record(&config, &record).await;
    }

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;

        let schedules = manager
            .call(QueryRecordingSchedules)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(schedules.len(), 1);
        assert_eq!(schedules[0].program.id, (0, 1, 3).into());
        assert_eq!(schedules[0].state, RecordingScheduleState::Rescheduling);

        let history = manager.call(QueryRecordingHistory).await.unwrap().unwrap();
        let state_of = |eid: u16| {
            let program_id = ProgramId::from((0, 1, eid));
            let schedule = history.iter().find(|s| s.program.id == program_id);
            let schedule = schedule.unwrap();
            (schedule.state, schedule.failure_reason.clone())
        };
        assert_matches!(
            state_of(1),
            (
                RecordingScheduleState::Failed,
                Some(RecordingFailureReason::Interrupted)
            )
        );
        assert_matches!(state_of(2), (RecordingScheduleState::Finished, None));
        assert_matches!(
            state_of(4),
            (
                RecordingScheduleState::Failed,
                Some(RecordingFailureReason::Interrupted)
            )
        );
    }

    let saved_record = |id: &str| saved_record(&config, id).unwrap();
    for id in ["1", "2-earlier"] {
        assert_matches!(
            saved_record(id).recording_status,
            RecordingStatus::Failed {
                reason: RecordingFailureReason::Interrupted
            }
        );
    }
    assert!(saved_record("1").recording_end_time.is_some());
    assert!(saved_record("1").recording_duration.is_some());
    // No content file.
    assert!(saved_record("2-earlier").recording_end_time.is_none());
    assert_matches!(
        saved_record("2").recording_status,
        RecordingStatus::Finished
    );

    // The schedules have been saved.
    let mut manager = recording_manager!(config.clone());
    manager.load_schedules().await;
    assert_eq!(manager.schedules.len(), 1);
    assert_eq!(manager.query_history(Jst::now()).await.unwrap().len(), 3);
}

// A record is left as `recording` if it cannot be saved.
#[test(tokio::test)]
async fn test_remove_recording_record_without_recorder() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let record = record!(recording: "1");
    insert_record(&config, &record).await;

    let mut manager = recording_manager!(config.clone());
    let result = manager.remove_record(&record.id, false).await;
    assert_matches!(result, Ok((true, false)));
    assert!(saved_record(&config, "1").is_none());
}

type TestManager = RecordingManager<TunerManagerStub, EpgStub, OnairProgramManagerStub>;

// Events sent by the manager, in order.
async fn observe_events(
    manager: &Address<TestManager>,
) -> tokio::sync::mpsc::UnboundedReceiver<String> {
    let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();
    let observe = || {
        let sender = sender.clone();
        move |event: String| sender.send(event).unwrap_or(())
    };

    let mut started = MockRecordingStartedValidator::new();
    let send = observe();
    started
        .expect_emit()
        .returning(move |_| send("started".to_string()));
    let mut stopped = MockRecordingStoppedValidator::new();
    let send = observe();
    stopped
        .expect_emit()
        .returning(move |_| send("stopped".to_string()));
    let mut failed = MockRecordingFailedValidator::new();
    let send = observe();
    failed.expect_emit().returning(move |msg| {
        let reason = serde_json::to_value(&msg.reason).unwrap();
        send(format!("failed {}", reason["type"].as_str().unwrap()))
    });
    let mut saved = MockRecordSavedValidator::new();
    let send = observe();
    saved.expect_emit().returning(move |msg| {
        let status = match msg.recording_status {
            RecordingStatus::Recording => "recording",
            RecordingStatus::Finished => "finished",
            RecordingStatus::Canceled => "canceled",
            RecordingStatus::Failed { .. } => "failed",
        };
        send(format!("record-saved {status}"))
    });
    let mut broken = MockRecordBrokenValidator::new();
    let send = observe();
    broken
        .expect_emit()
        .returning(move |_| send("record-broken".to_string()));

    for msg in [
        RegisterEmitter::RecordingStarted(Emitter::new(started)),
        RegisterEmitter::RecordingStopped(Emitter::new(stopped)),
        RegisterEmitter::RecordingFailed(Emitter::new(failed)),
        RegisterEmitter::RecordSaved(Emitter::new(saved)),
        RegisterEmitter::RecordBroken(Emitter::new(broken)),
    ] {
        manager.call(msg).await.unwrap();
    }

    receiver
}

// A recording of this schedule lasts until it's stopped.
fn live_schedule(program_id: ProgramId) -> RecordingSchedule {
    recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!(program_id, Jst::now(), "1h"),
        service!((0, 1), "sv", channel_gr!("ch", "live")),
        recording_options!("1.m2ts", 0)
    )
}

#[test(tokio::test(start_paused = true))]
async fn test_events_are_sent_after_stopped_recording_is_saved() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());
    let program_id = ProgramId::from((0, 1, 1));

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;
        let mut events = observe_events(&manager).await;

        let schedule = live_schedule(program_id);
        let result = manager.call(StartRecording { schedule }).await;
        assert_matches!(result, Ok(Ok(())));
        assert_eq!(events.recv().await.unwrap(), "record-saved recording");
        assert_eq!(events.recv().await.unwrap(), "started");

        break_records(&config);

        let result = manager.call(StopRecording { program_id }).await;
        assert_matches!(result, Ok(Ok(())));
        assert_eq!(events.recv().await.unwrap(), "record-broken");

        // Neither the record nor the schedule has been saved.
        assert_matches!(
            record_of(&config, program_id).recording_status,
            RecordingStatus::Recording
        );
        assert_eq!(
            saved_state(&config).await,
            RecordingScheduleState::Recording
        );
        assert!(events.try_recv().is_err());

        repair_records(&config);
        assert_eq!(events.recv().await.unwrap(), "record-saved finished");
        assert_eq!(events.recv().await.unwrap(), "stopped");

        let schedules = manager
            .call(QueryRecordingSchedules)
            .await
            .unwrap()
            .unwrap();
        assert!(schedules.is_empty());
        let history = manager.call(QueryRecordingHistory).await.unwrap().unwrap();
        assert_eq!(history[0].state, RecordingScheduleState::Finished);
    }
}

#[test(tokio::test(start_paused = true))]
async fn test_scheduled_recording_continues_if_record_cannot_be_saved() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());
    break_records(&config);
    let program_id = ProgramId::from((0, 1, 1));

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;
        let mut events = observe_events(&manager).await;

        let schedule = live_schedule(program_id);
        let result = manager.call(AddRecordingSchedule { schedule }).await;
        assert_matches!(result, Ok(Ok(_)));
        assert_eq!(events.recv().await.unwrap(), "record-broken");
        let recorders = manager.call(QueryRecordingRecorders).await.unwrap();
        assert_eq!(recorders.len(), 1);
        assert!(events.try_recv().is_err());
        // The schedule doesn't go ahead of the record.
        assert_eq!(
            saved_state(&config).await,
            RecordingScheduleState::Scheduled
        );

        repair_records(&config);
        assert_eq!(events.recv().await.unwrap(), "record-saved recording");
        assert_eq!(events.recv().await.unwrap(), "started");

        let result = manager.call(StopRecording { program_id }).await;
        assert_matches!(result, Ok(Ok(())));
        assert_eq!(events.recv().await.unwrap(), "record-saved finished");
        assert_eq!(events.recv().await.unwrap(), "stopped");
    }
}

#[test(tokio::test(start_paused = true))]
async fn test_manual_start_fails_if_record_cannot_be_saved() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());
    break_records(&config);
    let program_id = ProgramId::from((0, 1, 1));

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;
        let mut events = observe_events(&manager).await;

        let schedule = live_schedule(program_id);
        let result = manager.call(StartRecording { schedule }).await;
        assert_matches!(result, Ok(Err(Error::SaveFailed(_))));

        // The recorder is removed when its pipeline stops.
        while !manager
            .call(QueryRecordingRecorders)
            .await
            .unwrap()
            .is_empty()
        {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        let schedules = manager
            .call(QueryRecordingSchedules)
            .await
            .unwrap()
            .unwrap();
        assert!(schedules.is_empty());
        let history = manager.call(QueryRecordingHistory).await.unwrap().unwrap();
        assert!(history.is_empty());
        assert!(dump_database(&config).is_empty());
        // Nothing is left to be broken.
        assert!(events.try_recv().is_err());
    }

    let mut manager = recording_manager!(config.clone());
    manager.load_schedules().await;
    assert!(manager.schedules.is_empty());
    assert!(manager.query_history(Jst::now()).await.unwrap().is_empty());
}

#[test(tokio::test(start_paused = true))]
async fn test_io_error_fails_recording() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());
    let program_id = ProgramId::from((0, 1, 1));

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;
        let mut events = observe_events(&manager).await;

        let schedule = live_schedule(program_id);
        let result = manager.call(StartRecording { schedule }).await;
        assert_matches!(result, Ok(Ok(())));
        assert_eq!(events.recv().await.unwrap(), "record-saved recording");
        assert_eq!(events.recv().await.unwrap(), "started");

        let reason = RecordingFailureReason::IoError {
            message: "broken".to_string(),
            os_error: None,
        };
        manager.emit(RecordingFailed { program_id, reason }).await;
        let _ = manager.call(QueryRecordingSchedules).await.unwrap();
        assert!(events.try_recv().is_err());

        let result = manager.call(StopRecording { program_id }).await;
        assert_matches!(result, Ok(Ok(())));
        assert_eq!(events.recv().await.unwrap(), "failed io-error");
        assert_eq!(events.recv().await.unwrap(), "record-saved failed");
        assert_eq!(events.recv().await.unwrap(), "stopped");

        let history = manager.call(QueryRecordingHistory).await.unwrap().unwrap();
        assert_matches!(
            history[0].failure_reason,
            Some(RecordingFailureReason::IoError { .. })
        );
    }
}

#[test]
fn test_rebuild_queue() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut manager = recording_manager!(config);

    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!((0, 1, 1), now + Duration::try_hours(1).unwrap()),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!((0, 1, 2), now),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("2.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    let schedule = recording_schedule!(
        RecordingScheduleState::Tracking,
        program!((0, 1, 3), now),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("3.m2ts", 1)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    let schedule = recording_schedule!(
        RecordingScheduleState::Recording,
        program!((0, 1, 4), now - Duration::try_minutes(30).unwrap()),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("4.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    let schedule = recording_schedule!(
        RecordingScheduleState::Waiting,
        program!((0, 1, 5), now - Duration::try_minutes(30).unwrap()),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("5.m2ts", 1)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    manager.rebuild_queue();
    assert_matches!(manager.queue.pop(), Some(item) => {
        assert_eq!(item.program_id, (0, 1, 3).into());
    });
    assert_matches!(manager.queue.pop(), Some(item) => {
        assert_eq!(item.program_id, (0, 1, 2).into());
    });
    assert_matches!(manager.queue.pop(), Some(item) => {
        assert_eq!(item.program_id, (0, 1, 1).into());
    });
    assert_matches!(manager.queue.pop(), None);
}

#[allow(clippy::get_first)]
#[test(tokio::test)]
async fn test_query_schedules() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut manager = recording_manager!(config);

    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!((0, 1, 1), now + Duration::try_hours(1).unwrap()),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!((0, 1, 2), now),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("2.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    let schedule = recording_schedule!(
        RecordingScheduleState::Tracking,
        program!((0, 1, 3), now),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("3.m2ts", 1)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    let schedule = recording_schedule!(
        RecordingScheduleState::Recording,
        program!((0, 1, 4), now - Duration::try_minutes(30).unwrap()),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("4.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    let schedule = recording_schedule!(
        RecordingScheduleState::Waiting,
        program!((0, 1, 5), now - Duration::try_minutes(10).unwrap()),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("5.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    assert_eq!(manager.schedules.len(), 5);

    manager.save().await.unwrap();
    let schedules = manager.query_schedules().await.unwrap();
    assert_eq!(schedules.len(), 5);
    assert_matches!(schedules.get(0), Some(schedule) => {
        assert_eq!(schedule.program.id, (0, 1, 4).into());
    });
    assert_matches!(schedules.get(1), Some(schedule) => {
        assert_eq!(schedule.program.id, (0, 1, 5).into());
    });
    assert_matches!(schedules.get(2), Some(schedule) => {
        assert_eq!(schedule.program.id, (0, 1, 3).into());
    });
    assert_matches!(schedules.get(3), Some(schedule) => {
        assert_eq!(schedule.program.id, (0, 1, 2).into());
    });
    assert_matches!(schedules.get(4), Some(schedule) => {
        assert_eq!(schedule.program.id, (0, 1, 1).into());
    });
}

#[test(tokio::test)]
async fn test_query_schedule() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut manager = recording_manager!(config);

    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!((0, 1, 1), now),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    manager.save().await.unwrap();
    assert_matches!(manager.query_schedule((0, 1, 1).into()).await, Ok(schedule) => {
        assert_eq!(schedule.program.id, (0, 1, 1).into());
    });
    assert_matches!(manager.query_schedule((0, 1, 2).into()).await, Err(err) => {
        assert_matches!(err, Error::ScheduleNotFound);
    });
}

#[test]
fn test_add_schedule() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut manager = recording_manager!(config);

    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!((0, 1, 1), now, "1h"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));
    assert_eq!(manager.schedules.len(), 1);

    // Schedule already exists.
    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!((0, 1, 1), now, "1h"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Err(Error::AlreadyExists));
    assert_eq!(manager.schedules.len(), 1);

    // Adding a schedule for an ended program is allowed.
    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!((0, 1, 2), now - Duration::try_hours(1).unwrap(), "3h"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("2.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));
    assert_eq!(manager.schedules.len(), 2);

    // Adding a schedule for a program already started is allowed.
    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!((0, 1, 3), now - Duration::try_hours(1).unwrap(), "30m"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("3.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));
    assert_eq!(manager.schedules.len(), 3);
}

#[test]
fn test_remove_schedules() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut manager = recording_manager!(config);

    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!(
            (0, 1, 1),
            now + Duration::try_seconds(PREP_SECS + 1).unwrap(),
            "1h"
        ),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0),
        hashset!["tag1".to_string()]
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!(
            (0, 1, 2),
            now + Duration::try_seconds(PREP_SECS + 1).unwrap(),
            "1h"
        ),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("2.m2ts", 0),
        hashset!["tag2".to_string()]
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    // Schedules which will start soon are always retained.
    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!(
            (0, 1, 3),
            now + Duration::try_seconds(PREP_SECS - 1).unwrap(),
            "1h"
        ),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("3.m2ts", 0),
        hashset!["tag1".to_string()]
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    // Schedules in "Tracking" are always retained.
    let schedule = recording_schedule!(
        RecordingScheduleState::Tracking,
        program!((0, 1, 4), now, "1h"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("4.m2ts", 0),
        hashset!["tag2".to_string()]
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    // Schedules in "Recording" are always retained.
    let schedule = recording_schedule!(
        RecordingScheduleState::Recording,
        program!((0, 1, 5), now, "1h"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("5.m2ts", 0),
        hashset!["tag2".to_string()]
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    // Schedules in "Rescheduling" are always removed.
    let schedule = recording_schedule!(
        RecordingScheduleState::Rescheduling,
        program!((0, 1, 6), now, "1h"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("6.m2ts", 0),
        hashset!["tag2".to_string()]
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));
    assert_eq!(manager.schedules.len(), 6);

    // Schedules in "Waiting" are always retained.
    let schedule = recording_schedule!(
        RecordingScheduleState::Waiting,
        program!((0, 1, 7), now, "1h"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("7.m2ts", 0),
        hashset!["tag2".to_string()]
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    manager.remove_schedules(RemovalTarget::Tag("tag2".to_string()), now);
    assert_eq!(manager.schedules.len(), 5);
    assert!(manager.schedules.contains_key(&(0, 1, 1).into()));
    assert!(manager.schedules.contains_key(&(0, 1, 3).into()));
    assert!(manager.schedules.contains_key(&(0, 1, 4).into()));
    assert!(manager.schedules.contains_key(&(0, 1, 5).into()));
    assert!(manager.schedules.contains_key(&(0, 1, 7).into()));

    manager.remove_schedules(RemovalTarget::All, now);
    assert!(manager.schedules.is_empty());
}

#[test(tokio::test)]
async fn test_start_recording() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let program_id = ProgramId::from((0, 1, 1));
    let content_filename = "1.m2ts";
    let log_filename = "1.m2ts.log";

    let notify = Arc::new(Notify::new());
    let notify2 = notify.clone();

    let mut seq = mockall::Sequence::new();
    let mut record_saved = MockRecordSavedValidator::new();
    let mut content_sha256_calculated = MockContentSha256CalculatedValidator::new();

    record_saved
        .expect_emit()
        .withf(move |msg| {
            let program_id_part = format!("{:08X}", program_id.value());
            msg.record_id.value().ends_with(&program_id_part)
                && matches!(msg.recording_status, RecordingStatus::Recording)
        })
        .returning(|_| ())
        .once()
        .in_sequence(&mut seq);

    record_saved
        .expect_emit()
        .withf(move |msg| {
            let program_id_part = format!("{:08X}", program_id.value());
            msg.record_id.value().ends_with(&program_id_part)
                && matches!(msg.recording_status, RecordingStatus::Finished)
        })
        .returning(|_| ())
        .once()
        .in_sequence(&mut seq);

    content_sha256_calculated
        .expect_emit()
        .withf(move |msg| {
            let program_id_part = format!("{:08X}", program_id.value());
            msg.record_id.value().ends_with(&program_id_part)
        })
        .returning(|_| ())
        .once()
        .in_sequence(&mut seq);

    record_saved
        .expect_emit()
        .withf(move |msg| {
            let program_id_part = format!("{:08X}", program_id.value());
            msg.record_id.value().ends_with(&program_id_part)
                && matches!(msg.recording_status, RecordingStatus::Finished)
        })
        .returning(move |_| notify2.notify_one())
        .once()
        .in_sequence(&mut seq);

    // The "live" stream stays open until the record has been checked.  Otherwise the
    // recording may finish before the check.
    let tuner = TunerManagerStub::default();

    let system = System::new();
    {
        let manager = system
            .spawn_actor(recording_manager!(
                config.clone(),
                tuner.clone(),
                EpgStub,
                OnairProgramManagerStub
            ))
            .await;

        let result = manager
            .call(RegisterEmitter::RecordSaved(Emitter::new(record_saved)))
            .await;
        assert_matches!(result, Ok(_));

        let result = manager
            .call(RegisterEmitter::ContentSha256Calculated(Emitter::new(
                content_sha256_calculated,
            )))
            .await;
        assert_matches!(result, Ok(_));

        let result = manager
            .call(StartRecording {
                schedule: recording_schedule!(
                    RecordingScheduleState::Scheduled,
                    program!(program_id, now, "1h"),
                    service!((0, 1), "sv", channel_gr!("ch", "live")),
                    recording_options!(content_filename, 0)
                ),
            })
            .await;
        assert_matches!(result, Ok(Ok(())));

        let record = record_of(&config, program_id);
        assert_eq!(record.program.id, program_id);
        assert_matches!(record.recording_status, RecordingStatus::Recording);
        assert_eq!(record.content_path, Path::new("1.m2ts"));
        assert_eq!(record.content_type, "video/MP2T");
        assert!(record.content_sha256.is_none());

        // End the stream.
        tuner.fire(StopStreaming {
            id: Default::default(),
        });

        // End the stream.
        tuner.fire(StopStreaming {
            id: Default::default(),
        });

        // Waiting for the last RecordSaved.
        notify.notified().await;
    }
    system.shutdown().await;

    let content_path = temp_dir.path().join(RECORDING_DIR).join(content_filename);
    assert!(content_path.is_file());

    let log_path = temp_dir.path().join(RECORDING_DIR).join(log_filename);
    assert!(!log_path.exists());

    let record = record_of(&config, program_id);
    assert_eq!(record.program.id, program_id);
    // The recording stops when the system stops.
    assert_matches!(record.recording_status, RecordingStatus::Finished);
    assert_matches!(record.content_sha256.as_deref(), Some(sha256) => {
            let content_path = make_content_path(&config, &record).unwrap();
            let content = std::fs::read(content_path).unwrap();
            assert_eq!(sha256, sha256::format(Sha256::digest(content)));
    });
}

#[test(tokio::test)]
async fn test_start_recording_without_content_path() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let program_id = ProgramId::from((0, 1, 1));

    let notify = Arc::new(Notify::new());
    let notify2 = notify.clone();

    let mut seq = mockall::Sequence::new();
    let mut record_saved = MockRecordSavedValidator::new();
    let mut content_sha256_calculated = MockContentSha256CalculatedValidator::new();

    record_saved
        .expect_emit()
        .withf(move |msg| {
            let program_id_part = format!("{:08X}", program_id.value());
            msg.record_id.value().ends_with(&program_id_part)
                && matches!(msg.recording_status, RecordingStatus::Recording)
        })
        .returning(|_| ())
        .once()
        .in_sequence(&mut seq);

    record_saved
        .expect_emit()
        .withf(move |msg| {
            let program_id_part = format!("{:08X}", program_id.value());
            msg.record_id.value().ends_with(&program_id_part)
                && matches!(msg.recording_status, RecordingStatus::Finished)
        })
        .returning(|_| ())
        .once()
        .in_sequence(&mut seq);

    content_sha256_calculated
        .expect_emit()
        .withf(move |msg| {
            let program_id_part = format!("{:08X}", program_id.value());
            msg.record_id.value().ends_with(&program_id_part)
        })
        .returning(|_| ())
        .once()
        .in_sequence(&mut seq);

    record_saved
        .expect_emit()
        .withf(move |msg| {
            let program_id_part = format!("{:08X}", program_id.value());
            msg.record_id.value().ends_with(&program_id_part)
                && matches!(msg.recording_status, RecordingStatus::Finished)
        })
        .returning(move |_| notify2.notify_one())
        .once()
        .in_sequence(&mut seq);

    // The "live" stream stays open until the record has been checked.  Otherwise the
    // recording may finish before the check.
    let tuner = TunerManagerStub::default();

    let system = System::new();
    {
        let manager = system
            .spawn_actor(recording_manager!(
                config.clone(),
                tuner.clone(),
                EpgStub,
                OnairProgramManagerStub
            ))
            .await;

        let result = manager
            .call(RegisterEmitter::RecordSaved(Emitter::new(record_saved)))
            .await;
        assert_matches!(result, Ok(_));

        let result = manager
            .call(RegisterEmitter::ContentSha256Calculated(Emitter::new(
                content_sha256_calculated,
            )))
            .await;
        assert_matches!(result, Ok(_));

        let result = manager
            .call(StartRecording {
                schedule: recording_schedule!(
                    RecordingScheduleState::Scheduled,
                    program!(program_id, now, "1h"),
                    service!((0, 1), "sv", channel_gr!("ch", "live")),
                    recording_options!(0)
                ),
            })
            .await;
        assert_matches!(result, Ok(Ok(())));

        let record = record_of(&config, program_id);
        assert_eq!(record.program.id, program_id);
        assert_matches!(record.recording_status, RecordingStatus::Recording);
        assert!(record.content_path.to_str().unwrap().ends_with(".content"));
        assert!(record.content_sha256.is_none());

        // End the stream.
        tuner.fire(StopStreaming {
            id: Default::default(),
        });

        // End the stream.
        tuner.fire(StopStreaming {
            id: Default::default(),
        });

        // Waiting for the last RecordSaved.
        notify.notified().await;
    }
    system.shutdown().await;

    let content_pattern = format!(
        "{}/{RECORDING_DIR}/*{:08X}.content",
        temp_dir.path().to_str().unwrap(),
        program_id.value()
    );
    assert_matches!(glob::glob(&content_pattern).unwrap().next(), Some(Ok(_)));

    let log_pattern = format!(
        "{}/{RECORDING_DIR}/*{:08X}.content.log",
        temp_dir.path().to_str().unwrap(),
        program_id.value()
    );
    assert_matches!(glob::glob(&log_pattern).unwrap().next(), None);

    let record = record_of(&config, program_id);
    assert_eq!(record.program.id, program_id);
    // The recording stops when the system stops.
    assert_matches!(record.recording_status, RecordingStatus::Finished);
    assert_matches!(record.content_sha256.as_deref(), Some(sha256) => {
            let content_path = make_content_path(&config, &record).unwrap();
            let content = std::fs::read(content_path).unwrap();
            assert_eq!(sha256, sha256::format(Sha256::digest(content)));
    });
}

#[test(tokio::test)]
async fn test_start_recording_tuner_unavailable() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let program_id = ProgramId::from((0, 1, 1));
    let content_filename = "1.m2ts";

    let notify = Arc::new(Notify::new());
    let notify2 = notify.clone();

    let mut seq = mockall::Sequence::new();
    let mut recording_started = MockRecordingStartedValidator::new();
    let mut recording_stopped = MockRecordingStoppedValidator::new();
    let mut recording_failed = MockRecordingFailedValidator::new();
    let mut record_saved = MockRecordSavedValidator::new();

    // A recording.failed event will be sent, but the recording schedule continues waiting for a
    // tuner to become available.
    recording_failed
        .expect_emit()
        .returning(|_| ())
        .once()
        .in_sequence(&mut seq);
    recording_started
        .expect_emit()
        .returning(|_| ())
        .once()
        .in_sequence(&mut seq);
    recording_stopped
        .expect_emit()
        .returning(|_| ())
        .once()
        .in_sequence(&mut seq);

    record_saved
        .expect_emit()
        .returning(move |_| notify2.notify_one());

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;

        let result = manager
            .call(RegisterEmitter::RecordingStarted(Emitter::new(
                recording_started,
            )))
            .await;
        assert_matches!(result, Ok(_));

        let result = manager
            .call(RegisterEmitter::RecordingStopped(Emitter::new(
                recording_stopped,
            )))
            .await;
        assert_matches!(result, Ok(_));

        let result = manager
            .call(RegisterEmitter::RecordingFailed(Emitter::new(
                recording_failed,
            )))
            .await;
        assert_matches!(result, Ok(_));

        let result = manager
            .call(RegisterEmitter::RecordSaved(Emitter::new(record_saved)))
            .await;
        assert_matches!(result, Ok(_));

        let result = manager
            .call(StartRecording {
                schedule: recording_schedule!(
                    RecordingScheduleState::Scheduled,
                    program!(program_id, now, "1h"),
                    service!((0, 1), "sv", channel_gr!("unavailable", "unavailable")),
                    recording_options!(content_filename, 0)
                ),
            })
            .await;
        assert_matches!(result, Ok(Ok(())));

        let result = manager.call(QueryRecordingSchedule { program_id }).await;
        assert_matches!(result, Ok(Ok(schedule)) => {
            assert_matches!(schedule.state, RecordingScheduleState::Waiting);
        });

        // NOTE: Use an epg::ServicesUpdated event in order to change the response from the tuner
        // stub.
        let service = service!((0, 1), "sv", channel_gr!("ch", "ch"));
        manager
            .emit(epg::ServicesUpdated {
                services: Arc::new(indexmap! {
                    service.id => service,
                }),
            })
            .await;

        manager
            .emit(TunerAvailable {
                index: 0,
                channel_types: vec![ChannelType::GR],
            })
            .await;

        notify.notified().await;
    }
    system.shutdown().await;
}

#[test(tokio::test)]
async fn test_stop_recording() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let program_id = ProgramId::from((0, 1, 1));
    let content_filename = "1.m2ts";

    let notify = Arc::new(Notify::new());
    let notify2 = notify.clone();

    let mut seq = mockall::Sequence::new();
    let mut stopped = MockRecordingStoppedValidator::new();
    let mut record_saved = MockRecordSavedValidator::new();
    let mut content_sha256_calculated = MockContentSha256CalculatedValidator::new();

    record_saved
        .expect_emit()
        .withf(move |msg| {
            let program_id_part = format!("{:08X}", program_id.value());
            msg.record_id.value().ends_with(&program_id_part)
                && matches!(msg.recording_status, RecordingStatus::Recording)
        })
        .returning(|_| ())
        .once()
        .in_sequence(&mut seq);

    record_saved
        .expect_emit()
        .withf(move |msg| {
            let program_id_part = format!("{:08X}", program_id.value());
            msg.record_id.value().ends_with(&program_id_part)
                && matches!(msg.recording_status, RecordingStatus::Finished)
        })
        .returning(|_| ())
        .once()
        .in_sequence(&mut seq);

    stopped
        .expect_emit()
        .returning(|_| ())
        .once()
        .in_sequence(&mut seq);

    content_sha256_calculated
        .expect_emit()
        .withf(move |msg| {
            let program_id_part = format!("{:08X}", program_id.value());
            msg.record_id.value().ends_with(&program_id_part)
        })
        .returning(|_| ())
        .once()
        .in_sequence(&mut seq);

    record_saved
        .expect_emit()
        .withf(move |msg| {
            let program_id_part = format!("{:08X}", program_id.value());
            msg.record_id.value().ends_with(&program_id_part)
                && matches!(msg.recording_status, RecordingStatus::Finished)
        })
        .returning(move |_| notify2.notify_one())
        .once()
        .in_sequence(&mut seq);

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;

        let result = manager
            .call(RegisterEmitter::RecordingStopped(Emitter::new(stopped)))
            .await;
        assert_matches!(result, Ok(_));

        let result = manager
            .call(RegisterEmitter::RecordSaved(Emitter::new(record_saved)))
            .await;
        assert_matches!(result, Ok(_));

        let result = manager
            .call(RegisterEmitter::ContentSha256Calculated(Emitter::new(
                content_sha256_calculated,
            )))
            .await;
        assert_matches!(result, Ok(_));

        let result = manager
            .call(StartRecording {
                schedule: recording_schedule!(
                    RecordingScheduleState::Scheduled,
                    program!(program_id, now, "1h"),
                    service!((0, 1), "sv", channel_gr!("ch", "live")),
                    recording_options!(content_filename, 0)
                ),
            })
            .await;
        assert_matches!(result, Ok(Ok(())));

        let result = manager.call(StopRecording { program_id }).await;
        assert_matches!(result, Ok(Ok(())));

        // Waiting for the last RecordSaved.
        notify.notified().await;

        let record = record_of(&config, program_id);
        assert_eq!(record.program.id, program_id);
        assert_matches!(record.recording_status, RecordingStatus::Finished);
        assert_matches!(record.content_sha256.as_deref(), Some(sha256) => {
                let content_path = make_content_path(&config, &record).unwrap();
                let content = std::fs::read(content_path).unwrap();
                assert_eq!(sha256, sha256::format(Sha256::digest(content)));
        });
    }
    system.shutdown().await;

    let content_path = temp_dir.path().join(RECORDING_DIR).join(content_filename);
    assert!(content_path.is_file());
}

#[test(tokio::test)]
async fn test_maintain_schedules() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let max_delay = Duration::try_hours(MAX_DELAY_HOURS).unwrap();

    // recording
    let mut manager = recording_manager!(config.clone());
    let schedule = recording_schedule!(
        RecordingScheduleState::Recording,
        program!((0, 1, 1), now, "1h"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));
    let changed = manager.maintain_schedules(now + max_delay).await;
    manager.emit_pending_events().await;
    assert!(!changed);
    assert_eq!(manager.schedules.len(), 1);
    assert_eq!(manager.query_history(Jst::now()).await.unwrap().len(), 0);
    manager.schedules.take_all();

    // won't be changed
    let states = [
        RecordingScheduleState::Scheduled,
        RecordingScheduleState::Tracking,
        RecordingScheduleState::Waiting,
        RecordingScheduleState::Rescheduling,
    ];
    for state in states {
        let mut manager = recording_manager!(config.clone());
        let mut failed = MockRecordingFailedValidator::new();
        failed.expect_emit().never();
        manager.recording_failed.register(Emitter::new(failed));
        let schedule = recording_schedule!(
            state,
            program!((0, 1, 1), now, "2h"),
            service!((0, 1), "sv", channel_gr!("ch", "ch")),
            recording_options!("1.m2ts", 0)
        );
        let program_id = schedule.program.id;
        let result = manager.add_schedule(schedule);
        assert_matches!(result, Ok(()));
        let changed = manager
            .maintain_schedules(now + Duration::try_hours(1).unwrap())
            .await;
        manager.emit_pending_events().await;
        assert!(!changed);
        assert_eq!(manager.schedules.len(), 1);
        assert_matches!(manager.schedules.get(&program_id), Some(schedule) => {
            assert_eq!(schedule.state, state);
            assert_matches!(schedule.failure_reason, None);
        });
        assert_eq!(manager.query_history(Jst::now()).await.unwrap().len(), 0);
    }

    // RecordingFailureReason::ProgramEnded
    let states = [
        RecordingScheduleState::Scheduled,
        RecordingScheduleState::Tracking,
        RecordingScheduleState::Waiting,
    ];
    for state in states {
        let mut manager = recording_manager!(config.clone());
        let mut failed = MockRecordingFailedValidator::new();
        failed
            .expect_emit()
            .returning(|msg| {
                assert_eq!(msg.program_id, (0, 1, 1).into());
                assert_matches!(msg.reason, RecordingFailureReason::ProgramEnded);
            })
            .once();
        manager.recording_failed.register(Emitter::new(failed));
        let mut schedule = recording_schedule!(
            state,
            program!((0, 1, 1), now, "1h"),
            service!((0, 1), "sv", channel_gr!("ch", "ch")),
            recording_options!("1.m2ts", 0)
        );
        if state == RecordingScheduleState::Waiting {
            schedule.failure_reason = Some(RecordingFailureReason::StartRecordingFailed {
                message: "".to_string(),
            })
        }
        let result = manager.add_schedule(schedule);
        assert_matches!(result, Ok(()));
        let changed = manager
            .maintain_schedules(now + Duration::try_hours(1).unwrap())
            .await;
        manager.emit_pending_events().await;
        assert!(changed);
        if state == RecordingScheduleState::Waiting {
            assert_eq!(manager.schedules.len(), 0);
            assert_eq!(manager.query_history(Jst::now()).await.unwrap().len(), 1);
            assert_matches!(manager.query_history(Jst::now()).await.unwrap().first(), Some(schedule) => {
                assert_matches!(schedule.state, RecordingScheduleState::Failed);
                assert_matches!(schedule.failure_reason, Some(RecordingFailureReason::StartRecordingFailed { .. }));
            });
        } else {
            assert_eq!(manager.schedules.len(), 1);
            assert_matches!(manager.schedules.values().next(), Some(schedule) => {
                assert_matches!(schedule.state, RecordingScheduleState::Rescheduling);
                assert_matches!(schedule.failure_reason, Some(RecordingFailureReason::ProgramEnded));
            });
            assert_eq!(manager.query_history(Jst::now()).await.unwrap().len(), 0);
        }
    }

    // RecordingFailureReason::ScheduleExpired
    let states = [
        RecordingScheduleState::Scheduled,
        RecordingScheduleState::Tracking,
        RecordingScheduleState::Waiting,
        RecordingScheduleState::Rescheduling,
    ];
    for state in states {
        let mut manager = recording_manager!(config.clone());
        let mut failed = MockRecordingFailedValidator::new();
        failed
            .expect_emit()
            .returning(|msg| {
                assert_eq!(msg.program_id, (0, 1, 1).into());
                assert_matches!(msg.reason, RecordingFailureReason::ScheduleExpired);
            })
            .once();
        manager.recording_failed.register(Emitter::new(failed));
        let schedule = recording_schedule!(
            state,
            program!((0, 1, 1), now, "1h"),
            service!((0, 1), "sv", channel_gr!("ch", "ch")),
            recording_options!("1.m2ts", 0)
        );
        let result = manager.add_schedule(schedule);
        assert_matches!(result, Ok(()));
        let changed = manager.maintain_schedules(now + max_delay).await;
        manager.emit_pending_events().await;
        assert!(changed);
        assert_eq!(manager.schedules.len(), 0);
        assert_eq!(manager.query_history(Jst::now()).await.unwrap().len(), 1);
        assert_matches!(manager.query_history(Jst::now()).await.unwrap().first(), Some(schedule) => {
            assert_matches!(schedule.state, RecordingScheduleState::Failed);
            assert_matches!(schedule.failure_reason, Some(RecordingFailureReason::ScheduleExpired));
        });
    }
}

#[test(tokio::test)]
async fn test_history_expiry() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let max_delay = Duration::try_hours(MAX_HISTORY_RETAIN_HOURS).unwrap();

    let mut manager = recording_manager!(config.clone());
    let schedule = |start_at| {
        recording_schedule!(
            RecordingScheduleState::Finished,
            program!((0, 1, 1), start_at, "1h"),
            service!((0, 1), "sv", channel_gr!("ch", "ch")),
            recording_options!("1.m2ts", 0)
        )
    };
    let count = |config: &Config| dump_database(config).len();

    // Listed before and after it's saved, until it expires.
    manager.history.push(schedule(now));
    assert_eq!(manager.query_history(now).await.unwrap().len(), 1);
    manager.save().await.unwrap();
    assert_eq!(manager.query_history(now).await.unwrap().len(), 1);
    assert!(
        manager
            .query_history(now + max_delay)
            .await
            .unwrap()
            .is_empty()
    );

    // An expired entry is removed when another one is added.
    manager
        .history
        .push(schedule(now - max_delay - Duration::try_hours(1).unwrap()));
    assert_eq!(manager.query_history(now).await.unwrap().len(), 1);
    manager.save().await.unwrap();
    assert_eq!(count(&config), 1);
}

#[test(tokio::test)]
async fn test_remove_record() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let program_id = ProgramId::from((0, 1, 1));
    let content_filename = "1.m2ts";

    let notify = Arc::new(Notify::new());
    let notify2 = notify.clone();

    let mut seq = mockall::Sequence::new();
    let mut stopped = MockRecordingStoppedValidator::new();
    let mut record_removed = MockRecordRemovedValidator::new();
    let mut content_removed = MockContentRemovedValidator::new();

    stopped
        .expect_emit()
        .returning(move |_| notify2.notify_one())
        .once()
        .in_sequence(&mut seq);

    content_removed
        .expect_emit()
        .withf(move |msg| {
            let program_id_part = format!("{:08X}", program_id.value());
            msg.record_id.value().ends_with(&program_id_part)
        })
        .returning(|_| ())
        .once()
        .in_sequence(&mut seq);

    record_removed
        .expect_emit()
        .withf(move |msg| {
            let program_id_part = format!("{:08X}", program_id.value());
            msg.record_id.value().ends_with(&program_id_part)
        })
        .returning(|_| ())
        .once()
        .in_sequence(&mut seq);

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;

        let result = manager
            .call(RegisterEmitter::RecordingStopped(Emitter::new(stopped)))
            .await;
        assert_matches!(result, Ok(_));

        let result = manager
            .call(RegisterEmitter::RecordRemoved(Emitter::new(record_removed)))
            .await;
        assert_matches!(result, Ok(_));

        let result = manager
            .call(RegisterEmitter::ContentRemoved(Emitter::new(
                content_removed,
            )))
            .await;
        assert_matches!(result, Ok(_));

        let result = manager
            .call(StartRecording {
                schedule: recording_schedule!(
                    RecordingScheduleState::Scheduled,
                    program!(program_id, now, "1h"),
                    service!((0, 1), "sv", channel_gr!("ch", "live")),
                    recording_options!(content_filename, 0)
                ),
            })
            .await;
        assert_matches!(result, Ok(Ok(())));

        let result = manager.call(StopRecording { program_id }).await;
        assert_matches!(result, Ok(Ok(())));

        notify.notified().await;

        let result = manager.call(QueryRecords).await;
        let id = assert_matches!(result, Ok(Ok(tuples)) => {
            assert_eq!(tuples.len(), 1);
            tuples[0].0.id.clone()
        });

        assert!(saved_record(&config, id.value()).is_some());

        let content_path = temp_dir.path().join(RECORDING_DIR).join(content_filename);
        assert!(content_path.exists());

        let msg = RemoveRecord {
            id: id.clone(),
            purge: true,
        };
        let result = manager.call(msg).await;
        assert_matches!(result, Ok(Ok((true, true))));

        assert!(saved_record(&config, id.value()).is_none());
        assert!(!content_path.exists());
    }
    system.shutdown().await;
}

#[test(tokio::test)]
async fn test_purge_keeps_record_if_content_cannot_be_removed() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());
    let content_path = config.recording.basedir.clone().unwrap().join("1.m2ts");

    let record = record!(finished: "1");
    insert_record(&config, &record).await;

    let mut manager = recording_manager!(config.clone());
    let mut removed = MockRecordRemovedValidator::new();
    removed.expect_emit().times(1).returning(|_| ());
    manager.record_removed.register(Emitter::new(removed));

    // `remove_file()` fails on a directory.
    std::fs::create_dir(&content_path).unwrap();

    let result = manager.remove_record(&record.id, true).await;
    assert_matches!(result, Ok((false, false)));
    assert!(saved_record(&config, "1").is_some());

    // The same request succeeds after the problem is gone.
    std::fs::remove_dir(&content_path).unwrap();
    std::fs::write(&content_path, b"content").unwrap();
    let result = manager.remove_record(&record.id, true).await;
    assert_matches!(result, Ok((true, true)));
    assert!(saved_record(&config, "1").is_none());
    assert!(!content_path.exists());
}

#[test(tokio::test)]
async fn test_record_is_kept_if_removal_cannot_be_saved() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let record = record!(finished: "1");
    insert_record(&config, &record).await;
    connect_database(&config)
        .execute_batch(
            "CREATE TRIGGER broken BEFORE DELETE ON records \
             BEGIN SELECT RAISE(ABORT, 'broken'); END",
        )
        .unwrap();

    let mut manager = recording_manager!(config.clone());
    let mut removed = MockRecordRemovedValidator::new();
    removed.expect_emit().never();
    manager.record_removed.register(Emitter::new(removed));

    let result = manager.remove_record(&record.id, false).await;
    assert_matches!(result, Ok((false, false)));
    assert!(saved_record(&config, "1").is_some());
}

#[test(tokio::test)]
async fn test_query_records_reflects_external_changes() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let record = record!(finished: "1");
    insert_record(&config, &record).await;
    insert_broken_record(&config, "2").await;
    let content_path = make_content_path(&config, &record).unwrap();
    assert!(file_util::save_data(b"0123456789", &content_path));

    let mut manager = recording_manager!(config.clone());
    let sizes = |records: Vec<(Record, Option<u64>)>| {
        records
            .into_iter()
            .map(|(record, size)| (record.id.value().to_string(), size))
            .collect::<Vec<_>>()
    };

    let records = manager.query_records().await.unwrap();
    assert_eq!(sizes(records), [("1".to_string(), Some(10))]);

    // Changes made to the content by others are seen by the next request.
    std::fs::write(&content_path, b"012").unwrap();
    let records = manager.query_records().await.unwrap();
    assert_eq!(sizes(records), [("1".to_string(), Some(3))]);

    std::fs::remove_file(&content_path).unwrap();
    let records = manager.query_records().await.unwrap();
    assert_eq!(sizes(records), [("1".to_string(), None)]);
}

#[test(tokio::test)]
async fn test_open_content() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let id = RecordId("1".to_string());
    let record = record!(finished: id.value());
    insert_record(&config, &record).await;

    let content_path = make_content_path(&config, &record).unwrap();
    assert!(file_util::save_data(b"0123456789", &content_path));

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;

        let result = manager.call(OpenContent::new(id.clone(), None)).await;
        let stream = match result {
            Ok(Ok(stream)) => stream,
            _ => panic!(),
        };

        let mut reader = tokio_util::io::StreamReader::new(stream);

        let mut buf = [0; 10];
        reader.read_exact(&mut buf).await.unwrap(); // EOF reaches.
        assert_eq!(&buf, b"0123456789");

        append(&content_path, b"abc").await;

        assert_matches!(reader.read_exact(&mut buf).await, Err(err) => {
            assert_matches!(err.kind(), std::io::ErrorKind::UnexpectedEof);
        });
    }
    system.shutdown().await;
}

#[test(tokio::test)]
async fn test_open_content_during_recording() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let started_at = Jst::now();
    let id = RecordId::from((started_at, ProgramId::from((0, 1, 2))));
    let record = record!(recording: id.value());
    insert_record(&config, &record).await;

    let content_path = make_content_path(&config, &record).unwrap();
    tokio::fs::write(&content_path, b"0123456789")
        .await
        .unwrap();

    let mut manager = recording_manager!(config.clone());
    let (progress_tx, progress) = watch::channel(false);
    let mut recorder = recorder!(started_at, pipeline!["true"]);
    recorder.progress = progress;
    manager.recorders.insert(record.program.id, recorder);

    let stream = manager.open_content(&id, None).await.unwrap();
    let mut reader = tokio_util::io::StreamReader::new(stream);

    let mut buf = [0; 10];
    timeout(reader.read_exact(&mut buf)).await.unwrap(); // EOF reaches.
    assert_eq!(&buf, b"0123456789");

    append(&content_path, b"abc").await;
    progress_tx.send_replace(false);

    let mut buf = [0; 3];
    timeout(reader.read_exact(&mut buf)).await.unwrap(); // EOF reaches again.
    assert_eq!(&buf, b"abc");

    append(&content_path, b"def").await;
    progress_tx.send_replace(true);

    // The remaining data is sent and then the stream ends.
    let mut content = String::new();
    assert_matches!(timeout(reader.read_to_string(&mut content)).await, Ok(3));
    assert_eq!(content, "def");
}

// Only a recording written by a recorder in this process is followed.  Otherwise, the stream
// ends at the current EOF even if the record says it's being recorded.
#[test(tokio::test)]
async fn test_open_content_during_recording_without_recorder() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let started_at = Jst::now();
    let id = RecordId::from((started_at, ProgramId::from((0, 1, 2))));
    let record = record!(recording: id.value());
    insert_record(&config, &record).await;

    let content_path = make_content_path(&config, &record).unwrap();
    tokio::fs::write(&content_path, b"0123456789")
        .await
        .unwrap();

    let mut manager = recording_manager!(config.clone());

    // No recorder.
    let stream = manager.open_content(&id, None).await.unwrap();
    let mut reader = tokio_util::io::StreamReader::new(stream);
    let mut content = String::new();
    assert_matches!(timeout(reader.read_to_string(&mut content)).await, Ok(10));

    // A recorder re-recording the same program.
    let (_progress_tx, progress) = watch::channel(false);
    let mut recorder = recorder!(
        started_at + Duration::try_minutes(1).unwrap(),
        pipeline!["true"]
    );
    recorder.progress = progress;
    manager.recorders.insert(record.program.id, recorder);
    let stream = manager.open_content(&id, None).await.unwrap();
    let mut reader = tokio_util::io::StreamReader::new(stream);
    let mut content = String::new();
    assert_matches!(timeout(reader.read_to_string(&mut content)).await, Ok(10));
}

#[test(tokio::test)]
async fn test_progress_writer() {
    use tokio::io::AsyncWriteExt;

    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path().join("1.m2ts");
    let (progress_tx, mut progress) = watch::channel(false);
    let mut writer = ProgressWriter {
        writer: tokio::fs::File::create(&path).await.unwrap(),
        progress: &progress_tx,
    };

    writer.write_all(b"abc").await.unwrap();
    assert!(progress.has_changed().unwrap());
    progress.mark_unchanged();

    // The data is in the file when the followers are woken by a flush.
    writer.flush().await.unwrap();
    assert!(progress.has_changed().unwrap());
    assert_eq!(tokio::fs::read(&path).await.unwrap(), b"abc");

    writer.write_all(b"def").await.unwrap();
    progress.mark_unchanged();

    // The same applies to a shutdown, which `BufWriter` performs without flushing the inner writer.
    writer.shutdown().await.unwrap();
    assert!(progress.has_changed().unwrap());
    assert_eq!(tokio::fs::read(&path).await.unwrap(), b"abcdef");
}

#[test(tokio::test)]
async fn test_content_stream_recorder_gone() {
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path().join("1.m2ts");
    tokio::fs::write(&path, b"abc").await.unwrap();

    let (progress_tx, progress) = watch::channel(false);
    let file = tokio::fs::File::open(&path).await.unwrap();
    let mut reader =
        tokio_util::io::StreamReader::new(Box::pin(content_stream(file, Some(progress))));

    let mut buf = [0; 3];
    timeout(reader.read_exact(&mut buf)).await.unwrap(); // EOF reaches.
    assert_eq!(&buf, b"abc");

    // The recorder fails without reporting the end, after writing some more data.
    let wait = tokio::spawn(async move {
        let mut content = String::new();
        reader.read_to_string(&mut content).await.map(|_| content)
    });
    tokio::task::yield_now().await;
    append(&path, b"def").await;
    drop(progress_tx);

    // The data on disk is still sent, and then the stream ends.
    assert_eq!(timeout(wait).await.unwrap().unwrap(), "def");
}

// Followers get the data written by the recorder as soon as the input pauses, because
// `tokio::io::copy()` flushes whenever the input has nothing to read.
#[test(tokio::test)]
async fn test_content_stream_follows_write_content() {
    use tokio::io::AsyncWriteExt;

    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path().join("1.m2ts");
    // Created in advance so that the follower can open it before `write_content()` does.
    tokio::fs::write(&path, b"").await.unwrap();

    let (progress_tx, progress) = watch::channel(false);
    let (mut input, output) = tokio::io::duplex(4096);
    let recorder = {
        let path = path.clone();
        tokio::spawn(async move { write_content(output, &path, progress_tx).await })
    };

    let file = tokio::fs::File::open(&path).await.unwrap();
    let mut reader =
        tokio_util::io::StreamReader::new(Box::pin(content_stream(file, Some(progress))));

    // Far smaller than the capacity of `BufWriter`, so it reaches the file only by a flush.
    input.write_all(b"abc").await.unwrap();
    let mut buf = [0; 3];
    timeout(reader.read_exact(&mut buf)).await.unwrap();
    assert_eq!(&buf, b"abc");

    // The recording ends.
    input.write_all(b"def").await.unwrap();
    drop(input);
    assert_matches!(timeout(recorder).await.unwrap(), Ok(6));

    let mut content = String::new();
    assert_matches!(timeout(reader.read_to_string(&mut content)).await, Ok(3));
    assert_eq!(content, "def");
}

#[test(tokio::test)]
async fn test_recording_with_log_filter_info() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let program_id = ProgramId::from((0, 1, 1));
    let content_filename = "1.m2ts";
    let log_filename = "1.m2ts.log";

    let notify = Arc::new(Notify::new());
    let notify2 = notify.clone();

    let mut stopped = MockRecordingStoppedValidator::new();

    stopped
        .expect_emit()
        .returning(move |_| notify2.notify_one())
        .once();

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;

        let result = manager
            .call(RegisterEmitter::RecordingStopped(Emitter::new(stopped)))
            .await;
        assert_matches!(result, Ok(_));

        let result = manager
            .call(StartRecording {
                schedule: recording_schedule!(
                    RecordingScheduleState::Scheduled,
                    program!(program_id, now, "1h"),
                    service!((0, 1), "sv", channel_gr!("ch", "live")),
                    recording_options!(content_filename, 0, "info")
                ),
            })
            .await;
        assert_matches!(result, Ok(Ok(())));

        let result = manager.call(StopRecording { program_id }).await;
        assert_matches!(result, Ok(Ok(())));

        notify.notified().await;

        let log_path = temp_dir.path().join(RECORDING_DIR).join(log_filename);
        assert!(log_path.is_file());

        let result = manager.call(QueryRecords).await;
        let id = assert_matches!(result, Ok(Ok(tuples)) => {
            assert_eq!(tuples.len(), 1);
            tuples[0].0.id.clone()
        });

        let result = manager.call(RemoveRecord { id, purge: true }).await;
        assert_matches!(result, Ok(Ok((true, true))));

        assert!(!log_path.exists());
    }
    system.shutdown().await;
}

#[test(tokio::test)]
async fn test_recording_with_log_filter_off() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let program_id = ProgramId::from((0, 1, 1));
    let content_filename = "1.m2ts";
    let log_filename = "1.m2ts.log";

    let notify = Arc::new(Notify::new());
    let notify2 = notify.clone();

    let mut stopped = MockRecordingStoppedValidator::new();

    stopped
        .expect_emit()
        .returning(move |_| notify2.notify_one())
        .once();

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;

        let result = manager
            .call(RegisterEmitter::RecordingStopped(Emitter::new(stopped)))
            .await;
        assert_matches!(result, Ok(_));

        let result = manager
            .call(StartRecording {
                schedule: recording_schedule!(
                    RecordingScheduleState::Scheduled,
                    program!(program_id, now, "1h"),
                    service!((0, 1), "sv", channel_gr!("ch", "live")),
                    recording_options!(content_filename, 0, "off")
                ),
            })
            .await;
        assert_matches!(result, Ok(Ok(())));

        let result = manager.call(StopRecording { program_id }).await;
        assert_matches!(result, Ok(Ok(())));

        notify.notified().await;

        let log_path = temp_dir.path().join(RECORDING_DIR).join(log_filename);
        assert!(!log_path.exists());

        let result = manager.call(QueryRecords).await;
        let id = assert_matches!(result, Ok(Ok(tuples)) => {
            assert_eq!(tuples.len(), 1);
            tuples[0].0.id.clone()
        });

        let result = manager.call(RemoveRecord { id, purge: true }).await;
        assert_matches!(result, Ok(Ok((true, true))));
    }
    system.shutdown().await;
}

#[test(tokio::test)]
async fn test_handle_recording_stopped() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut manager = recording_manager!(config);

    let mut stopped = MockRecordingStoppedValidator::new();
    stopped.expect_emit().times(1).returning(|msg| {
        assert_eq!(msg.program_id, (0, 1, 1).into());
    });
    manager.recording_stopped.register(Emitter::new(stopped));

    let mut failed = MockRecordingFailedValidator::new();
    failed.expect_emit().never();
    manager.recording_failed.register(Emitter::new(failed));

    let start_time = now - Duration::try_minutes(30).unwrap();

    let schedule = recording_schedule!(
        RecordingScheduleState::Recording,
        program!((0, 1, 1), start_time, "1h"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0),
        hashset!["tag1".to_string()]
    );
    manager.schedules.insert((0, 1, 1).into(), schedule);

    let recorder = recorder!(start_time, pipeline!["true"]);
    manager.recorders.insert((0, 1, 1).into(), recorder);

    let changed = manager.handle_recording_stopped((0, 1, 1).into()).await;
    manager.emit_pending_events().await;
    assert!(changed);
    assert!(!manager.recorders.contains_key(&(0, 1, 1).into()));
    // The schedule has been moved from `schedules` to `history`.
    assert_matches!(manager.schedules.get(&(0, 1, 1).into()), None);
    assert_matches!(manager.query_history(Jst::now()).await.unwrap().first(), Some(schedule) => {
        assert_matches!(schedule.state, RecordingScheduleState::Finished);
    });
}

#[test(tokio::test)]
async fn test_handle_recording_stopped_retry() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut manager = recording_manager!(config);

    let mut stopped = MockRecordingStoppedValidator::new();
    stopped.expect_emit().times(1).returning(|msg| {
        assert_eq!(msg.program_id, (0, 1, 1).into());
    });
    manager.recording_stopped.register(Emitter::new(stopped));

    let mut failed = MockRecordingFailedValidator::new();
    failed.expect_emit().times(1).returning(|msg| {
        assert_eq!(msg.program_id, (0, 1, 1).into());
        assert_matches!(msg.reason, RecordingFailureReason::NeedRescheduling);
    });
    manager.recording_failed.register(Emitter::new(failed));

    let start_time = now - Duration::try_minutes(30).unwrap();

    let schedule = recording_schedule!(
        RecordingScheduleState::Recording,
        program!((0, 1, 1), start_time, "1h"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0),
        hashset!["tag1".to_string()]
    );
    manager.schedules.insert((0, 1, 1).into(), schedule);

    let recorder = recorder!(start_time, pipeline![format!("sh -c 'exit {EXIT_RETRY}'")]);
    manager.recorders.insert((0, 1, 1).into(), recorder);

    let changed = manager.handle_recording_stopped((0, 1, 1).into()).await;
    manager.emit_pending_events().await;
    assert!(changed);
    assert!(!manager.recorders.contains_key(&(0, 1, 1).into()));
    assert_matches!(manager.schedules.get(&(0, 1, 1).into()), Some(schedule) => {
        assert_matches!(schedule.state, RecordingScheduleState::Rescheduling);
    });
}

#[test(tokio::test)]
async fn test_handle_recording_stopped_pipeline_error() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut manager = recording_manager!(config);

    let mut stopped = MockRecordingStoppedValidator::new();
    stopped.expect_emit().times(1).returning(|msg| {
        assert_eq!(msg.program_id, (0, 1, 1).into());
    });
    manager.recording_stopped.register(Emitter::new(stopped));

    let mut failed = MockRecordingFailedValidator::new();
    failed.expect_emit().times(1).returning(|msg| {
        assert_eq!(msg.program_id, (0, 1, 1).into());
        assert_matches!(
            msg.reason,
            RecordingFailureReason::PipelineError { exit_code: 1 }
        );
    });
    manager.recording_failed.register(Emitter::new(failed));

    let start_time = now - Duration::try_minutes(30).unwrap();

    let schedule = recording_schedule!(
        RecordingScheduleState::Recording,
        program!((0, 1, 1), start_time, "1h"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0),
        hashset!["tag1".to_string()]
    );
    manager.schedules.insert((0, 1, 1).into(), schedule);

    let recorder = recorder!(start_time, pipeline!["false"]);
    manager.recorders.insert((0, 1, 1).into(), recorder);

    let changed = manager.handle_recording_stopped((0, 1, 1).into()).await;
    manager.emit_pending_events().await;
    assert!(changed);
    assert!(!manager.recorders.contains_key(&(0, 1, 1).into()));
    // The schedule has been moved from `schedules` to `history`.
    assert_matches!(manager.schedules.get(&(0, 1, 1).into()), None);
    assert_matches!(manager.query_history(Jst::now()).await.unwrap().first(), Some(schedule) => {
        assert_matches!(schedule.state, RecordingScheduleState::Failed);
    });
}

#[test(tokio::test)]
async fn test_update_schedules_by_epg_services() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut manager = recording_manager!(config);
    let mut mock = MockRecordingFailedValidator::new();
    mock.expect_emit().times(1).returning(|msg| {
        assert_eq!(msg.program_id, (0, 2, 1).into());
        assert_matches!(msg.reason, RecordingFailureReason::RemovedFromEpg);
    });
    manager.recording_failed.register(Emitter::new(mock));

    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!((0, 1, 1), now),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!((0, 2, 1), now),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("2.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    // Both services are listed once before one of them is removed.
    let services = indexmap! {
        (0, 1).into() => service!((0, 1), "sv", channel_gr!("ch", "ch")),
        (0, 2).into() => service!((0, 2), "sv", channel_gr!("ch", "ch")),
    };
    manager.update_schedules_by_epg_services(&services).await;
    manager.emit_pending_events().await;
    assert_eq!(manager.schedules.len(), 2);

    let services = indexmap! {
        (0, 1).into() => service!((0, 1), "test", channel_gr!("gr", "1")),
    };
    let changed = manager.update_schedules_by_epg_services(&services).await;
    manager.emit_pending_events().await;
    assert!(changed);
    assert_eq!(manager.schedules.len(), 1);
    assert!(manager.schedules.contains_key(&(0, 1, 1).into()));
    assert!(!manager.schedules.contains_key(&(0, 2, 1).into()));

    let changed = manager.update_schedules_by_epg_services(&services).await;
    manager.emit_pending_events().await;
    assert!(!changed);
}

// The EPG has no service yet when it starts without the cache, and the first scan may fail for
// some of the channels.  Schedules must not be regarded as removed in these cases.
#[test(tokio::test)]
async fn test_update_schedules_by_epg_services_not_listed_yet() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut manager = recording_manager!(config);
    let mut mock = MockRecordingFailedValidator::new();
    mock.expect_emit().never();
    manager.recording_failed.register(Emitter::new(mock));

    for (nid, sid) in [(0, 1), (0, 2)] {
        let schedule = recording_schedule!(
            RecordingScheduleState::Scheduled,
            program!((nid, sid, 1), now),
            service!((nid, sid), "sv", channel_gr!("ch", "ch")),
            recording_options!(format!("{sid}.m2ts"), 0)
        );
        assert_matches!(manager.add_schedule(schedule), Ok(()));
    }

    let changed = manager
        .update_schedules_by_epg_services(&Default::default())
        .await;
    manager.emit_pending_events().await;
    assert!(!changed);
    assert_eq!(manager.schedules.len(), 2);

    // The second service is missing.
    let services = indexmap! {
        (0, 1).into() => service!((0, 1), "sv", channel_gr!("ch", "ch")),
    };
    let changed = manager.update_schedules_by_epg_services(&services).await;
    manager.emit_pending_events().await;
    assert!(!changed);
    assert_eq!(manager.schedules.len(), 2);
}

#[test(tokio::test)]
async fn test_update_schedules_by_epg_programs() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut epg = MockEpg::new();
    epg.expect_call()
        .returning(move |_| Ok(Ok(by_id(vec![program!((0, 1, 1), now, "1h")]))));

    let mut manager = recording_manager!(
        config,
        TunerManagerStub::default(),
        epg,
        OnairProgramManagerStub
    );
    let mut failed_mock = MockRecordingFailedValidator::new();
    failed_mock.expect_emit().times(1).returning(|msg| {
        assert_eq!(msg.program_id, (0, 1, 2).into());
        assert_matches!(msg.reason, RecordingFailureReason::RemovedFromEpg);
    });
    manager.recording_failed.register(Emitter::new(failed_mock));

    let mut rescheduled_mock = MockRecordingRescheduledValidator::new();
    rescheduled_mock.expect_emit().never();
    manager
        .recording_rescheduled
        .register(Emitter::new(rescheduled_mock));

    let schedule = recording_schedule!(
        RecordingScheduleState::Rescheduling,
        program!((0, 1, 1), now),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!((0, 1, 2), now),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("2.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    let changed = manager
        .update_schedules_by_epg_programs(now, (0, 1).into())
        .await;
    manager.emit_pending_events().await;
    assert!(changed);
    assert_eq!(manager.schedules.len(), 1);
    assert!(manager.schedules.contains_key(&(0, 1, 1).into()));
    assert!(!manager.schedules.contains_key(&(0, 1, 2).into()));

    let changed = manager
        .update_schedules_by_epg_programs(now, (0, 0).into())
        .await;
    manager.emit_pending_events().await;
    assert!(!changed);
}

#[test(tokio::test)]
async fn test_update_schedules_by_epg_programs_rescheduled() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut epg = MockEpg::new();
    epg.expect_call()
        .returning(move |_| Ok(Ok(by_id(vec![program!((0, 1, 1), now, "1h")]))));

    let mut manager = recording_manager!(
        config,
        TunerManagerStub::default(),
        epg,
        OnairProgramManagerStub
    );

    let mut mock = MockRecordingRescheduledValidator::new();
    mock.expect_emit().times(1).returning(|msg| {
        assert_eq!(msg.program_id, (0, 1, 1).into());
    });
    manager.recording_rescheduled.register(Emitter::new(mock));

    let schedule = recording_schedule!(
        RecordingScheduleState::Rescheduling,
        program!((0, 1, 1), now - Duration::try_minutes(30).unwrap(), "1h"),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0)
    );
    let result = manager.add_schedule(schedule);
    assert_matches!(result, Ok(()));

    let changed = manager
        .update_schedules_by_epg_programs(now, (0, 1).into())
        .await;
    manager.emit_pending_events().await;
    assert!(changed);
    assert_eq!(manager.schedules.len(), 1);
    assert_matches!(manager.schedules.get(&(0, 1, 1).into()), Some(schedule) => {
        assert_matches!(schedule.state, RecordingScheduleState::Scheduled);
    });
}

#[test(tokio::test)]
async fn test_update_schedules_by_epg_programs_back_to_queue() {
    let now = Jst::now();
    let future = now + Duration::try_hours(1).unwrap();
    let past = now - Duration::try_minutes(1).unwrap();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut epg = MockEpg::new();
    epg.expect_call().returning(move |_| {
        Ok(Ok(by_id(vec![
            program!((0, 1, 1), future, "1h"),
            program!((0, 1, 2), past, "1h"),
        ])))
    });

    let mut manager = recording_manager!(
        config,
        TunerManagerStub::default(),
        epg,
        OnairProgramManagerStub
    );

    // The start times don't change.
    let mut mock = MockRecordingRescheduledValidator::new();
    mock.expect_emit().never();
    manager.recording_rescheduled.register(Emitter::new(mock));

    for (eid, start_at) in [(1, future), (2, past)] {
        let schedule = recording_schedule!(
            RecordingScheduleState::Rescheduling,
            program!((0, 1, eid), start_at, "1h"),
            service!((0, 1), "sv", channel_gr!("ch", "ch")),
            recording_options!(format!("{eid}.m2ts"), 0)
        );
        assert_matches!(manager.add_schedule(schedule), Ok(()));
    }

    let changed = manager
        .update_schedules_by_epg_programs(now, (0, 1).into())
        .await;
    manager.emit_pending_events().await;
    assert!(changed);
    assert_eq!(
        manager.schedules[&(0, 1, 1).into()].state,
        RecordingScheduleState::Scheduled
    );
    // It should have started already.
    assert_eq!(
        manager.schedules[&(0, 1, 2).into()].state,
        RecordingScheduleState::Rescheduling
    );
}

#[test(tokio::test)]
async fn test_update_schedules_by_epg_programs_fails() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let mut epg = MockEpg::new();
    epg.expect_call()
        .returning(|_| Ok(Err(Error::from(anyhow::anyhow!("Failed to read")))));

    let mut manager = recording_manager!(
        config,
        TunerManagerStub::default(),
        epg,
        OnairProgramManagerStub
    );
    let now = Jst::now();
    let schedule = recording_schedule!(
        RecordingScheduleState::Scheduled,
        program!((0, 1, 1), now),
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0)
    );
    assert_matches!(manager.add_schedule(schedule), Ok(()));

    let changed = manager
        .update_schedules_by_epg_programs(now, (0, 1).into())
        .await;
    assert!(!changed);
    assert_eq!(manager.schedules.len(), 1);
}

// The program comes back in EIT[p/f] without changing its start time.
#[test(tokio::test)]
async fn test_rescheduling_schedule_is_recorded_when_on_air() {
    // Saved times are in milliseconds.  Drop the rest so that the saved time doesn't differ.
    let now = chrono::Timelike::with_nanosecond(&Jst::now(), 0).unwrap();
    let program = program!((0, 1, 1), now, "1h");
    test_onair_program_starts_recording(
        RecordingScheduleState::Rescheduling,
        program.clone(),
        onair::OnairProgramChanged {
            service_id: (0, 1).into(),
            current: Some(Arc::new(program)),
            next: None,
        },
    )
    .await;
}

// Only the start time of the current program changes.
#[test(tokio::test)]
async fn test_start_time_change_of_current_program_is_not_lost() {
    let now = Jst::now();
    test_onair_program_starts_recording(
        RecordingScheduleState::Scheduled,
        program!((0, 1, 1), now + Duration::try_hours(1).unwrap(), "1h"),
        onair::OnairProgramChanged {
            service_id: (0, 1).into(),
            current: Some(Arc::new(program!((0, 1, 1), now, "1h"))),
            next: Some(Arc::new(program!((0, 1, 2), now, "1h"))),
        },
    )
    .await;
}

/// Checks that `msg` makes a manager, which has loaded a schedule, start recording it.
async fn test_onair_program_starts_recording(
    state: RecordingScheduleState,
    program: EpgProgram,
    msg: onair::OnairProgramChanged,
) {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let schedule = recording_schedule!(
        state,
        program,
        service!((0, 1), "sv", channel_gr!("ch", "ch")),
        recording_options!("1.m2ts", 0)
    );
    let mut manager = recording_manager!(config.clone());
    manager.add_schedule(schedule).unwrap();
    manager.save().await.unwrap();

    let notify = Arc::new(Notify::new());
    let notify2 = notify.clone();
    let mut started = MockRecordingStartedValidator::new();
    started
        .expect_emit()
        .times(1)
        .returning(move |_| notify2.notify_one());

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;
        let result = manager
            .call(RegisterEmitter::RecordingStarted(Emitter::new(started)))
            .await;
        assert_matches!(result, Ok(_));

        manager.emit(msg).await;
        tokio::time::timeout(std::time::Duration::from_secs(5), notify.notified())
            .await
            .expect("recording doesn't start");
    }
}

#[test(tokio::test)]
async fn test_open_content_stream() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let id = RecordId("1".to_string());
    let record = record!(recording: id.value());

    let content_path = make_content_path(&config, &record).unwrap();
    tokio::fs::write(&content_path, b"0123456789")
        .await
        .unwrap();

    // recording, w/o range, w/o recorder
    let stream = open_content_stream(&config, &record, None, None)
        .await
        .unwrap();
    let mut reader = tokio_util::io::StreamReader::new(stream);
    let mut content = String::new();
    assert_matches!(reader.read_to_string(&mut content).await, Ok(size) => {
        assert_eq!(size, 10);
        assert_eq!(content, "0123456789");
    });

    // recording, w/ range: uses seek + take instead of `dd`
    let range = Some(ContentRange::without_size(1, 3).unwrap());
    let stream = open_content_stream(&config, &record, range.as_ref(), None)
        .await
        .unwrap();
    let mut reader = tokio_util::io::StreamReader::new(stream);
    let mut content = String::new();
    assert_matches!(reader.read_to_string(&mut content).await, Ok(size) => {
        assert_eq!(size, 3);
        assert_eq!(content, "123");
    });

    let record = record!(finished: id.value());

    // finished, w/o range
    let stream = open_content_stream(&config, &record, None, None)
        .await
        .unwrap();
    let mut reader = tokio_util::io::StreamReader::new(stream);
    let mut content = String::new();
    assert_matches!(reader.read_to_string(&mut content).await, Ok(size) => {
        assert_eq!(size, 10);
        assert_eq!(content, "0123456789");
    });

    // finished, w/ range: uses seek + take instead of `dd`
    let range = Some(ContentRange::with_size(1, 3, 10).unwrap());
    let stream = open_content_stream(&config, &record, range.as_ref(), None)
        .await
        .unwrap();
    let mut reader = tokio_util::io::StreamReader::new(stream);
    let mut content = String::new();
    assert_matches!(reader.read_to_string(&mut content).await, Ok(size) => {
        assert_eq!(size, 3);
        assert_eq!(content, "123");
    });
}

// The content used in `test_open_content_stream` is 10 bytes, far smaller than
// CHUNK_SIZE, so it never exercises a stream that spans multiple chunks.
#[test(tokio::test)]
async fn test_open_content_stream_spanning_chunks() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let id = RecordId("1".to_string());
    let record = record!(finished: id.value());

    // Deliberately not a multiple of CHUNK_SIZE so that the last chunk is partial.
    const LEN: usize = 4096 * 8 * 2 + 1234;
    let content: Vec<u8> = (0..LEN).map(|i| (i % 251) as u8).collect();

    let content_path = make_content_path(&config, &record).unwrap();
    tokio::fs::write(&content_path, &content).await.unwrap();

    // The whole content, w/o range.
    let stream = open_content_stream(&config, &record, None, None)
        .await
        .unwrap();
    let mut reader = tokio_util::io::StreamReader::new(stream);
    let mut got = Vec::new();
    assert_matches!(reader.read_to_end(&mut got).await, Ok(size) => {
        assert_eq!(size, LEN);
    });
    assert_eq!(got, content);

    // A range spanning several chunks, starting at an offset that is not chunk-aligned.
    let first = 4096 * 8 + 777;
    let last = LEN - 999;
    let range = Some(ContentRange::with_size(first as u64, last as u64, LEN as u64).unwrap());
    let stream = open_content_stream(&config, &record, range.as_ref(), None)
        .await
        .unwrap();
    let mut reader = tokio_util::io::StreamReader::new(stream);
    let mut got = Vec::new();
    assert_matches!(reader.read_to_end(&mut got).await, Ok(size) => {
        assert_eq!(size, last - first + 1);
    });
    assert_eq!(got, content[first..=last]);
}

// HTTP ranges are normalized against the known content length before reaching
// `open_content_stream()`.  This covers ranges built directly with `ContentRange::without_size`, which
// checks `first <= last` but has no content length to check against, and the case where a file
// shrinks after its length is read.  Both have to keep the old `dd` behavior: return whatever
// is available and stop, rather than fail.
#[test(tokio::test)]
async fn test_open_content_stream_range_past_eof() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let id = RecordId("1".to_string());
    let record = record!(recording: id.value());

    let content_path = make_content_path(&config, &record).unwrap();
    tokio::fs::write(&content_path, b"0123456789")
        .await
        .unwrap();

    // (first, last, expected content)
    let cases: &[(u64, u64, &str)] = &[
        // Ends exactly at the last byte.
        (5, 9, "56789"),
        // Straddles the end of the file; only the available bytes come back.
        (5, 1000, "56789"),
        // Starts exactly at the end of the file.
        (10, 1000, ""),
        // Starts past the end of the file.
        (1000, 2000, ""),
    ];

    for &(first, last, expected) in cases {
        let range = Some(ContentRange::without_size(first, last).unwrap());
        let stream = open_content_stream(&config, &record, range.as_ref(), None)
            .await
            .unwrap();
        let mut reader = tokio_util::io::StreamReader::new(stream);
        let mut content = String::new();
        assert_matches!(reader.read_to_string(&mut content).await, Ok(size) => {
            assert_eq!(size, expected.len(), "bytes=({first}, {last})");
        });
        assert_eq!(content, expected, "bytes=({first}, {last})");
    }
}

#[test(tokio::test)]
async fn test_check_retry() {
    // exit(0)
    let mut pipeline: CommandPipeline<u8> = pipeline!["true"];
    let results = pipeline.wait().await;
    assert!(!check_retry(&results));

    // exit(1)
    let mut pipeline: CommandPipeline<u8> = pipeline!["false"];
    let results = pipeline.wait().await;
    assert!(!check_retry(&results));

    // no such command
    let mut pipeline: CommandPipeline<u8> = pipeline!["sh -c 'command_not_fond'"];
    let results = pipeline.wait().await;
    assert!(!check_retry(&results));

    // retry
    let mut pipeline: CommandPipeline<u8> = pipeline![format!("sh -c 'exit {EXIT_RETRY}'")];
    let results = pipeline.wait().await;
    assert!(check_retry(&results));
}

#[test(tokio::test)]
async fn test_recorder_get_first_error() {
    // exit(0)
    let mut pipeline: CommandPipeline<u8> = pipeline!["true"];
    let results = pipeline.wait().await;
    assert_matches!(get_first_error(&results), None);

    // exit(1)
    let mut pipeline: CommandPipeline<u8> = pipeline!["false"];
    let results = pipeline.wait().await;
    assert_matches!(get_first_error(&results), Some(1));
}

#[test(tokio::test)]
async fn test_check_records_has_content_sha256() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let id = RecordId("1".to_string());
    let mut record = record!(recording: id.value());
    record.content_sha256 = Some("dummy".to_string());
    insert_record(&config, &record).await;

    let content_path = make_content_path(&config, &record).unwrap();
    assert!(file_util::save_data(b"0123456789", &content_path));

    let mut broken = MockRecordBrokenValidator::new();
    broken.expect_emit().never();

    let mut manager = recording_manager!(config);
    manager.record_broken.register(Emitter::new(broken));
    let requests = manager.check_records().await;
    assert!(requests.is_empty());
}

#[test(tokio::test)]
async fn test_check_records_not_has_content_sha256() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let id = RecordId("1".to_string());
    let record = record!(recording: id.value());
    insert_record(&config, &record).await;

    let content_path = make_content_path(&config, &record).unwrap();
    assert!(file_util::save_data(b"0123456789", &content_path));

    let mut broken = MockRecordBrokenValidator::new();
    broken.expect_emit().never();

    let mut manager = recording_manager!(config);
    manager.record_broken.register(Emitter::new(broken));
    let requests = manager.check_records().await;
    assert_eq!(requests.len(), 1);
}

#[test(tokio::test)]
async fn test_check_records_no_content_file() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    let id = RecordId("1".to_string());
    let record = record!(recording: id.value());
    insert_record(&config, &record).await;

    let mut broken = MockRecordBrokenValidator::new();
    broken.expect_emit().never();

    let mut manager = recording_manager!(config);
    manager.record_broken.register(Emitter::new(broken));
    let requests = manager.check_records().await;
    assert!(requests.is_empty());
}

#[test(tokio::test)]
async fn test_check_records_broken() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    insert_broken_record(&config, "1").await;

    let mut broken = MockRecordBrokenValidator::new();
    broken.expect_emit().returning(|_| ()).once();

    let mut manager = recording_manager!(config);
    manager.record_broken.register(Emitter::new(broken));
    let requests = manager.check_records().await;
    assert!(requests.is_empty());
}

// Creates finished records without SHA-256 and returns their IDs.
async fn create_records_without_sha256(config: &Arc<Config>, num_records: usize) -> Vec<String> {
    // Saved in one transaction.
    let mut manager = recording_manager!(config.clone());
    let ids = (0..num_records)
        .map(|n| {
            let id = format!("{n:032X}");
            let record = record!(finished: id);
            let content_path = make_content_path(config, &record).unwrap();
            std::fs::write(content_path, b"0123456789").unwrap();
            manager.save_record(record);
            id
        })
        .collect();
    manager.save().await.unwrap();
    ids
}

#[test(tokio::test)]
async fn test_sha256_of_removed_record_is_ignored() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());
    insert_broken_record(&config, "broken").await;

    // Only the record which exists but cannot be read is broken.
    let mut broken = MockRecordBrokenValidator::new();
    broken
        .expect_emit()
        .withf(|msg| msg.record_id.value() == "broken")
        .times(1)
        .returning(|_| ());

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;
        manager
            .call(RegisterEmitter::RecordBroken(Emitter::new(broken)))
            .await
            .unwrap();

        for id in ["removed", "broken"] {
            manager
                .emit(ContentSha256Calculated {
                    record_id: id.to_string().into(),
                    content_sha256: "sha256".to_string(),
                })
                .await;
        }
        // Wait for them to be handled.
        let _ = manager.call(QueryRecordingSchedules).await.unwrap();
    }
    assert!(saved_record(&config, "removed").is_none());
}

#[test(tokio::test)]
async fn test_started_calculates_sha256_of_records() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());
    let ids = create_records_without_sha256(&config, 3).await;

    let system = System::new();
    {
        let _manager = system.spawn_actor(recording_manager!(config.clone())).await;

        timeout(async {
            for id in ids.iter() {
                loop {
                    if saved_record(&config, id).unwrap().content_sha256.is_some() {
                        break;
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                }
            }
        })
        .await;
    }
    system.shutdown().await;
}

// The mailbox of an actor holds 256 messages, and RecordingManager and Sha256Calculator send
// messages to each other while records without SHA-256 are processed at startup.
/// Writes JSON files of the previous storage and returns the records in them.
fn write_json_files(config: &Arc<Config>) -> Vec<Record> {
    let now = Jst::now();
    let schedules: Vec<RecordingSchedule> = [
        (RecordingScheduleState::Scheduled, 1),
        (RecordingScheduleState::Recording, 2),
        (RecordingScheduleState::Finished, 3),
    ]
    .into_iter()
    .map(|(state, eid)| {
        recording_schedule!(
            state,
            program!((0, 1, eid), now, "1h"),
            service!((0, 1), "sv", channel_gr!("ch", "ch")),
            recording_options!(format!("{eid}.m2ts"), 0)
        )
    })
    .collect();
    let basedir = config.recording.basedir.as_ref().unwrap();
    std::fs::write(
        basedir.join("schedules.v1.json"),
        serde_json::to_vec(&schedules).unwrap(),
    )
    .unwrap();

    let records = vec![record!(finished: "a"), record!(finished: "b")];
    for record in &records {
        write_record_file(
            config,
            record.id.value(),
            &serde_json::to_string(record).unwrap(),
        );
    }
    write_record_file(config, "broken", "{");
    records
}

fn write_record_file(config: &Config, id: &str, data: &str) {
    let records_dir = config.recording.records_dir.as_ref().unwrap();
    std::fs::write(records_dir.join(format!("{id}.record.json")), data).unwrap();
}

fn read_dir_files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .map(|path| (path.clone(), std::fs::read(path).unwrap()))
        .collect();
    files.sort();
    files
}

fn saved_counts(config: &Config) -> [i64; 4] {
    let conn = connect_database(config);
    ["schedules", "history", "records", "imports"].map(|table| {
        conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .unwrap()
    })
}

#[test(tokio::test)]
async fn test_import() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());
    let records = write_json_files(&config);
    let files = |config: &Config| {
        (
            read_dir_files(config.recording.basedir.as_ref().unwrap()),
            read_dir_files(config.recording.records_dir.as_ref().unwrap()),
        )
    };
    let original_files = files(&config);
    let broken = config
        .recording
        .records_dir
        .as_ref()
        .unwrap()
        .join("broken.record.json");

    let mut manager = recording_manager!(config.clone());
    let summary = import::import(&mut manager.store, &config).await.unwrap();
    assert_eq!(
        summary,
        import::Summary {
            schedules: 3,
            records: 2,
            broken: vec![broken.clone()],
        }
    );
    manager.load_schedules().await;
    assert_eq!(manager.schedules.len(), 2);
    assert_eq!(
        manager.schedules[&(0, 1, 2).into()].state,
        RecordingScheduleState::Recording
    );
    assert_eq!(saved_counts(&config), [2, 1, 2, 3]);
    for record in &records {
        let saved = saved_record(&config, record.id.value()).unwrap();
        assert_eq!(
            serde_json::to_value(saved).unwrap(),
            serde_json::to_value(record).unwrap()
        );
    }
    let ids: Vec<_> = manager
        .query_records()
        .await
        .unwrap()
        .into_iter()
        .map(|(record, _)| record.id.value().to_string())
        .collect();
    assert_eq!(ids, ["a", "b"]);
    assert_eq!(files(&config), original_files);

    // Nothing changes on the second run, even after a record has been removed.
    manager
        .store
        .delete_record(&config, &RecordId::from("a".to_string()))
        .await
        .unwrap();
    let summary = import::import(&mut manager.store, &config).await.unwrap();
    assert_eq!(
        summary,
        import::Summary {
            broken: vec![broken],
            ..Default::default()
        }
    );
    assert_eq!(saved_counts(&config), [2, 1, 1, 3]);

    // A repaired file is imported.
    write_record_file(
        &config,
        "broken",
        &serde_json::to_string(&record!(finished: "broken")).unwrap(),
    );
    let summary = import::import(&mut manager.store, &config).await.unwrap();
    assert_eq!(
        summary,
        import::Summary {
            records: 1,
            ..Default::default()
        }
    );
    assert_eq!(saved_counts(&config), [2, 1, 2, 4]);
}

// Runs itself in another process, which is killed before the transaction is committed.
#[test(tokio::test)]
async fn test_import_again_after_killed() {
    const DIR: &str = "MIRAKC_TEST_IMPORT_DIR";
    let config_of = |dir: &Path| {
        let mut config = Config::default();
        config.recording.basedir = Some(dir.join(RECORDING_DIR));
        config.recording.records_dir = Some(dir.join(RECORDS_DIR));
        Arc::new(config)
    };

    if let Some(dir) = std::env::var_os(DIR) {
        let config = config_of(Path::new(&dir));
        let mut manager = recording_manager!(config.clone());
        import::import(&mut manager.store, &config).await.unwrap();
        return;
    }

    let temp_dir = TempDir::new().unwrap();
    write_json_files(&config_for_test(temp_dir.path()));
    let config = config_of(temp_dir.path());

    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "recording::tests::test_import_again_after_killed",
        ])
        .env(DIR, temp_dir.path())
        .env("MIRAKC_TEST_KILL_IMPORT", "1")
        .stdout(std::process::Stdio::null())
        .status()
        .unwrap();
    assert_eq!(
        std::os::unix::process::ExitStatusExt::signal(&status),
        Some(libc::SIGKILL)
    );
    assert_eq!(saved_counts(&config), [0, 0, 0, 0]);

    let mut manager = recording_manager!(config.clone());
    let summary = import::import(&mut manager.store, &config).await.unwrap();
    assert_eq!((summary.schedules, summary.records), (3, 2));
    assert_eq!(saved_counts(&config), [2, 1, 2, 3]);
}

#[test]
fn test_find_mismatches() {
    let temp_dir = TempDir::new().unwrap();
    let basedir = temp_dir.path().to_owned();
    let records_dir = basedir.join("records");
    std::fs::create_dir(&records_dir).unwrap();
    std::fs::create_dir(basedir.join("sub")).unwrap();
    for name in [
        "a.m2ts",
        "a.m2ts.log",
        "sub/b.m2ts",
        "sub/unknown.m2ts",
        "unknown.m2ts.log",
        "schedules.v1.json",
        "mirakc.sqlite3",
        "mirakc.sqlite3-wal",
        "records/a.record.json",
        "records/unknown",
    ] {
        std::fs::write(basedir.join(name), "").unwrap();
    }
    let contents: HashSet<PathBuf> = ["a.m2ts", "sub/b.m2ts", "sub/missing.m2ts"]
        .into_iter()
        .map(|name| basedir.join(name))
        .collect();
    let now = std::time::SystemTime::now();

    let mismatches = import::find_mismatches(&basedir, &records_dir, &contents, now);
    assert_eq!(mismatches.missing, [basedir.join("sub/missing.m2ts")]);
    assert_eq!(
        mismatches.unreferenced,
        [
            basedir.join("records/unknown"),
            basedir.join("sub/unknown.m2ts"),
            basedir.join("unknown.m2ts.log"),
        ]
    );

    // Files which are being written are ignored.
    let past = now - std::time::Duration::from_secs(3600);
    let mismatches = import::find_mismatches(&basedir, &records_dir, &contents, past);
    assert!(mismatches.unreferenced.is_empty());
}

#[test(tokio::test)]
async fn test_started_with_many_records_without_sha256() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());
    create_records_without_sha256(&config, 600).await;

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;
        let result = timeout(manager.call(QueryRecordingSchedules)).await;
        assert_matches!(result, Ok(_));
    }
    system.shutdown().await;
}

fn config_for_test<P: AsRef<Path>>(dir: P) -> Arc<Config> {
    let mut config = Config::default();

    let recording_dir = dir.as_ref().join(RECORDING_DIR);
    std::fs::create_dir(&recording_dir).unwrap();
    config.recording.basedir = Some(recording_dir);

    let records_dir = dir.as_ref().join(RECORDS_DIR);
    std::fs::create_dir(&records_dir).unwrap();
    config.recording.records_dir = Some(records_dir);

    config.filters.program_filter.command = "cat".to_string();

    Arc::new(config)
}

// Fails a test following a recording instead of letting it hang.
async fn timeout<F: std::future::Future>(fut: F) -> F::Output {
    tokio::time::timeout(std::time::Duration::from_secs(10), fut)
        .await
        .expect("timed out")
}

async fn append(path: &Path, data: &[u8]) {
    use tokio::io::AsyncWriteExt;
    let mut file = tokio::fs::OpenOptions::new()
        .append(true)
        .open(path)
        .await
        .unwrap();
    file.write_all(data).await.unwrap();
    // `write_all()` may return before the data is written to the file.
    file.flush().await.unwrap();
}

fn by_id(programs: Vec<EpgProgram>) -> std::collections::HashMap<ProgramId, EpgProgram> {
    programs
        .into_iter()
        .map(|program| (program.id, program))
        .collect()
}

mockall::mock! {
    Epg {}

    #[async_trait]
    impl Call<QueryProgramsByIds> for Epg {
        async fn call(&self, msg: QueryProgramsByIds) -> actlet::Result<<QueryProgramsByIds as Message>::Reply>;
    }
}

mockall::mock! {
    RecordingStartedValidator {}

    #[async_trait]
    impl Emit<RecordingStarted> for RecordingStartedValidator {
        async fn emit(&self, msg: RecordingStarted);
    }
}

mockall::mock! {
    RecordingStoppedValidator {}

    #[async_trait]
    impl Emit<RecordingStopped> for RecordingStoppedValidator {
        async fn emit(&self, msg: RecordingStopped);
    }
}

mockall::mock! {
    RecordingFailedValidator {}

    #[async_trait]
    impl Emit<RecordingFailed> for RecordingFailedValidator {
        async fn emit(&self, msg: RecordingFailed);
    }
}

mockall::mock! {
    RecordingRescheduledValidator {}

    #[async_trait]
    impl Emit<RecordingRescheduled> for RecordingRescheduledValidator {
        async fn emit(&self, msg: RecordingRescheduled);
    }
}

mockall::mock! {
    RecordSavedValidator {}

    #[async_trait]
    impl Emit<RecordSaved> for RecordSavedValidator {
        async fn emit(&self, msg: RecordSaved);
    }
}

mockall::mock! {
    RecordRemovedValidator {}

    #[async_trait]
    impl Emit<RecordRemoved> for RecordRemovedValidator {
        async fn emit(&self, msg: RecordRemoved);
    }
}

mockall::mock! {
    ContentRemovedValidator {}

    #[async_trait]
    impl Emit<ContentRemoved> for ContentRemovedValidator {
        async fn emit(&self, msg: ContentRemoved);
    }
}

mockall::mock! {
    RecordBrokenValidator {}

    #[async_trait]
    impl Emit<RecordBroken> for RecordBrokenValidator {
        async fn emit(&self, msg: RecordBroken);
    }
}

mockall::mock! {
    ContentSha256CalculatedValidator {}

    #[async_trait]
    impl Emit<ContentSha256Calculated> for ContentSha256CalculatedValidator {
        async fn emit(&self, msg: ContentSha256Calculated);
    }
}

#[test(tokio::test)]
async fn test_only_near_schedules_are_kept_in_memory() {
    let now = Jst::now();

    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());
    let schedule = |eid: u16, hours| {
        recording_schedule!(
            RecordingScheduleState::Scheduled,
            program!((0, 1, eid), now + Duration::try_hours(hours).unwrap(), "1h"),
            service!((0, 1), "sv", channel_gr!("ch", "ch")),
            recording_options!(format!("{eid}.m2ts"), 0)
        )
    };

    let mut manager = recording_manager!(config.clone());
    manager.add_schedule(schedule(1, 1)).unwrap();
    manager.add_schedule(schedule(2, 48)).unwrap();
    manager.save().await.unwrap();
    manager.rebuild_queue();
    assert_eq!(manager.schedules.len(), 1);
    assert_eq!(manager.query_schedules().await.unwrap().len(), 2);
    assert_matches!(manager.query_schedule((0, 1, 2).into()).await, Ok(_));

    // It's read when it comes near.
    let later = now + Duration::try_hours(25).unwrap();
    manager.fetch(Selection::Near(later)).await.unwrap();
    assert_eq!(manager.schedules.len(), 2);

    // The near one is recorded even if the database cannot be read.
    manager.rebuild_queue();
    connect_database(&config)
        .execute_batch("DROP TABLE schedules")
        .unwrap();
    assert!(manager.fetch(Selection::Near(now)).await.is_err());
    assert!(manager.query_schedules().await.is_err());
    let program_ids = manager.dequeue_next_schedules(now + Duration::try_hours(1).unwrap());
    assert_eq!(program_ids, [(0, 1, 1).into()]);
}

#[test(tokio::test)]
async fn test_scheduled_recording_starts_while_database_is_broken() {
    let temp_dir = TempDir::new().unwrap();
    let config = config_for_test(temp_dir.path());

    // It's prepared a few seconds after the manager starts.
    let start_at = Jst::now() + Duration::try_seconds(PREP_SECS + 3).unwrap();
    let mut manager = recording_manager!(config.clone());
    manager
        .add_schedule(recording_schedule!(
            RecordingScheduleState::Scheduled,
            program!((0, 1, 1), start_at, "1h"),
            service!((0, 1), "sv", channel_gr!("ch", "ch")),
            recording_options!("1.m2ts", 0)
        ))
        .unwrap();
    manager.save().await.unwrap();

    let system = System::new();
    {
        let manager = system.spawn_actor(recording_manager!(config.clone())).await;
        assert!(
            manager
                .call(QueryRecordingRecorders)
                .await
                .unwrap()
                .is_empty()
        );

        let mut events = observe_events(&manager).await;
        connect_database(&config)
            .execute_batch("DROP TABLE schedules")
            .unwrap();

        // Reported when the saving of the started recording fails.  `recording.started` is sent
        // after it succeeds.
        assert_eq!(events.recv().await.unwrap(), "record-broken");
        let content = config.recording.basedir.as_ref().unwrap().join("1.m2ts");
        assert!(content.exists());
    }
}
