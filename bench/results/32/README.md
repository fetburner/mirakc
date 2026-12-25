# 障害試験の結果（#32）

`bench/harness/faults.py` の全シナリオを A、A'、B で 1 回ずつ実行した（2026-12-25、x86_64 の仮想マシン）。

| 構成 | commit | 契約どおり | 契約違反 | 判定不能 | 対象外 |
|---|---|---|---|---|---|
| A | `29aabd99b58141c4cde1f32a3e9d47c71e42865d` | 47 | 55 | 0 | 5 |
| A' | `927c299243cb2f53c68c4d4fd73202b29775b42a` | 102 | 0 | 0 | 5 |
| B | `5c34a79ca3655d28632b1f85533c11564c49e3c3` | 89 | 0 | 0 | 18 |

起動時の読み込みを直した B（`9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63`、#72）でも流し直し、同じ結果だった
（契約どおり 89、契約違反 0、判定不能 0、対象外 18）。結果は `*-faults-B-9a242bf-x86_64` にある。

B の設定は #31 の結果から選んだ `journal_mode=WAL`、`synchronous=FULL`、cache 4 MiB。

A' が契約どおりのシナリオで、B の契約違反はない。B の対象外が多いのは、SQLite では `rename` で
ファイルを置き換えないため。

## 再現手順

各構成の commit を release でビルドし、次のように実行する。`--scenario` でシナリオを 1 つに絞れる。
違反の内容は各ディレクトリの `summary.md` と `*.log` にある。

```console
$ python3 bench/harness/faults.py --binary <mirakc> --label A --scenario 'schedule/add/write-eio' --verbose
$ python3 bench/harness/faults.py --binary <mirakc> --label B --storage sqlite \
    --sqlite journal-mode=wal --sqlite synchronous=full --sqlite cache-size=4194304
```

## outbox は要らない

- 成功のイベントは commit の後にだけ出る。
- 契約では SSE のイベントを再送しない。切断や再起動のあとは、API を取り直せば確定した状態になる。
  `sse-reconnect`（録画の停止中に切断した場合）は、A' と B で契約どおりだった。
- イベントをすべて受け取らないと動けない利用者は、契約に含まれていない。そういう利用者を想定する
  ことになったら、outbox を考え直す。

## この結果から言えないこと

電源断への耐性は試していない。

## シナリオごとの合否

