# A/A'/B の本計測の結果（#31）

`bench/compare.py` を GitHub Actions の `bench-compare.yml` で実行した（2026-12-25、
run 51735567840、x86_64 と arm64 の 12 job がすべて成功）。

| 構成 | commit | バイナリ x86_64 (bytes) | バイナリ arm64 (bytes) |
|---|---|---|---|
| A | `29aabd99b58141c4cde1f32a3e9d47c71e42865d` | 16,657,984 | 15,038,664 |
| A' | `927c299243cb2f53c68c4d4fd73202b29775b42a` | 16,785,912 | 15,170,192 |
| B | `9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63` | 18,936,952 | 17,152,616 |

## 測定環境

- GitHub の `ubuntu-24.04` と `ubuntu-24.04-arm` の仮想マシン（4 コア）。実機ではない。
- rustc 1.100.1、`cargo build --locked --release`。SQLite 3.55.0（同梱）。
- filesystem は ext4 で、**`nobarrier`、`data=writeback`** で mount されている。評価計画のとおり、
  書き込みを伴う操作の時間（起動、予約の追加と削除、record の削除、録画の開始）は構成の比較に
  使わない。書き込み量と `fsync` の回数は比較できる。
- CPU の型番などは各ディレクトリの `env.json` にある。回によって違うので、同じ job（同じホスト）の
  中の差で判定する。

## ファイル

| ファイル | 内容 |
|---|---|
| `<開始日時>-<構成>-<環境>/` | `env.json`、`summary.md`、`trials.jsonl.gz`（容量のため圧縮した） |
| `tables.md` | 判定、主な値の分布（中央値と最小〜最大）、設定の計測 |
| `aggregate.py` | `tables.md` を作る（`python3 aggregate.py > tables.md`） |

途中で失敗した回には `summary.md` がなく、一覧は `tables.md` の最後にある。

## 判定（B = WAL、`synchronous=FULL`、cache 4 MiB）

- 必須の条件は、この計測と障害試験（[#32](../32/README.md)）の範囲で満たしている。
  録画の整合性は 88 / 88 で合格し、ライブ配信の欠落は 0。
- 劣化の許容値の超過は 1 項目: x86_64、record 10,000 件、256 MiB の `record_by_id` の CPU 時間が
  120 → 140 ms（許容は +12 ms。CPU 時間の刻みは 10 ms）。
- 「判定できない」（回ごとの差の幅が許容値より大きい）項目は多い。
- A' が 5 回そろわず**欠測**（合格にしない）の条件がある: x86_64 の `large-rec`、arm64 の
  `large-rec-writes` と `large-mem256m`。同じ内容の条件は、もう一方の CPU では判定できている。
- `large-rec-mem256m`（record 10,000 件で録画を並走、256 MiB）は、A、A'、B とも 1 回も終わらない。

API の応答は `bench/results/34/api_compare.py` で比べた（予約 1,000 件、record 10,000 件の fixture、
x86_64 の手元の仮想マシン）。予約の一覧の順（文書化済みの違い）を除いて、GET の 24 件は同じだった。

## 256 MiB、record 10,000 件の API の計測が最後まで終わった回数

| CPU | A | A' | B（WAL） |
|---|---|---|---|
| x86_64 | 4/5 | 5/5 | 5/5 |
| arm64 | 3/5 | 2/5 | 2/5 |

## 設定の選び方

`journal_mode=delete` は予約の追加 20 回の `fsync` が 100 回で、A' の 40 回を超える。WAL は 20 回。
WAL の cache の大きさ（1 / 4 / 16 MiB）では時間の差がはっきりしないので、既定の 4 MiB にした。

## それより前の計測

B を直す前の結果は、ここには入れず、結果ブランチに残している。

| run | B の commit | 結果 |
|---|---|---|
| 51587749660（x86_64）、51599715459（arm64） | `2a896fe` | 256 MiB で B のメモリが不足した（#69 で修正） |
| 51652168340 | `5c34a79` | 待機中の PSS が A' より 15〜21 MiB 大きい（#72 で修正） |

256 MiB の必須の条件は、1 回目の結果を見た後で「OOM が起きない」から「完走の回数が A' を
下回らない」に直した（#70）。
