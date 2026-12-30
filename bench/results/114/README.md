# #114 Prepared Statement のキャッシュの評価

rusqlite の `cache` feature と `prepare_cached()` で、compile 済みの statement を transaction を
またいで使い回すと、CPU と応答の時間がどれだけ減るかを測る。比べる相手は `trial-sqlite` の
101c810d。

## 判定の基準（測る前に決めた）

次をすべて満たせば採用の候補にする。

1. 動作: 既存のテストが成功する。API の応答が今と同じ。schema が変わった後の再 prepare、
   エラーの後の再利用、接続の close をテストで確かめる。永続化と復旧の契約は変えない。
2. 効果: 実際の経路（HTTP API の 1 件取得、番組の保存、予約と録画の保存、タイムシフトの保存）の
   どれかで、1 操作あたりの CPU 時間か p50 が 10% 以上短くなり、交互に 3 回測ったすべてで
   向きが同じ。
3. 悪化しない: どの経路も、CPU 時間と p50 と p95 の中央値が今より 5% を超えて悪化しない。
4. メモリ: cache に残る statement（`SQLITE_DBSTATUS_STMT_USED` の全接続の合計）が 256 KiB
   以下。API に負荷をかけた後の PSS の増加が 512 KiB 以下、最大の RSS の増加が 1 MiB 以下。
5. 追加の大きさ: バイナリの増加が 100 KiB 以下で、増える依存は `hashlink` とその依存だけ。

容量は、最もよい値との差が 2% 以内になる最小の値を選ぶ。2 を満たさなければ採用しない。
microbenchmark の結果は理由の説明に使い、判定には使わない。

## 結果

**基準を満たすので、採用の候補とする。ただし絶対量は小さい。** 短い操作の CPU は 7〜33% 減るが、
1 操作で数十 µs であり、全番組や record の一覧のように大きい応答は変わらない。

PoC は `poc.patch`（`trial-sqlite` の 101c810d に当てる。ブランチは
`feat/issue-114-stmt-cache`）。テストは 385 件が成功した。

| 基準 | 結果（容量 8） | 判定 |
|---|---|---|
| 1. 動作 | テスト 385 件が成功。API の応答は全構成で一致。schema の変更後、エラーの後、close を追加のテストで確認。transaction と PRAGMA は変えていない | 合格 |
| 2. 効果 | 予約の追加と削除の CPU が -17%、タイムシフトの保存が -33%、1 件の取得が -8〜-11%。どれも 3 回以上の測定ですべて同じ向き | 合格 |
| 3. 悪化しない | API の CPU・p50・p95 は悪化なし。番組の保存は CPU +2.9%（7 回）。3 回の測定では +5.0% だった。録画との並走でも悪化なし | 合格 |
| 4. メモリ | statement は全接続の合計で約 100 KiB（上限の見積り）。idle の PSS +189 KiB、最大 RSS -228 KiB | 合格 |
| 5. 追加の大きさ | バイナリ +36 KiB。増える依存は `hashlink` 0.12.3 だけ | 合格 |

### API（実際の経路）

今との差。構成ごとにサーバーを 1 つずつ起動し、短いリクエストの塊を順不同で交互に送った
（`api.py`、`api.jsonl`、`python3 summarize.py api.jsonl`）。CPU は塊ごとの比の中央値で、3 回分。

| 経路 | 今の CPU | CPU 容量 8 | p50 容量 8 | p95 容量 8 | feature だけの CPU |
|---|---|---|---|---|---|
| `/api/programs/{id}` | 237 µs | -10.8% | -19.6% | -3.6% | +1.0% |
| `/api/recording/records/{id}` | 249 µs | -8.3% | -6.7% | -4.7% | -0.7% |
| `/api/services/{id}/programs` | 876 µs | -6.5% | -3.3% | -8.9% | -3.1% |
| `/api/programs` | 39 ms | -1.6% | -3.1% | -3.7% | -0.3% |
| `/api/recording/records` | 11 ms | -1.2% | -1.4% | -1.5% | +1.0% |
| 予約の追加 | 697 µs | -16.6% | -9.7% | -6.0% | +0.3% |
| 予約の削除 | 480 µs | -17.4% | -12.7% | -7.0% | -1.1% |

### 保存（store の関数を直接呼ぶ）

`bench.patch` の ignore 付きテストを、バイナリを交互にして 7 回（`store.sh`、`store.jsonl`）。
p95 は測っていない。

| 場面 | 今の CPU | 容量 8 | feature だけ |
|---|---|---|---|
| 番組の保存、変更なし（1 サービス） | 999 µs | +2.9% | +7.3% |
| 番組の保存、1% を変更（1 サービス） | 1067 µs | +2.5% | +6.8% |
| タイムシフトの保存（1 チャンク） | 168 µs | -33.0% | +1.8% |
| タイムシフトの record の取得 | 51 µs | -33.1% | -2.9% |