| scenario | A | A' | B |
|---|---|---|---|
| schedule/add/write-enospc | 契約違反 | 契約どおり | 契約どおり |
| schedule/add/write-eio | 契約違反 | 契約どおり | 契約どおり |
| schedule/add/fsync-enospc | 契約違反 | 契約どおり | 契約どおり |
| schedule/add/fsync-eio | 契約違反 | 契約どおり | 契約どおり |
| schedule/add/rename-enospc | 契約違反 | 契約どおり | 対象外 |
| schedule/add/rename-eio | 契約違反 | 契約どおり | 対象外 |
| schedule/delete/write-enospc | 契約違反 | 契約どおり | 契約どおり |
| schedule/delete/write-eio | 契約違反 | 契約どおり | 契約どおり |
| schedule/delete/fsync-enospc | 契約違反 | 契約どおり | 契約どおり |
| schedule/delete/fsync-eio | 契約違反 | 契約どおり | 契約どおり |
| schedule/delete/rename-enospc | 契約違反 | 契約どおり | 対象外 |
| schedule/delete/rename-eio | 契約違反 | 契約どおり | 対象外 |
| schedule/clear/write-enospc | 契約違反 | 契約どおり | 契約どおり |
| schedule/clear/write-eio | 契約違反 | 契約どおり | 契約どおり |
| schedule/clear/fsync-enospc | 契約違反 | 契約どおり | 契約どおり |
| schedule/clear/fsync-eio | 契約違反 | 契約どおり | 契約どおり |
| schedule/clear/rename-enospc | 契約違反 | 契約どおり | 対象外 |
| schedule/clear/rename-eio | 契約違反 | 契約どおり | 対象外 |
| schedule/delete-tag/write-enospc | 契約違反 | 契約どおり | 契約どおり |
| schedule/delete-tag/write-eio | 契約違反 | 契約どおり | 契約どおり |
| schedule/delete-tag/fsync-enospc | 契約違反 | 契約どおり | 契約どおり |
| schedule/delete-tag/fsync-eio | 契約違反 | 契約どおり | 契約どおり |
| schedule/delete-tag/rename-enospc | 契約違反 | 契約どおり | 対象外 |
| schedule/delete-tag/rename-eio | 契約違反 | 契約どおり | 対象外 |
| schedule/delete-history/write-enospc | 契約違反 | 契約どおり | 契約どおり |
| schedule/delete-history/write-eio | 契約違反 | 契約どおり | 契約どおり |
| schedule/delete-history/fsync-enospc | 契約違反 | 契約どおり | 契約どおり |
| schedule/delete-history/fsync-eio | 契約違反 | 契約どおり | 契約どおり |
| schedule/delete-history/rename-enospc | 契約違反 | 契約どおり | 対象外 |
| schedule/delete-history/rename-eio | 契約違反 | 契約どおり | 対象外 |
| schedule-kill/add/before-write | 契約どおり | 契約どおり | 契約どおり |
| schedule-kill/add/before-rename | 契約どおり | 契約どおり | 契約どおり |
| schedule-kill/add/after-rename | 契約どおり | 契約どおり | 契約どおり |
| schedule-kill/delete/before-write | 契約どおり | 契約どおり | 契約どおり |
| schedule-kill/delete/before-rename | 契約どおり | 契約どおり | 契約どおり |
| schedule-kill/delete/after-rename | 契約どおり | 契約どおり | 契約どおり |
| schedule-kill/clear/before-write | 契約どおり | 契約どおり | 契約どおり |
| schedule-kill/clear/before-rename | 契約どおり | 契約どおり | 契約どおり |
| schedule-kill/clear/after-rename | 契約どおり | 契約どおり | 契約どおり |
| schedule-kill/delete-tag/before-write | 契約どおり | 契約どおり | 契約どおり |
| schedule-kill/delete-tag/before-rename | 契約どおり | 契約どおり | 契約どおり |
| schedule-kill/delete-tag/after-rename | 契約どおり | 契約どおり | 契約どおり |
| schedule-kill/delete-history/before-write | 契約どおり | 契約どおり | 契約どおり |
| schedule-kill/delete-history/before-rename | 契約どおり | 契約どおり | 契約どおり |
| schedule-kill/delete-history/after-rename | 契約どおり | 契約どおり | 契約どおり |
| record-start/fsync-enospc | 契約違反 | 契約どおり | 契約どおり |
| record-start/fsync-eio | 契約違反 | 契約どおり | 契約どおり |
| record-start/rename-enospc | 契約違反 | 契約どおり | 対象外 |
| record-start/rename-eio | 契約違反 | 契約どおり | 対象外 |
| record-stop/fsync-enospc | 契約違反 | 契約どおり | 契約どおり |
| record-stop/fsync-eio | 契約違反 | 契約どおり | 契約どおり |
| record-stop/rename-enospc | 契約違反 | 契約どおり | 対象外 |
| record-stop/rename-eio | 契約違反 | 契約どおり | 対象外 |
| record-stop-kill/record/before-write | 契約違反 | 契約どおり | 契約どおり |
| record-stop-kill/record/before-rename | 契約違反 | 契約どおり | 契約どおり |
| record-stop-kill/record/after-rename | 契約違反 | 契約どおり | 契約どおり |
| record-stop-kill/schedules/before-write | 契約違反 | 契約どおり | 契約どおり |
| record-stop-kill/schedules/before-rename | 契約違反 | 契約どおり | 契約どおり |
| record-stop-kill/schedules/after-rename | 契約どおり | 契約どおり | 契約どおり |
| record-start-kill/record | 契約どおり | 契約どおり | 契約どおり |
| record-start-kill/schedules/before-write | 契約違反 | 契約どおり | 契約どおり |
| record-start-kill/schedules/before-rename | 契約違反 | 契約どおり | 契約どおり |
| record-start-kill/schedules/after-rename | 契約違反 | 契約どおり | 契約どおり |
| recording-process-death | 契約違反 | 契約どおり | 契約どおり |
| record-failure/none | 契約どおり | 契約どおり | 契約どおり |
| record-failure/fsync-enospc | 契約違反 | 契約どおり | 契約どおり |
| record-failure/fsync-eio | 契約違反 | 契約どおり | 契約どおり |
| record-failure/rename-enospc | 契約違反 | 契約どおり | 対象外 |
| record-failure/rename-eio | 契約違反 | 契約どおり | 対象外 |
| rescheduling | 契約違反 | 契約どおり | 契約どおり |
| sse-reconnect | 契約どおり | 契約どおり | 契約どおり |
| record-remove/eio | 契約どおり | 契約どおり | 契約どおり |
| record-remove/enospc | 契約どおり | 契約どおり | 契約どおり |
| record-purge/content-eio | 契約違反 | 契約どおり | 契約どおり |
| record-purge/record-eio | 契約どおり | 契約どおり | 契約どおり |
| record-purge-kill/content | 契約どおり | 契約どおり | 契約どおり |
| record-purge-kill/record | 契約どおり | 契約どおり | 契約どおり |
| record-without-content | 契約どおり | 契約どおり | 契約どおり |
| content-without-record | 契約どおり | 契約どおり | 契約どおり |
| sha256-remove | 契約違反 | 契約どおり | 契約どおり |
| sha256-save/write-enospc | 契約どおり | 契約どおり | 契約どおり |
| sha256-save/write-eio | 契約どおり | 契約どおり | 契約どおり |
| sha256-save/fsync-enospc | 契約どおり | 契約どおり | 契約どおり |
| sha256-save/fsync-eio | 契約どおり | 契約どおり | 契約どおり |
| sha256-save/rename-enospc | 契約どおり | 契約どおり | 対象外 |
| sha256-save/rename-eio | 契約どおり | 契約どおり | 対象外 |
| sha256-kill | 契約どおり | 契約どおり | 契約どおり |
| epg-save/write-enospc | 契約どおり | 契約どおり | 契約どおり |
| epg-save/write-eio | 契約どおり | 契約どおり | 契約どおり |
| epg-save/fsync-enospc | 契約どおり | 契約どおり | 契約どおり |
| epg-save/fsync-eio | 契約どおり | 契約どおり | 契約どおり |
| epg-save/rename-enospc | 契約どおり | 契約どおり | 契約どおり |
| epg-save/rename-eio | 契約どおり | 契約どおり | 契約どおり |
| epg-save-kill/before-write | 契約どおり | 契約どおり | 契約どおり |
| epg-save-kill/before-rename | 契約どおり | 契約どおり | 契約どおり |
| epg-save-kill/after-rename | 契約どおり | 契約どおり | 契約どおり |
| eit-garbage | 契約どおり | 契約どおり | 契約どおり |
| corrupt-schedules | 契約違反 | 契約どおり | 契約どおり |
| database/wal-left | 対象外 | 対象外 | 契約どおり |
| database/checkpoint-kill/write | 対象外 | 対象外 | 契約どおり |
| database/checkpoint-kill/sync | 対象外 | 対象外 | 契約どおり |
| database/corrupt/header | 対象外 | 対象外 | 契約どおり |
| database/corrupt/page | 対象外 | 対象外 | 契約どおり |
| sqlite-example/write-enospc | 契約どおり | 契約どおり | 契約どおり |
| sqlite-example/fsync-eio | 契約どおり | 契約どおり | 契約どおり |
| sqlite-example/kill-before-sync | 契約どおり | 契約どおり | 契約どおり |
| sqlite-example/kill-after-commit | 契約どおり | 契約どおり | 契約どおり |
