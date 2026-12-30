# #94（D9）DB の接続と worker の分担の比較

第二段階の PoC。比べる元は `trial-sqlite` の 2ff8da63 に #114 の statement cache（rusqlite の
既定の容量）を足したもので、全構成に同じ cache を使う。

## 比べる構成（EPG の DB。page cache の合計は同じ）

| 名前 | 作り |
|---|---|
| d3 | 今の作り。`db` と `bulk` がそれぞれ writer と reader を持つ（4 接続、4 スレッド） |
| rw | `bulk` をなくし、writer と reader を 1 本ずつ持つ（2 接続） |
| one | 1 接続と、長さに上限のある専用の worker 1 本 |
| blocking | 1 接続を `Mutex` で持ち、`spawn_blocking` で実行する（`worker.rs` を使わない） |
| actor | 1 接続で、API の読み出しも EPG の actor を通す |

journal mode は WAL と rollback journal（DELETE）を、同じ `synchronous` で比べる。

## 判定の基準（測る前に決めた）

今より単純な構成は、次をすべて満たせば採用の候補にする。

1. 動作: 既存のテストが成功し、API の応答が同じ。受け付けた job の完了、rollback、shutdown の
   drain、close の後の拒否を保つ。保てないものと、待ち行列の上限がなくなるかは書く。
2. 単独の応答: 1 件、サービス別、全件の取得の CPU と p50 が、今より 10% を超えて悪化しない。
3. 同時の応答: 全件の取得を繰り返している間の 1 件の取得の p99 が、今の 2 倍以下。
4. 録画: TS の完全性が PASS で、開始の遅れの中央値が今より 10% を超えて悪化しない。
5. メモリ: idle と負荷の後の PSS が、今より 1 MiB を超えて増えない。
6. 単純化: 接続と worker の管理の行数か、同期の箇所が減る。

## 結果

**今より単純な構成は、どれも基準を満たさないので、今の作り（d3）を残す。** 接続を減らすと、
全件を取得している間の 1 件の取得が、p99 で 1.7 ms から 28〜35 ms になる。今の作りは、大きい
読み出しを別の接続（`bulk`）に分けることでこれを防いでいる。

PoC は `poc.patch`（`trial-sqlite` の 2ff8da63 に当てる。ブランチは `feat/issue-94-db-arch`）。
環境変数 `MIRAKC_EPG_DB_ARCH` で構成を選ぶ。テストは 387 件が成功した。

| 基準 | rw | one | blocking | actor |
|---|---|---|---|---|
| 1. 動作 | 合格 | 合格 | 不合格 | 合格 |
| 2. 単独の応答 | 合格 | 不合格 | 不合格 | 不合格 |
| 3. 同時の応答（p99 が 2 倍以下） | 不合格 | 不合格 | 不合格 | 不合格 |
| 4. 録画 | 合格 | 合格 | 合格 | 合格 |
| 5. メモリ | 不合格 | 不合格 | 不合格 | 不合格 |
| 6. 単純化 | 合格（少し） | 合格 | 合格 | 不合格 |

- 基準 1: API の応答は全構成で一致した。`test_arch` で、rollback、始まった write の完了、close、
  close の後の拒否を確かめた。blocking は待っている job の数に上限がなく、呼び出し側がやめると
  順番待ちの write は実行されない（`test_arch_waiting_write`）。今の作りは受け付けた write を
  最後まで実行する。
- 基準 4: どの構成も TS の完全性は PASS。開始の遅れの中央値（36 件）は d3 26.8 ms、rw 27.5、
  one 29.1、blocking 25.8、actor 28.2 ms。
- 基準 6: `rw` は `bulk` の十数行、`one` はさらに reader の分が減る。`blocking` は `worker.rs`
  の 100 行が `blocking.rs` の 51 行になる。`actor` は行も経路も増え、actor の中から
  `ProgramsReader` を呼ぶと deadlock する。

### 主な数値（WAL、3 回の中央値）

| 項目 | d3 | rw | one | blocking | actor |
|---|---|---|---|---|---|
| 1 件の取得の CPU | 112 µs | -1% | -1% | +2% | +7% |
| サービス別の取得の CPU | 711 µs | +8% | +14% | +15% | +18% |
| 全件の取得の CPU | 32.0 ms | +2% | +5% | +8% | +8% |
| 全件の取得中の 1 件の p99 | 1.7 ms | 29 ms | 28 ms | 35 ms | 31 ms |
| 収集中の 1 件の p99 | 424 µs | 601 µs | 543 µs | 629 µs | 434 µs |
| 収集にかかる時間 | 323 ms | 354 ms | 349 ms | 364 ms | 336 ms |
| idle の PSS | 24.0 MiB | 23.8 | 25.9 | 25.4 | 25.4 |
| 負荷の後の PSS | 51.4 MiB | 88.7 | 91.4 | 72.3 | 90.7 |
| 同、mmap threshold を固定 | 26.1 MiB | 25.7 | 27.8 | 27.6 | 27.5 |
| idle のスレッド数 | 12 | 10 | 9 | 8 | 8 |

- rollback journal（DELETE）でも傾向は同じ。全件の取得中の p99 は d3 が 1.8 ms、他は 31〜36 ms。
  どの構成でも `database is locked` は出なかった。
- 256 MiB の cgroup でも全構成が完走し、OOM はなかった（30 回）。

### 負荷の後のメモリ

構成による PSS の差の大部分は、glibc の確保の仕方による。`MALLOC_MMAP_THRESHOLD_=131072` で
大きい確保を常に `mmap` にすると、全構成が 26〜28 MiB になる。今の作りでも 51 MiB から 26 MiB
に減るので、接続の分担とは別に検討する価値がある。**この設定での応答の速さは測っていない。**
固定しない場合の負荷の後の PSS は回ごとのばらつきが大きく、d3 以外は 70〜110 MiB の間で変わる。

### 他の crate

tokio-rusqlite 0.11.0 は rusqlite 0.44 に対応するが、コードを読むと、待ち行列に上限がなく、
drop ではスレッドの終了を待たない。今の動作を保つには外側に同じ管理が要るので、PoC は作らず
不採用とする。

### 測り方と限界

- x86_64、4 CPU（Xeon 2.3 GHz）、メモリ 15 GB の VM。ARM64 の実機では測っていない。
- `measure.py`、`runs.jsonl`（`memory-mmap.jsonl`、`memory256.jsonl`）。`python3 summarize.py
  runs.jsonl`。
- 録画との並走は `MIRAKC_EPG_DB_ARCH=<構成> recording.py --storage sqlite --runs 3 --cycles 3
  --duration 20`（同時 4 録画、API の負荷と EPG の更新あり）。要約と開始の遅れを `recording/` に
  置く。WAL だけで測った。
- 最初の計測は、収集の場面が書き換えた DB を戻していなかったので捨て、測り直した。
- fixture は 66 サービス、番組 17,045 件の生成データで、収集は偽の `mirakc-arib` を使う。

### 測っていない案

`bulk` の writer の接続は、開くときにしか使わない。`bulk` を読み取り専用の 1 本にすれば、応答の
作りを変えずに接続とスレッドを 1 つ減らせる見込みがある（コードからの推定）。
