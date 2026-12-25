# A (x86_64)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T02:11:20+00:00

契約どおり 47 / 契約違反 55 / 判定不能 0 / 対象外 5

| scenario | verdict | details |
|----------|---------|---------|
| schedule/add/write-enospc | 契約違反 | 201 although the save failed; the change is lost by a restart |
| schedule/add/write-eio | 契約違反 | 201 although the save failed; the change is lost by a restart |
| schedule/add/fsync-enospc | 契約違反 | 201 although the save failed; the change is lost by a restart |
| schedule/add/fsync-eio | 契約違反 | 201 although the save failed; the change is lost by a restart |
| schedule/add/rename-enospc | 契約違反 | 201 although the save failed; the change is lost by a restart |
| schedule/add/rename-eio | 契約違反 | 201 although the save failed; the change is lost by a restart |
| schedule/delete/write-enospc | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete/write-eio | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete/fsync-enospc | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete/fsync-eio | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete/rename-enospc | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete/rename-eio | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/clear/write-enospc | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/clear/write-eio | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/clear/fsync-enospc | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/clear/fsync-eio | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/clear/rename-enospc | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/clear/rename-eio | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete-tag/write-enospc | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete-tag/write-eio | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete-tag/fsync-enospc | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete-tag/fsync-eio | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete-tag/rename-enospc | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete-tag/rename-eio | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete-history/write-enospc | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete-history/write-eio | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete-history/fsync-enospc | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete-history/fsync-eio | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete-history/rename-enospc | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule/delete-history/rename-eio | 契約違反 | 200 although the save failed; the change is lost by a restart |
| schedule-kill/add/before-write | 契約どおり |  |
| schedule-kill/add/before-rename | 契約どおり |  |
| schedule-kill/add/after-rename | 契約どおり |  |
| schedule-kill/delete/before-write | 契約どおり |  |
| schedule-kill/delete/before-rename | 契約どおり |  |
| schedule-kill/delete/after-rename | 契約どおり |  |
| schedule-kill/clear/before-write | 契約どおり |  |
| schedule-kill/clear/before-rename | 契約どおり |  |
| schedule-kill/clear/after-rename | 契約どおり |  |
| schedule-kill/delete-tag/before-write | 契約どおり |  |
| schedule-kill/delete-tag/before-rename | 契約どおり |  |
| schedule-kill/delete-tag/after-rename | 契約どおり |  |
| schedule-kill/delete-history/before-write | 契約どおり |  |
| schedule-kill/delete-history/before-rename | 契約どおり |  |
| schedule-kill/delete-history/after-rename | 契約どおり |  |
| record-start/fsync-enospc | 契約違反 | 201 although the saves failed |
| record-start/fsync-eio | 契約違反 | 201 although the saves failed |
| record-start/rename-enospc | 契約違反 | 201 although the saves failed |
| record-start/rename-eio | 契約違反 | 201 although the saves failed |
| record-stop/fsync-enospc | 契約違反 | success events (record-saved/stopped) although nothing is saved; the record is still `recording` without a recorder; the schedule is still `recording` without a recorder |
| record-stop/fsync-eio | 契約違反 | success events (record-saved/stopped) although nothing is saved; the record is still `recording` without a recorder; the schedule is still `recording` without a recorder |
| record-stop/rename-enospc | 契約違反 | success events (record-saved/stopped) although nothing is saved; the record is still `recording` without a recorder; the schedule is still `recording` without a recorder |
| record-stop/rename-eio | 契約違反 | success events (record-saved/stopped) although nothing is saved; the record is still `recording` without a recorder; the schedule is still `recording` without a recorder |
| record-stop-kill/record/before-write | 契約違反 | the record is still `recording` without a recorder; the schedule is still `recording` without a recorder |
| record-stop-kill/record/before-rename | 契約違反 | the record is still `recording` without a recorder; the schedule is still `recording` without a recorder |
| record-stop-kill/record/after-rename | 契約違反 | the schedule is still `recording` without a recorder |
| record-stop-kill/schedules/before-write | 契約違反 | the schedule is still `recording` without a recorder |
| record-stop-kill/schedules/before-rename | 契約違反 | the schedule is still `recording` without a recorder |
| record-stop-kill/schedules/after-rename | 契約どおり |  |
| record-start-kill/record | 契約どおり |  |
| record-start-kill/schedules/before-write | 契約違反 | the record is still `recording` without a recorder; a record (['recording']) without its schedule |
| record-start-kill/schedules/before-rename | 契約違反 | the record is still `recording` without a recorder; a record (['recording']) without its schedule |
| record-start-kill/schedules/after-rename | 契約違反 | the record is still `recording` without a recorder; the schedule is still `recording` without a recorder |
| recording-process-death | 契約違反 | the record is still `recording` without a recorder; the schedule is still `recording` without a recorder; the record cannot be removed: 400 |
| record-failure/none | 契約どおり |  |
| record-failure/fsync-enospc | 契約違反 | recording.failed although nothing is saved |
| record-failure/fsync-eio | 契約違反 | recording.failed although nothing is saved |
| record-failure/rename-enospc | 契約違反 | recording.failed although nothing is saved |
| record-failure/rename-eio | 契約違反 | recording.failed although nothing is saved |
| rescheduling | 契約違反 | still rescheduling after the EPG update |
| sse-reconnect | 契約どおり |  |
| record-remove/eio | 契約どおり |  |
| record-remove/enospc | 契約どおり |  |
| record-purge/content-eio | 契約違反 | the content remains without its record |
| record-purge/record-eio | 契約どおり |  |
| record-purge-kill/content | 契約どおり |  |
| record-purge-kill/record | 契約どおり |  |
| record-without-content | 契約どおり |  |
| content-without-record | 契約どおり |  |
| sha256-remove | 契約違反 | recording.record-broken for the removed record |
| sha256-save/write-enospc | 契約どおり |  |
| sha256-save/write-eio | 契約どおり |  |
| sha256-save/fsync-enospc | 契約どおり |  |
| sha256-save/fsync-eio | 契約どおり |  |
| sha256-save/rename-enospc | 契約どおり |  |
| sha256-save/rename-eio | 契約どおり |  |
| sha256-kill | 契約どおり |  |
| epg-save/write-enospc | 契約どおり |  |
| epg-save/write-eio | 契約どおり |  |
| epg-save/fsync-enospc | 契約どおり |  |
| epg-save/fsync-eio | 契約どおり |  |
| epg-save/rename-enospc | 契約どおり |  |
| epg-save/rename-eio | 契約どおり |  |
| epg-save-kill/before-write | 契約どおり |  |
| epg-save-kill/before-rename | 契約どおり |  |
| epg-save-kill/after-rename | 契約どおり |  |
| eit-garbage | 契約どおり |  |
| corrupt-schedules | 契約違反 | the unreadable schedules are overwritten |
| database/wal-left | 対象外 | only for a binary which saves to the database |
| database/checkpoint-kill/write | 対象外 | only for a binary which saves to the database |
| database/checkpoint-kill/sync | 対象外 | only for a binary which saves to the database |
| database/corrupt/header | 対象外 | only for a binary which saves to the database |
| database/corrupt/page | 対象外 | only for a binary which saves to the database |
| sqlite-example/write-enospc | 契約どおり |  |
| sqlite-example/fsync-eio | 契約どおり |  |
| sqlite-example/kill-before-sync | 契約どおり |  |
| sqlite-example/kill-after-commit | 契約どおり |  |
