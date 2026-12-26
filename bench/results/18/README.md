# #18 の追加の検証（D7、D4）

判定基準と結果は [docs/sqlite-evaluation.md](../../../docs/sqlite-evaluation.md) の「追加の検証」。
手元の x86_64 の仮想マシン（4 CPU）で測った。番組 10,000 件。

| ファイル | 内容 |
|---|---|
| `d7.jsonl` | mmap 0 / 16 / 64 / 128 MiB × `cache-size` 1 / 2 / 4 / 8 MiB。cold、各 3 回 |
| `d7-limit-256m.jsonl` | 256 MiB の制限をかけた場合。cold と warm、各 3 回 |
| `d7-collect.log` | 収集の時間（`bench/results/75/measure_epg.py`） |
| `d4.jsonl` | 予約の更新の時間。`d4base` は D3、`d4ids` は予約の番組だけを読む変更、`d4` は索引を追加 |
| `a-and-final.jsonl` | A' と、この変更後の構成。cold、各 3 回。`settings` が空の行が A' |

計測スクリプトは、`bench/` のディレクトリを引数に取る。`EPG_SQLITE` は
`cache-size=<バイト>,mmap-size=<バイト>` の形で、測定に使った harness では `config.epg.sqlite` に
反映するように `run.prepare` を差し替えた。

- `measure_d7.py <bench> <mirakc> <out.jsonl>`（`COLD=1`、`LIMIT=<バイト>`）
- `measure_d4.py <bench> <mirakc> <label> <予約の件数> <out.jsonl> [job の回数]`
- `mmap_fault.py <bench> <mirakc>`: 読み出しの失敗を起こしたときの動作
- `api_identity.py <bench> <A' の mirakc> <mirakc>`: 番組の API の一致

この変更後の構成の確認:

- `/api/programs`、`/api/services/{id}/programs`（66 件）、`/api/programs/{id}`（17,045 件）は、
  収集後、EIT 更新後、再起動後のいずれも A' と一致した。
- 収集中の SIGKILL 20 回（`bench/results/75/check_epg.py`）で、`integrity_check` は `ok`、欠けた
  データや壊れたデータはなかった。
