# #92 / #136 取り込みの書き方の追試

## 結果

- **条件付きの UPSERT は、`audios` を順序のある型にしないと、変更がなくても書き直す。** 音声が 2 つの
  番組では、今の型（`HashMap`）で 1 回の収集が約 57 MiB を書いた。`BTreeMap` にすると 1 KiB で、
  今の D11a と同じになる。[#140](https://github.com/fetburner/mirakc/pull/140) の「upsert が基準を
  満たす」は、`BTreeMap` への変更を含めて成り立つ。
- 追加、削除、サービスの番組がすべてなくなる場合、全部なくなる場合のどれも、4 通りの書き方の表は
  毎回（各 7 回）一致した。
- 番組を 1% 足す、または 1% 消すだけで、どの書き方も約 115 MiB を書く。後ろの番組の `seq`（並び順の
  番号）がずれて、行が全部書き直されるからである。今の D11a も同じである。
- 1 transaction の最大は、全部の試行で 34 ms 以下だった（基準は 100 ms）。

`BTreeMap` にすると、API の `audios` の順序は component tag の順になる。今は `HashMap` の反復順で、
決まっていないので、順序を当てにする利用者はいないと考える。

## 数値（[`import.jsonl`](import.jsonl)、66 サービス、17,045 番組）

`disk` は checkpoint までを含めた実際の書き込み量（`/proc/self/io` の `write_bytes`）。

| 場面 | 書き方 | `audios` | 時間 (ms) | disk (MiB) |
|---|---|---|---|---|
| 変更なし（音声 2） | current | HashMap | 81 | 0.0 |
| 変更なし（音声 2） | upsert | HashMap | 208 | 57 |
| 変更なし（音声 2） | upsert | BTreeMap | 65 | 0.0 |
| 1% を変更（音声 2） | upsert | BTreeMap | 69 | 2.7 |
| 1% を追加 | upsert | BTreeMap | 302 | 113 |
| 1% を削除 | upsert | BTreeMap | 318 | 118 |

## 収集の流れと段階的な分け方（#136）

今の流れはコードから読んだもので、動かして確かめてはいない。

```
scan-services → sync-clocks → update-schedules
update-schedules: チャンネル（物理チューナーの mux）を 1 つずつ
  チューナーを確保 → section を受けるたびにメモリ上の schedule を更新
  → 終了か timeout でチューナーを解放
  → そのチャンネルのサービスごとに 1 transaction で保存 → ProgramsUpdated
```

- **公開はすでにチャンネルごと・サービスごとである。** 全チャンネルの完了は待たない。mux 単位の受信を
  変える必要はない。
- timeout した収集も保存する。部分的な結果から予約を消さないことは、
  [#142](https://github.com/fetburner/mirakc/pull/146) の「すべて受信したときだけ消滅とする」が担う。
- あるチャンネルの収集がエラーを返すと（チューナーを確保できない場合など）、残りのチャンネルは
  その回では収集されない。直すなら別の変更にする。
- 段階: (1) 流れは変えずに D11a (2) `audios` を `BTreeMap` にして upsert (3) services と clocks を
  DB に移し、時計の取得をサービス単位にする（#93）。最初の PR に収集の流れの変更は入れない。

## 測り方と限界

- `bench.patch` を `feat/issue-142-coverage` の 7286d3d9 に当てる。`BTreeMap` の値は、
  `EpgProgram::audios` の型を変えて同じテストを流した。

  ```sh
  EPG_DB=<D3 が取り込んだ DB> cargo test --release -p mirakc-core bench_import -- --ignored --nocapture
  ```

- 音声が 2 つの番組は、fixture の音声を複製して作った。
- 番組の表の書き方だけを測った。部分的な収集、日跨ぎ、version の混在は、番組の一覧を作る側（Rust、
  どの書き方でも同じ）の問題で、ここでは測っていない（[#146](https://github.com/fetburner/mirakc/pull/146)）。
- 収集と録画を並走させた API の p99 は、upsert では測っていない。SD / eMMC と ARM64 でも測っていない。