番組の保存は速くならない。呼び出し方を変えていない「feature だけ」のテストバイナリも約 7% 遅いので、
+2.9% は `prepare_cached` ではなくビルドの違いによると考える（推測）。release の API の測定では、
feature だけの差は ±3% 程度だった。

### 容量

接続ごとの定型の SQL は、EPG が writer 7・reader 5、予約と録画が writer 8・reader 4、
タイムシフトが writer 7・reader 2 である。

| 容量 | 結果 |
|---|---|
| 0 | 今より悪い（予約の保存 +7〜10%、タイムシフトの保存 +35%） |
| 4 | 追い出しが起き、保存が今より遅い（番組 +9%、タイムシフト +12%。`store-3rounds.jsonl`） |
| 8、16、32 | ほぼ同じ |

決めておいた規則（最もよい値との差が 2% 以内の最小）では 8 になる。ただし cache に残るのは使った
文だけなので、rusqlite の既定の 16 でもメモリと時間は同じで、文が増えたときの追い出しを避けられる。
**実装するときは既定の 16 のままにすることを勧める。** 容量を指定するコードと、測定用の環境変数
`MIRAKC_SQLITE_STMT_CACHE` は要らなくなる。

### prepare の時間とメモリ

`micro.patch`、`micro.jsonl`。1 文の prepare は 0.3〜7.1 µs、cache から取り出すと約 0.1 µs。
statement のメモリ（`SQLITE_STMTSTATUS_MEMUSED`）の合計は、EPG 26 KiB、予約と録画 38 KiB、
タイムシフト 32 KiB。実際の経路の差は、この時間の和より大きい。リクエストの合間に CPU の cache が
冷えるためと考える（推測、確かめていない）。

### メモリと起動時間

サーバーを 1 つずつ起動し、同じ負荷をかけた（`memory.py`、5 回の中央値、`memory.jsonl`）。
`api.jsonl` の memory の行は、複数のサーバーがバイナリを共有するので判定に使わない。

| | 今 | 容量 8 | 容量 16 |
|---|---|---|---|
| idle の PSS | 22,554 KiB | 22,743 KiB | 22,947 KiB |
| 負荷の後の PSS | 50,777 KiB | 50,591 KiB | 49,659 KiB |
| 最大の RSS | 52,700 KiB | 52,472 KiB | 51,500 KiB |
| 起動 | 253 ms | 252 ms | 244 ms |

256 MiB の cgroup（v1）でも 2 回ずつ流し、OOM はなかった（`memory256.jsonl`）。

### 録画との並走

`bench/harness/recording.py --storage sqlite`。今と PoC（容量 16）を交互に流した。録画の完全性は
すべて PASS で、欠落も余分な packet もない（`recording/`）。

- **負荷あり**（4 本の同時録画、ライブ配信、API、EPG の更新、record の削除。各 7 回）: 録画中と
  録画前の API の p50・p95 の差は -7%〜+2%（6 回の起動の中央値）。録画の開始と停止の遅れは
  同じくらい。開始の API（`start_request`）の p50 は 7.9 ms と 11.3 ms で PoC が長かったが、
  値は 4〜70 ms にばらつくので、次の測定で確かめた。
- **開始だけ**（3 秒の録画を 4 本ずつ、ほかの負荷なし。各 240 回の開始）: `start_request` は
  中央値 5.13 ms と 5.36 ms、p95 15.2 ms と 15.4 ms。差は起動ごとのばらつき（4.8〜6.1 ms）の
  中なので、悪化はないと判断した。

## 測っていないもの

- ARM64 と NAS の実機。
- cache の hit・miss・eviction の回数と、`REPREPARE`・`RUN`・`VM_STEP` の counter。
- 起動直後の 1 回目だけの時間（cold）。
- eager な cache や独自の cache との比較（LRU のままで目的を満たしたので作らなかった）。

## 再現

`trial-sqlite` の 101c810d で release をビルドしたものを baseline、`Cargo.toml` の rusqlite に
`cache` feature だけを足したものを feature、`poc.patch` を当てたものを poc とする。

```console
$ python3 bench/results/114/api.py <baseline> <feature> <poc> > api.jsonl
$ python3 bench/results/114/memory.py <baseline> <feature> <poc> > memory.jsonl
$ python3 bench/results/114/memory.py <baseline> <feature> <poc> --memory-limit 268435456
$ sh bench/results/114/store.sh <dir> > store.jsonl
```

x86_64 のコンテナ（4 core）、SQLite は同梱版。build の option は変えていない。
`recording/` の binary の欄の commit は build の cache に残った古い値で、中身は上に書いた版である。

