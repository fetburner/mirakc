# #143: 256 MiB の中で録画、EPG の更新、API を同時に行う

## 結果

- **`main`（JSON 版）は 3 回とも OOM で止まった。** 起動から 32〜43 秒で、1 周目の録画を始めた直後に
  ログが途切れた。
- D3 と D11a の 4 接続は 3 回とも基準を満たした。
- **D11a の単一接続は 3 回とも基準を満たしたが、メモリの余裕がほとんどない。** mirakc の anon は
  約 230 MiB で、4 接続の約 2.2 倍だった。
- D11a の 2 接続は同じくらいのメモリを使い、3 回中 2 回で 1 件の取得の p99 が基準を超えた
  （211 ms と 594 ms、major fault は 945 回と 1556 回）。
- `MALLOC_MMAP_THRESHOLD_=131072` では、SQLite の構成はどれも anon が約 75 MiB になり、全部が
  基準を満たした。`main` も OOM しなくなった（anon は約 230 MiB のまま）。

単一接続を第一候補にする判断（[#139](https://github.com/fetburner/mirakc/pull/139)）は、この負荷の
メモリでは 4 接続より不利である。#139 の録画試験の peak RSS は約 105 MiB で、全件の取得を同時に
行っていなかった。差が環境変数で消えることから、使用中のデータではなく glibc の allocator が
保持しているメモリだと推測する（原因は調べていない）。

## 256 MiB、既定の allocator（各 3 回、[`limit256.jsonl`](limit256.jsonl)）

anon と PSS は 3 回の最大値の中央値、ほかは 3 回の中で最も悪い値。

| 構成 | 合格 | anon / PSS (MiB) | ID 指定 p99 | サービス別 p99 | 全件 p50 / p99 | 収集の最大 | 録画の開始の遅れの最大 |
|---|---|---|---|---|---|---|---|
| main | 0/3（OOM） | 253 / 233 | — | — | — | 431 ms | — |
| D3 | 3/3 | 104 / 79 | 16 ms | 10 ms | 43 / 85 ms | 682 ms | 104 ms |
| D11a 4 接続 | 3/3 | 103 / 80 | 20 ms | 20 ms | 46 / 93 ms | 749 ms | 102 ms |
| D11a 2 接続 | 1/3 | 230 / 213 | 594 ms | 599 ms | 98 / 1419 ms | 4.3 s | 233 ms |
| D11a 単一接続 | 3/3 | 232 / 212 | 34 ms | 32 ms | 46 / 93 ms | 594 ms | 239 ms |

- OOM した `main` 以外の録画は、すべて `finished`、欠落と重複は 0、SHA-256 は一致した。
- `database is locked` は 0 件。D11a 2 接続の 1 回で、`Failed to save err=The database is closed` が
  ログに 1 行出た（調べていない）。

## 対照

[`mmap256.jsonl`](mmap256.jsonl)（256 MiB、`MALLOC_MMAP_THRESHOLD_=131072`、各 2 回）と
[`nolimit.jsonl`](nolimit.jsonl)（制限なし、各 1 回）。

| 構成 | mmap 指定の anon (MiB) | 同 CPU (s) | 制限なしの anon (MiB) |
|---|---|---|---|
| main | 232 | 76 | 281 |
| D3 | 72 | 60 | 103 |
| D11a 4 接続 | — | — | 103 |
| D11a 2 接続 | 75 | 62 | 219 |
| D11a 単一接続 | 77 | 61 | 223 |

## 条件

- x86_64、4 CPU の VM、ext4 系のディスク、cgroup v1、swap なし。mirakc と子プロセス（Python の
  tuner など、約 42 MiB）を同じ cgroup に入れた。
- 1 回は新しいプロセスで、録画なし 30 秒の後に、4 本 × 60 秒の録画を 3 周。ライブ配信 2 本、10 秒ごと
  の収集、1 秒ごとの予約の追加と削除、record の削除を同時に行う。record は 1000 件、予約は 100 件。
- API は [`run.py`](run.py) で足した。全件の番組を 1 秒の間隔で、ID 指定、サービス別、record の
  一覧と 1 件を 0.1 秒の間隔で取得する。**全件の取得の頻度は実際の利用より高い可能性がある。**
- build: `main` は fb23f444、D3 は 3302b51b、D11a は `feat/issue-143-candidate` の 3fb62643
  （#142 の修正と接続の切り替え）。D11a の DB は D3 が取り込んで作った。
- 基準は [`budgets.md`](budgets.md)、実行は [`matrix.sh`](matrix.sh)、判定は
  [`summarize.py`](summarize.py)。

## していないこと

- ARM64 の実機、SD/eMMC。page cache は落としていない（cold は測っていない）。
- rollback journal との比較、PSI、fsync の回数と checkpoint の時間。
- cgroup の `failcnt` はこの環境では増えないため、使っていない。子プロセスの PSS の最大値は、起動の
  瞬間の子を含むことがあるので参考値とする。
- 予約の時刻で始まる録画の開始の遅れ（この試験は API で録画を始める）。
