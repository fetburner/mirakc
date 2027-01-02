# #142: 番組が移動しても予約を消さない（D11a）

コードは `feat/issue-142-coverage` の 7286d3d9（元は PR #138 の PoC 3bb87a2e）。

## 再現

PR #138 の PoC は、次の場合に予約を `RemovedFromEpg` にした。予約は戻らない。

- 番組が後の segment に移り、移った先の section を受信していない。
- 番組が同じ segment の別の section に移り、その section を受信しておらず、segment に 2 つの
  version の section が混じる。

## 規則

- DB にない番組は、最後の収集が「今の segment 以降のすべての segment」を受信し終えていて、
  番組の開始時刻がその範囲にあるときだけ「消滅した」とする。それ以外は予約に触らない。
  - 対象は EIT[schedule basic] の 0x50（今の segment から）と 0x51（全部）で、
    `last_section_number` まで。
  - segment の section は、同じ version で `segment_last_section_number` までそろっている必要がある。
    version が変わると、その segment は数え直す。
  - 収集の途中で日付が変わると、完全とは扱わない。
- この範囲は DB の `coverage` 表に、番組の保存と同じ transaction で書く（PoC のため schema の
  version は上げていない）。再起動後もそのまま使う。
- 昨日より前の unit は DB からも消す（#135 の移植）。
- 番組の読み出しに失敗したら、開始が 20 秒以内の予約があれば 1 秒後、なければ 10 秒後にやり直す。

## 障害試験

予約は 95 件（x86_64 の VM）。[`faults.py`](faults.py) は予約 1 件の番組を EIT 上で変える
（出力は [`faults.jsonl`](faults.jsonl)）。fixture は番組のない segment の section を作らないため、
空の section を足している（ETSI TS 101 211 4.1.4.2.1）。

| シナリオ | PR #138 で消えた予約 | 今回 | 今回の開始時刻 |
|---|---|---|---|
| 番組が取り消される | 1 | 1 | — |
| 停止中に番組が取り消される | 1 | 1 | — |
| 後の segment に移り、全部を受信 | 0 | 0 | 新しい時刻 |
| 後の segment に移り、移った先が未受信 → 受信 | 1（誤り） | 0 | 古い時刻 → 新しい時刻 |
| 同上で、未受信の間に再起動 | 1（誤り） | 0 | 古い時刻 → 新しい時刻 |
| 同じ segment の別の section に移り、未受信 | 1（誤り） | 0 | 古い時刻 |

[#122](https://github.com/fetburner/mirakc/pull/122) の `bench/results/117/faults.py` の障害も流した
（[`faults117.jsonl`](faults117.jsonl)。出力の `d11a` が今回の構成）。section の行が壊れた場合と、
DB が壊れて収集が途中で止まる場合に、D3 は 62 件と 61 件を失敗にし、今回は 0 件だった。

`cargo nextest run --all-features` は 392 件が成功し、clippy も通る。PR #138 の PoC からの差分は、
テストと stub を除いて +182 / -37 行。メモリの状態は、サービスごとに 2 表 × 32 segment の
受信状況が増える。取得の遅延は測っていない。

録画中の予約は番組の更新の対象から外れる（既存の動作のまま。今回の試験では確かめていない）。

## 残る点

- **実際の放送では確かめていない。** 番組のない segment の空の section が、ARIB の放送と
  `mirakc-arib` の出力の両方に含まれることが前提になる。含まれなければ、予約は誤って消えないが、
  取り消された番組の予約も失敗にならずに残る。
- 収集の途中で EIT が更新され、受信済みの segment の間で番組が移ると、消滅と扱う可能性がある
  （version は segment ごとに見ている）。
- 移った先を受信するまで、予約は古い開始時刻のままになる。その時刻が来れば古い時刻で録画を始める。
- 番組の読み出しのやり直し（#106）は単体テストだけで確かめた。
- `main`（JSON 版）と D3 には入れていない。ENOSPC、EIO、日付をまたぐ収集、ARM64 では試していない。
