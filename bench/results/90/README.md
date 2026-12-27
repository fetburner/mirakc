# #90〜#94 簡素化の検証の見立て（PoC の前）

`trial-sqlite` の 1c828535 のコードを読んだ判断である。PoC、性能の計測、障害の試験はしていない。
各 issue の受け入れ条件は満たしていないので、issue はどれも終わっていない。

| issue | 見立て | 次にすること |
|---|---|---|
| #90 型付きカラムと制約 | 全体を置き換える利点は小さい。使われていない索引がある | 索引を消す |
| #91 EIT のリングを論理キーに | 利点を見込みにくい | 見送る |
| #92 番組の差分を SQL に | そのままでは書き込みが増える | 見送る |
| #93 services と clocks を DB に | 保存が 1 つの transaction になる利点はある。行数はあまり減らない見込み | 必要なら PoC |
| #94 `tokio-rusqlite` への置き換え | 足りない機能を足すと単純にならない | 置き換えない |

## #90

- `schedules` と `history` は起動時に全件を読み、メモリが正本である。DB の制約を足しても、Rust の
  状態の検査や変更の追跡は消せない。
- `data` の JSON をやめて型付きの列だけにすると、番組とサービスの入れ子を列に対応させる変換が
  増える。
- 問い合わせから使われていない索引がある: `schedules_state`、`schedules_start_at`、
  `schedules_priority`、`schedules_queue`、`history_program_id`、`records_start_time`。
  行を書くときに手入れされるので、消せば書き込みが減る（量は測っていない）。
  `schedules_queue` は B2（[#89](https://github.com/fetburner/mirakc/issues/89)）を採用しないなら
  要らない。消すには schema の版を上げる。

## #91

- 保存の key は `(service_id, unit, segment)` で、メモリのリングの位置と対応する。key だけを日付に
  しても、リングの管理（`update_start_index()`）は収集のために残る。
- メモリ側も置き換えるのは、ARIB の収集の中心部の作り直しになる。

## #92

- 番組の音声は `HashMap` なので、JSON のキーの順序が一定でない。文字列を SQL で比べる条件付き
  UPSERT では、音声が 2 つ以上ある番組が、変わらなくても書き直されうる。現行は、文字列が違うときだけ
  解析して比べて、これを避けている。
- 順序を固定すれば SQL にできるが、番組の型を変える必要がある。
- 現行の `HashMap` は 1 サービスの保存の間だけで、消しても常駐のメモリは変わらない。

## #93

- `services.json`、`clocks.json`、EPG の DB は別々に保存される。途中で止まると食い違いうる。
- 統合すると保存を 1 つの transaction にできる。JSON の読み込みは移行のために残り、メモリの
  キャッシュも残るので、コードはあまり減らない。

## #94

`tokio-rusqlite` 0.11.0（MIT、`rusqlite` 0.44）のソースを読んだ。

| 必要な性質 | 現行の `Worker` | `tokio-rusqlite` |
|---|---|---|
| 上限のある queue（満杯なら待つ） | あり（64） | なし（unbounded） |
| 破棄のときに受け付けた処理を待つ | thread を join する | 待たない |
| thread の名前 | あり | なし |

置き換えると、上限と終了待ちの wrapper が要り、依存に `crossbeam-channel` が増える。現行の
`worker.rs` は約 100 行である。
