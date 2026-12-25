# B (x86_64)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T09:13:34+00:00

契約どおり 89 / 契約違反 0 / 判定不能 0 / 対象外 18

| scenario | verdict | details |
|----------|---------|---------|
| schedule/add/write-enospc | 契約どおり |  |
| schedule/add/write-eio | 契約どおり |  |
| schedule/add/fsync-enospc | 契約どおり |  |
| schedule/add/fsync-eio | 契約どおり |  |
| schedule/add/rename-enospc | 対象外 | SQLite does not replace files by rename |
| schedule/add/rename-eio | 対象外 | SQLite does not replace files by rename |
| schedule/delete/write-enospc | 契約どおり |  |
| schedule/delete/write-eio | 契約どおり |  |
| schedule/delete/fsync-enospc | 契約どおり |  |
| schedule/delete/fsync-eio | 契約どおり |  |
| schedule/delete/rename-enospc | 対象外 | SQLite does not replace files by rename |
| schedule/delete/rename-eio | 対象外 | SQLite does not replace files by rename |
| schedule/clear/write-enospc | 契約どおり |  |
| schedule/clear/write-eio | 契約どおり |  |
| schedule/clear/fsync-enospc | 契約どおり |  |
| schedule/clear/fsync-eio | 契約どおり |  |
| schedule/clear/rename-enospc | 対象外 | SQLite does not replace files by rename |
| schedule/clear/rename-eio | 対象外 | SQLite does not replace files by rename |
| schedule/delete-tag/write-enospc | 契約どおり |  |
| schedule/delete-tag/write-eio | 契約どおり |  |
| schedule/delete-tag/fsync-enospc | 契約どおり |  |
| schedule/delete-tag/fsync-eio | 契約どおり |  |
| schedule/delete-tag/rename-enospc | 対象外 | SQLite does not replace files by rename |
| schedule/delete-tag/rename-eio | 対象外 | SQLite does not replace files by rename |
| schedule/delete-history/write-enospc | 契約どおり |  |
| schedule/delete-history/write-eio | 契約どおり |  |
| schedule/delete-history/fsync-enospc | 契約どおり |  |
| schedule/delete-history/fsync-eio | 契約どおり |  |
| schedule/delete-history/rename-enospc | 対象外 | SQLite does not replace files by rename |
| schedule/delete-history/rename-eio | 対象外 | SQLite does not replace files by rename |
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
| record-start/fsync-enospc | 契約どおり |  |
| record-start/fsync-eio | 契約どおり |  |
| record-start/rename-enospc | 対象外 | SQLite does not replace files by rename |
| record-start/rename-eio | 対象外 | SQLite does not replace files by rename |
| record-stop/fsync-enospc | 契約どおり |  |
| record-stop/fsync-eio | 契約どおり |  |
| record-stop/rename-enospc | 対象外 | SQLite does not replace files by rename |
| record-stop/rename-eio | 対象外 | SQLite does not replace files by rename |
| record-stop-kill/record/before-write | 契約どおり |  |
| record-stop-kill/record/before-rename | 契約どおり |  |
| record-stop-kill/record/after-rename | 契約どおり |  |
| record-stop-kill/schedules/before-write | 契約どおり |  |
| record-stop-kill/schedules/before-rename | 契約どおり |  |
| record-stop-kill/schedules/after-rename | 契約どおり |  |
| record-start-kill/record | 契約どおり |  |
| record-start-kill/schedules/before-write | 契約どおり |  |
| record-start-kill/schedules/before-rename | 契約どおり |  |
| record-start-kill/schedules/after-rename | 契約どおり |  |
| recording-process-death | 契約どおり |  |
| record-failure/none | 契約どおり |  |
| record-failure/fsync-enospc | 契約どおり |  |
| record-failure/fsync-eio | 契約どおり |  |
| record-failure/rename-enospc | 対象外 | SQLite does not replace files by rename |
| record-failure/rename-eio | 対象外 | SQLite does not replace files by rename |
| rescheduling | 契約どおり |  |
| sse-reconnect | 契約どおり |  |
| record-remove/eio | 契約どおり |  |
| record-remove/enospc | 契約どおり |  |
| record-purge/content-eio | 契約どおり |  |
| record-purge/record-eio | 契約どおり |  |
| record-purge-kill/content | 契約どおり |  |
| record-purge-kill/record | 契約どおり |  |
| record-without-content | 契約どおり |  |
| content-without-record | 契約どおり |  |
| sha256-remove | 契約どおり |  |
| sha256-save/write-enospc | 契約どおり |  |
| sha256-save/write-eio | 契約どおり |  |
| sha256-save/fsync-enospc | 契約どおり |  |
| sha256-save/fsync-eio | 契約どおり |  |
| sha256-save/rename-enospc | 対象外 | SQLite does not replace files by rename |
| sha256-save/rename-eio | 対象外 | SQLite does not replace files by rename |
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
| corrupt-schedules | 契約どおり |  |
| database/wal-left | 契約どおり |  |
| database/checkpoint-kill/write | 契約どおり |  |
| database/checkpoint-kill/sync | 契約どおり |  |
| database/corrupt/header | 契約どおり |  |
| database/corrupt/page | 契約どおり |  |
| sqlite-example/write-enospc | 契約どおり |  |
| sqlite-example/fsync-eio | 契約どおり |  |
| sqlite-example/kill-before-sync | 契約どおり |  |
| sqlite-example/kill-after-commit | 契約どおり |  |
