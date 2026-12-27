# SQLite 導入可否の評価計画

親 issue: [#18](https://github.com/fetburner/mirakc/issues/18)、この文書の issue: [#20](https://github.com/fetburner/mirakc/issues/20)

この文書は、実装と計測の前に「何を同じに揃えて比べるか」を固定する。`trial-sqlite` は破棄する
想定のブランチで、main にはマージしない。性能・メモリの劣化をどこまで許すかは、ベースラインを
実測した後で [#25](https://github.com/fetburner/mirakc/issues/25) がこの文書に追記する。

## 比較対象

| ID | バイナリ | 説明 |
|----|----------|------|
| A  | `29aabd99b58141c4cde1f32a3e9d47c71e42865d` | 現行の JSON + in-memory |
| A' | 計測時点の main（commit を記録する） | A に [#13](https://github.com/fetburner/mirakc/issues/13)、[#14](https://github.com/fetburner/mirakc/issues/14)、[#15](https://github.com/fetburner/mirakc/issues/15)、[#17](https://github.com/fetburner/mirakc/issues/17) の対策を入れたもの |
| B  | `trial-sqlite`（commit を記録する） | 録画の予約・履歴・record metadata を SQLite に移したもの。EPG は現行のまま |

- #13・#14・#17 は、B と同じ永続性の契約を JSON でも満たすために入れる。
- #15 は、一覧の実装改善の効果と SQLite の効果を分けるために入れる。
- #16 は EPG だけに関わるので、構成 C/D に進む場合に限り A' の必須項目にする。
- #8、#11、#12 などの既存バグの修正は main に入れ、`trial-sqlite` には main をマージして
  取り込む。A' と B の間で、main 由来の差が出ないようにする（B の計測前に同じ main を取り込む）。
- TS コンテンツは、どの構成でもファイルシステムに置く。

## 永続性の契約

### 共通の前提

- **commit 済み**とは、プロセス死と電源断のどちらの後にも残る状態を指す。
  - JSON: 一時ファイルの `fsync`、`rename`、親ディレクトリの `fsync` がすべて成功した状態。
  - SQLite: WAL で `synchronous=FULL` 以上、または rollback journal で `synchronous=EXTRA`。
    WAL の `NORMAL` と rollback journal の `FULL` は、電源断で直近の commit を失うことがある
    （[PRAGMA synchronous](https://www.sqlite.org/pragma.html#pragma_synchronous)）ので、
    予約・record には使わない。再生成できる EPG には使ってよい。
- 成功応答とイベントは、対象が commit 済みになった後にだけ出す。
- 一度の操作で変わる複数の項目は、再起動後に「全部反映」か「全部未反映」のどちらかに見える。
  ファイルシステム上のコンテンツは DB や JSON と同時には commit できないので、この原則の対象外
  とし、下の表で順序を決める。
- SSE のイベントは再送しない。切断や再起動をまたいだクライアントは、API を取り直せば確定状態に
  追いつける。
- 予約や record を保存したファイルや DB が読めないときは、空の状態で上書きしない。読めなかった
  ことを観測できるようにする。
- commit の成否がわからない失敗（`rename` 後の親ディレクトリの `fsync` 失敗など）では、成功を
  返さない。再起動後は「反映」「未反映」のどちらでもよいが、中途半端な状態にはしない。

### 電源断の扱い

プロセス死（SIGKILL、OOM kill、abort）は [#24](https://github.com/fetburner/mirakc/issues/24) と
[#32](https://github.com/fetburner/mirakc/issues/32) の障害試験で判定する。電源断は SIGKILL では
再現できないので、この 2 つの結果から電源断耐性を主張しない。電源断の列は、実装の同期方法を
コードと syscall の記録（`fsync` / `fdatasync` の対象と順序）で確認して判定する。VM の
ブロックデバイス障害注入を用意できる場合は別 issue で扱う。

### 操作ごとの契約

「失敗時」は、書き込み・同期・rename・DB の commit が `ENOSPC` や `EIO` で失敗した場合を指す。

| 操作 | 成功時に残るもの | 失敗時の応答 | プロセス死からの再起動後 | 電源断からの再起動後 |
|------|------------------|--------------|--------------------------|----------------------|
| 予約の追加（`POST /api/recording/schedules`） | 応答（201）の時点で予約が commit 済み | 5xx。予約は一覧にもキューにも残らず、再試行が 409 にならない | 201 を返した予約はある。5xx を返した予約はない。応答前に死んだ予約はどちらか一方 | プロセス死と同じ |
| 予約の削除（個別・タグ・全件） | 応答（200）の時点で削除が commit 済み | 5xx。予約は残り、録画中なら録画を止めない。タグ・全件は全部残る | 200 を返した削除は復活しない。一括削除が一部だけ反映されることはない | プロセス死と同じ |
| 予約履歴の削除 | 応答（200）の時点で削除が commit 済み | 5xx。履歴は残る | 200 を返した削除は復活しない | プロセス死と同じ |
| 手動の録画開始（`POST /api/recording/recorders`） | 応答（201）の時点で予約と `recording` の record が commit 済み | 5xx。録画を始めず、予約も record も残さない | 予約と record の片方だけがある状態にならない。recorder のない `recording` は起動時に失敗へ倒す（[#8](https://github.com/fetburner/mirakc/issues/8)） | プロセス死と同じ |
| 予約による録画の開始 | `recording.started` と `recording.record-saved` の時点で、予約の状態と record が commit 済み | **録画は続ける**。成功のイベントは出さず、`recording.record-broken` とエラーログで観測できる。保存は後で再試行する | 同上。コンテンツは残す | プロセス死と同じ |
| 録画の終了（成功） | `recording.record-saved`（`finished`）と `recording.stopped` の時点で、record と予約の履歴への移動が commit 済み | コンテンツは残す。成功のイベントは出さず、`recording.record-broken` とエラーログで観測できる。保存は後で再試行する | record と予約の状態が食い違わない。commit 前に死んだ場合は起動時の照合で失敗扱いにする。コンテンツは消さない | プロセス死と同じ |
| 録画の失敗（開始できない・パイプライン異常・I/O エラー） | `recording.failed` の時点で、予約の状態と理由（record があれば record も）が commit 済み | 同上。`recording.failed` は commit できるまで出さない | 同上。失敗した予約が `recording` に戻らない | プロセス死と同じ |
| EPG・放送情報による予約の更新（時刻変更、EPG からの削除、期限切れ、チューナー待ち） | `recording.rescheduled` / `recording.failed` の時点で変更が commit 済み | メモリ上の新しい状態で録画の判断を続ける。イベントは保存できるまで出さず、保存を再試行する | 変更前か変更後のどちらか。EPG と放送情報から同じ状態に収束し、録画キューに戻る | プロセス死と同じ |
| record の削除（`purge` なし） | 応答の `recordRemoved: true` と `recording.record-removed` の時点で削除が commit 済み | record は残り、`recordRemoved: true` を返さない | `true` を返した削除は復活しない | プロセス死と同じ |
| record の削除（`purge=true`） | コンテンツ（とログ）を先に消し、その後で record の削除を commit する | コンテンツを消せない、または record の削除を commit できないときは record を残す。同じ要求の再試行で完了できる | 「record はあるがコンテンツがない」はあり得る（再試行で消せる）。「コンテンツはあるが record がない」は作らない | プロセス死と同じ |
| SHA-256 の反映 | `recording.content-sha256-calculated` の時点で record の値が commit 済み。record が残っている場合だけ更新する | イベントを出さない。`sha256` が `null` のまま残り、次の起動時に計算し直す | 値があるか `null` かのどちらか。`null` なら計算し直す。削除済みの record は復活せず、`record-broken` も出ない（[#11](https://github.com/fetburner/mirakc/issues/11)） | プロセス死と同じ |
| EPG の保存（services / clocks / EIT） | 応答もイベントも保存の完了を約束しない | エラーログを出し、直前に保存できた内容を残す。メモリ上の EPG は使い続ける | 直前に保存できた内容か、今回の内容のどちらか。壊れたファイルを残さない | 直近の保存は失われてよい（次の収集で再生成する）。壊れて起動できない状態にはしない |

「保存は後で再試行する」の再試行の間隔や回数は、実装する issue
（[#13](https://github.com/fetburner/mirakc/issues/13)、[#17](https://github.com/fetburner/mirakc/issues/17)、
[#29](https://github.com/fetburner/mirakc/issues/29)）で決める。

A はこの契約を満たす前提ではない。A の違反は #24 の結果に「契約違反」として記録し、比較の起点に
する。A' と B は全行を満たすことを合格の条件にする。

## PoC の SQLite の設定と DB の置き場所

予約、予約の履歴、record は `<recording.basedir>/mirakc.sqlite3` に置く（[#28](https://github.com/fetburner/mirakc/issues/28)、
[#29](https://github.com/fetburner/mirakc/issues/29)）。
JSON の `schedules.v1.json` は取り込むときに読むだけで、書かない。`basedir` を指定しない場合は
保存しない。
録画キューは DB から読まず、これまでどおりメモリ上の `BinaryHeap` で持つ。予約はすべてメモリに
あり、DB の保存に失敗しても録画の判断を続ける必要があるためである。

予約と record の変更は 1 つのトランザクションで保存し、イベントは commit の後に送る。
`records-dir` は records API を有効にする指定で、`*.record.json` は取り込むときに読むだけで
書かない。
一覧で返す content のサイズと有無は、これまでどおり要求のたびに `stat` で調べる。

SQLite の呼び出しは専用の thread で行う。書き込みは 1 本の接続を持つ thread にまとめ、読み取りは
別の thread の接続を使う（[#27](https://github.com/fetburner/mirakc/issues/27)）。比較のために、
次の値を config で変えられる。実際の値は DB を開くときにログに出る。

```yaml
sqlite:
  journal-mode: wal      # wal | delete（rollback journal）
  synchronous: full      # normal | full | extra
  cache-size: 4194304    # 全接続の page cache の合計（バイト）
  mmap-size: 0           # 1 接続が mmap する最大のバイト数。0 は mmap を使わない
```

「電源断の扱い」の条件を満たさない組み合わせ（`wal` の `normal`、`delete` の `normal` / `full`）
では警告を出す。

WAL では、`fdatasync` で失敗した commit の frame が WAL に残る。DB を開いている間は無視されるが、
その直後にプロセスが終了すると、次の起動の recovery で反映される。失敗を返した削除や録画開始が
戻るので、commit に失敗したら何も変えない書き込みを行い、残った frame を上書きする。上書きの前に
終了した場合は戻る。commit の成否がわからない失敗の扱い（「共通の前提」）に当たる。rollback
journal ではこの問題は起きない。

DB はローカルの filesystem に置く。WAL はネットワーク filesystem では使えず
（[WAL](https://www.sqlite.org/wal.html)）、rollback journal でも NFS などのファイルロックが正しく
働かないと DB が壊れる（[SQLite Over a Network](https://www.sqlite.org/useovernet.html)）。
Kubernetes の PVC は、裏側がネットワーク共有（NFS など）のものを使わない。

## JSON の取り込みと起動時の照合

[#30](https://github.com/fetburner/mirakc/issues/30)。起動のたびに、まだ取り込んでいない
`schedules.v1.json` と `*.record.json` を DB に取り込む。

- 1 回の起動で見つかったファイルは 1 つのトランザクションで取り込む。途中で終了した場合は、次の
  起動で最初からやり直す。
- 取り込んだファイル名は DB に残し、同じ名前のファイルは二度と取り込まない。DB から削除した
  record は戻らない。
- 読めないファイルは取り込まず、パスと件数を警告に出す。直せば次の起動で取り込む。
- record ID と content のパスは変えない。JSON のファイルは変更も削除もしない。

取り込みの後、recorder の居ない `recording` の予約と record を失敗にする
（[#8](https://github.com/fetburner/mirakc/issues/8)）。records API が有効な場合は、content の
ない record と、record のない `basedir` 内のファイルを警告に出す。何も削除しない。

JSON を読み書きする構成との違いは次のとおり。

- 壊れた record を ID で取得すると、JSON の構成は 500、B は 404 を返す。一覧はどちらも含まない。
- 再起動後の予約の一覧は、JSON の構成はファイルの順、B は番組 ID の順になる。内容は同じである。
- 起動のたびに `basedir` を走査する（別の thread で行い、完了を待たない）。
- B の性能は、取り込みが済んだ状態から測る。

## 本採用する場合の移行と downgrade

PoC では実装しない。本採用する場合の方針と、残る課題を記す。

### 移行

- 取り込みは PoC と同じく、起動時に自動で 1 回だけ行う。
- DB を開けない場合と取り込みに失敗した場合は、起動を中止する。PoC はエラーを出して起動を
  続けるので、利用者には予約と record が消えたように見える。
- 取り込んだ JSON は、利用者が確認して削除するまで残す。残っている JSON は古くなるので、
  そのことを起動時のログと文書で知らせる。
- 壊れた JSON がある場合は、パスを一覧にして知らせる。起動は続ける。

### downgrade

取り込みの後の変更は DB にしかないので、バイナリを戻すだけでは失われる。JSON の構成に戻すと、
取り込みの時点の内容になる。DB で削除した record は content がない状態で再び現れ、DB で増えた
record の content はどの record にも属さないファイルになる。

戻すには、mirakc を止めた状態で DB を JSON に書き戻すサブコマンドが必要になる。

1. 予約と履歴を `schedules.v1.json` に、record を `<ID>.record.json` に書き出す。DB の `data`
   列は JSON の構成と同じ形式なので、変換は要らない。
2. DB にない record の JSON は削除する。
3. すべて書き終えてから、DB のファイル（`mirakc.sqlite3*`）を別の名前にする。残すと、もう一度
   本採用のバイナリに上げたときに、古い DB が使われ、JSON の構成で行った変更が取り込まれない。

残る課題:

- 書き戻しを途中で失敗したときに、元の JSON と混ざらないようにする方法（別のディレクトリに
  書いてから入れ替えるなど）。
- DB が壊れて開けない場合は書き戻せない。バックアップの方法を別に決める必要がある。
- records API が無効な状態で取り込んだ環境では、`*.record.json` は取り込まれていない。

## 測定条件

### 環境

- 基準は x86_64。Linux、ローカル filesystem（ext4 を基本）で測る。ARM64 実機は
  [#33](https://github.com/fetburner/mirakc/issues/33) で扱う。
- 試行ごとに次を記録する: CPU の型番とコア数、メモリ量、カーネル、ディストリビューション、
  filesystem と mount options、ストレージの種類（SSD / HDD / SD / eMMC / 仮想ディスク）、
  仮想化の有無、rustc の版、ビルド profile、バイナリの commit、SQLite の版と compile options。
- `nobarrier` のように同期を弱める mount option がある環境では、書き込みを伴う操作の時間を比較に
  使わない（`fsync` の費用が実機と違う）。
- バイナリは全構成とも `cargo build --locked --release` で、同じ toolchain からビルドする。
- メモリは「制限なし」と「cgroup の `memory.max` = 256MiB」の 2 条件。
- 共有ホストの仮想マシンで測った値は、絶対値を実機の性能として扱わず、同じ日に同じホストで
  交互に測った構成間の比較にだけ使う。

### cold と warm

- **cold**: mirakc のプロセスを起動し直し、直前に `sync` してから page cache を落とす
  （`/proc/sys/vm/drop_caches` に `3`）。落とせない環境では cold と呼ばず「プロセス再起動のみ」
  と記録する。
- **warm**: 同じプロセスで、対象の操作を 100 回流した後に測る。

### 回数と集計

- 起動時間など 1 試行で 1 値の項目は、1 回の実行で 10 試行。
- API など分布を取る項目は、1 回の実行で 1,000 要求以上。
- どちらも独立した実行を 5 回繰り返す。
- 構成は A → A' → B → A → … の順に交互に実行し、時間帯による偏りを減らす。
- 実行ごとに p50 / p95 / p99 / max を出し、5 回の中央値と最小〜最大をばらつきとして示す。
  試行を外れ値として除かない。失敗した試行は件数と理由を残す。
- syscall の計数（`fsync`、`open`、`stat`）は時間の計測を遅くするので、別の実行に分ける。
- 取れなかった項目は欠測と書き、0 にしない。

### raw results の形式と置き場所

`trial-sqlite` の `bench/results/<issue 番号>/<開始日時 UTC>-<構成>-<環境名>/` に置く。

| ファイル | 内容 |
|----------|------|
| `env.json` | 上の環境情報、実行コマンド、fixture の seed・件数・基準時刻 |
| `trials.jsonl` | 1 行 1 試行。`scenario`、`metric`、`value`、`unit`、`run`、`trial` |
| `summary.md` | 集計表 |

大きい syscall の生ログなどはコミットせず、集計値だけを `trials.jsonl` に入れる。

## 許容値

[#25](https://github.com/fetburner/mirakc/issues/25)。B が A' よりどこまで悪くてもよいかを、本計測の
結果を見る前に決める。A との比較は併記するが、合否には使わない。

この値は、DS920+ の予備計測（[#31 のコメント](https://github.com/fetburner/mirakc/issues/31)）の
後で書いた。予備計測の結果には合わせていない。バイナリサイズの増加は
[#26](https://github.com/fetburner/mirakc/issues/26) で測定済みである。

### 必須の条件

1 つでも満たさなければ、性能の値にかかわらず不合格とする。

- 録画の整合性の判定がすべて合格で、content の packet の欠落・重複がない。
- A' が契約どおりの障害シナリオで、B が契約違反にならない（[#32](https://github.com/fetburner/mirakc/issues/32)）。
- API の応答が、文書化した違い以外は A' と同じである。
- メモリを 256 MiB に制限した条件で、最後まで計測できた回数が A' を下回らない（CPU の種類と計測の
  条件ごと）。A' が終わらなかった回の性能の値は比べられないので、欠測でも不合格にしない。

この条件は、本計測の結果を見た後で直した。はじめは「OOM が起きない」だったが、record 10,000 件では
A' も最後まで終わらない回があり、B を A' と比べられなかった。

### 劣化の許容値

| 項目（metric） | B の許容範囲 | 根拠 |
|----------------|--------------|------|
| ピーク RSS、idle の PSS（`peak_rss`、`pss`） | A' + 8 MiB 以下 | page cache の既定値 4 MiB と、SQLite の code と接続の分 |
| バイナリサイズ（`env.json`） | A' + 3 MiB 以下 | 同梱する SQLite の分 |
| 起動からデータが返るまで（`data_ready`） | A' の 1.2 倍以下、または差が 200 ms 以下 | 起動は頻繁ではない |
| API の応答時間の p99（`latency`） | A' の 1.2 倍以下、または差が 5 ms 以下 | 数 ms の差は利用者にわからない |
| CPU 時間（`cpu_ms`） | A' の 1.1 倍以下 | 組込み環境で常に動く |
| 保存の書き込み量と `fsync` の回数（`file_write_bytes`、`syscall_fsync`） | A' 以下 | 減らないなら移行する理由にならない |
| 録画の開始の遅れ（`start_delay`） | p50 が A' + 50 ms 以下、max が A' + 200 ms 以下 | 番組の先頭が欠ける |
| 録画の末尾（`stop_delay`。負なら末尾がない） | p50 が A' - 100 ms 以上 | 番組の末尾が欠ける |
| ライブ配信の欠落（`lost_packets`） | A' 以下 | 保存の処理が配信を妨げない |

### 判定の方法

- B は、設定の計測で選んだ 1 つの設定を使う。
- CPU の種類、record と予約の件数、メモリの条件ごとに、各回の中で B と A' の差を出し、5 回の差の中央値で
  判定する。回によって測るホストが違ってもよい。
- 回ごとの差の幅（最小から最大）が許容値より大きい項目は、「判定できない」とする。
- 測れなかった項目は欠測とし、合格にしない。

## C/D の要否

待機中のメモリは EPG が大半を占め、上の基準（支配的なら C/D の sub issue を起票する）に当たるので、
[#74](https://github.com/fetburner/mirakc/issues/74)（C）と
[#75](https://github.com/fetburner/mirakc/issues/75)（D）を起票した。根拠は
[SQLite の採否と採用範囲](sqlite-decision.md#epg構成-c--d) にある。

構成 C の保存の形式と結果は [`bench/results/74/`](../bench/results/74/README.md) にある。D の結果は [`bench/results/75/`](../bench/results/75/README.md) にある。

## 途中で打ち切る条件

次のどれかに当たった時点で、残りの作業を止めて理由を #18 に書く。

1. 対応ターゲット（`cross-build.yml` の 9 つと `docker/` の Debian / Alpine）のどれかで SQLite を
   ビルドできず、回避策もない（[#26](https://github.com/fetburner/mirakc/issues/26)）。
2. ベースライン（[#25](https://github.com/fetburner/mirakc/issues/25)）で録画側の保存と一覧に
   改善の余地がなく、整合性（#17）も JSON のままで契約を満たせる見通しが立つ。
3. SQLite のサイズ増が #25 で決める許容値を超える。
4. B が、A' の通る障害シナリオで契約違反になり、直せない。

macOS は CI で公式にはサポートされていない（`continue-on-error`）ので、macOS だけのビルド失敗は
打ち切りの理由にせず、記録する。

## 追加の検証の判定基準（D7、D4）

[#18](https://github.com/fetburner/mirakc/issues/18) の追加検証のうち D7 と D4 の基準。結果を見る前に
定めた。測定は手元の x86_64 の仮想マシンなので、採否の案にとどめ、実機（#33）で確かめる。

### D7: mmap と page cache の大きさ

D3 の同じバイナリで、EPG の DB の設定だけを変える。`mmap-size` は 0 / 16 / 64 / 128 MiB、
`cache-size`（EPG の DB の全接続の合計）は 1 / 2 / 4 / 8 MiB。基準は `mmap-size` 0、
`cache-size` 2 MiB（今の既定）。

- **mmap を既定にする案にする条件**: 再起動後の PSS、API を呼んだ後の cgroup の memory.peak、
  番組の API の p99 のどれかが 10% 以上改善し、他が許容値（PSS +8 MiB、p99 は 1.2 倍以内か +5 ms
  以内）を超えて悪化しないこと。満たしても、mmap した領域の I/O エラーはプロセスの終了になるので、
  その挙動を併記して判断を仰ぐ。
- **cache-size の選び方**: 番組の API の p99 と収集の時間が、最も良い値の 1.2 倍以内か +5 ms 以内に
  収まる最も小さい値。

### D4: 録画の制御に必要な値だけをメモリに置く

D3 に、番組 ID ごとの開始時刻と長さの索引をメモリに持たせ、EPG の更新で予約を直すときは索引を
使う。D3 と比べる。

- **必須**: 録画のテストがすべて通る。DB の読み出しに失敗しても放送時刻の変更が予約に反映される。
  番組の API が A' と同じ。収集中の SIGKILL 100 回で不一致がない。TS の欠落と重複がない。
- **資源**: 再起動後の PSS が D3 + 2 MiB 以下。録画と並走したときのピーク RSS が 150 MiB 以下。
  API の p99 が D3 の 1.2 倍以内か +5 ms 以内。
- **効果**: 予約 1,000 件で、EPG の更新で予約を直す処理の時間が D3 の半分以下。満たさなければ、
  二重に持つ複雑さに見合わないので採用しない。

## 追加の検証の結果（D7、D4）

生データと計測スクリプトは `bench/results/18/`。いずれも手元の x86_64 の仮想マシン（4 CPU）で、
番組 10,000 件。値は 3 回の中央値（収集の時間だけ 2 回）。

### D7: mmap と page cache の大きさ

page cache を落としてから再起動した場合。単位は MiB と ms。

| mmap / cache | 再起動後の PSS | API 後の PSS | API 後の cgroup peak | `/api/programs` p99 | 収集の時間 | 収集中の peak RSS |
|---|---:|---:|---:|---:|---:|---:|
| 0 / 1 | 18.4 | 38.9 | 100.2 | 47.9 | 382、398 | 99 |
| 0 / 2（基準） | 19.1 | 39.4 | 100.3 | 49.7 | 390、426 | 100 |
| 0 / 4 | 20.0 | 40.2 | 101.5 | 49.6 | 389、408 | 101 |
| 0 / 8 | 22.2 | 42.6 | 103.7 | 51.1 | 402、484 | 105 |
| 16 / 2 | 35.0 | 55.2 | 100.7 | 49.8 | - | - |
| 64 / 2 | 74.9 | 95.1 | 100.4 | 42.2 | 373、543 | 230 |
| 128 / 2 | 75.8 | 96.0 | 102.3 | 41.7 | - | - |

- `programs/{id}` の p99 は全条件で 1 ms 未満、`services/{id}/programs` は 2 ms 未満だった。
- cold の major fault は mmap なしが約 200、64 MiB 以上が約 410。読み出し量はほぼ同じ。
- 256 MiB の制限をかけた cold と warm でも傾向は同じで、OOM はなかった。
- DB のファイルを途中で切り詰めて読み出しの失敗を起こすと、mmap なしは API が 500 を返して
  動き続け、mmap ありはプロセスが SIGBUS で終了した。録画も同じプロセスなので止まる。

判定:

- **mmap は使わない。** `/api/programs` の p99 は 64 MiB 以上で約 15% 改善するが、PSS が
  +16 MiB（16 MiB）から +57 MiB（128 MiB）で許容値の +8 MiB を超える。増えた分は DB のファイルの
  ページで、cgroup の使用量は増えない（カーネルは回収できる）。それでも、収集中の peak RSS が
  2 倍を超え、I/O エラーでプロセスが終了するので、基準どおり既定は 0 のままにする。
- **EPG の DB の `cache-size` の既定は 2 MiB から 1 MiB にする。** 基準を満たす最も小さい値。
  2 MiB との差は PSS で 1 MiB 未満と小さい。録画との並走でも悪化は見られなかった（下の表）。

録画しながら EPG を収集して保存した場合（予約 10 件、2 回の値）:

| 構成 | 録画中の `services/{id}/programs` p99（ms） | 同: 最大（ms） | peak RSS（MiB） | TS の欠落・重複 |
|---|---:|---:|---:|---|
| 以前の D3（合計 4 MiB） | 11.2、11.7 | 31、35 | 106、106 | なし |
| 合計 2 MiB | 10.8、18.2 | 38、47 | 104、105 | なし |
| 合計 1 MiB | 7.9、9.0 | 23、35 | 104、105 | なし |

以前の D3 は DB を 2 組の接続で開き、それぞれに `cache-size` を割り当てていたので、page cache の
上限は指定の 2 倍だった。今回、合計が指定値になるように直した。

### D4: 録画の制御に必要な値だけをメモリに置く

索引を持たせた D4 と、比べるために作った「予約の番組だけを ID で読む」変更を、D3 と比べた。
`update-schedules` を 20 秒ごとに走らせ、EIT を毎回切り替えた。単位は ms。

| 構成 | 予約 1,000 件: 1 回の更新（中央値） | 同: 収集 1 回あたりの合計 | 再起動後の PSS（MiB） | 予約 10 件: 1 回の更新（中央値） |
|---|---:|---:|---:|---:|
| D3（サービスの番組を全部読む） | 4.66 | 464 | 32.1 | 5.81 |
| D3 + 予約の番組だけを読む | 2.40 | 286 | 31.5 | 4.57 |
| D4（上に索引を追加） | 2.55 | 303 | 33.0 | 4.86 |

- 時間には、収集と保存をしている EPG の actor の応答を待つ時間も含まれる。
- D4 の必須の条件のうち、録画のテストと、DB の読み出しに失敗しても放送時刻の変更が反映される
  ことはテストで確かめた。資源の条件のうち PSS と API の p99 は満たした。

判定:

- **D4 は採用しない。** 更新の時間は D3 の 55%（合計では 65%）で、基準の半分以下にならない。
  速くなった分は索引ではなく「予約の番組だけを読む」変更によるもので、索引を足しても変わらない。
  基準で打ち切ったので、残りの条件（録画との並走、A' との一致、SIGKILL）は D4 では試していない。
  コードは `feat/issue-18-d4` ブランチに残した。
- **予約の番組だけを ID で読む変更は取り込む。** 状態を増やさずに、予約 1,000 件で更新の時間が
  約半分になる。
- D4 がないと、DB の読み出しに失敗した収集では放送時刻の変更が予約に反映されない。これは D3 と
  同じで、予約は消えずに残り、次の更新で直る。

### 変更後の構成と A' の比較

`cache-size` を 1 MiB にした変更後の構成を A' と比べた。cold、3 回の中央値。

| 指標 | A' | 変更後 |
|---|---:|---:|
| 再起動後の PSS（MiB） | 90.8 | 17.5 |
| API 後の PSS（MiB） | 163.8 | 37.9 |
| API 後の cgroup peak（MiB） | 224.6 | 99.1 |
| `/api/programs` p95 / p99（ms） | 73.6 / 83.2 | 46.3 / 50.8 |
| `/api/services/{id}/programs` p95 / p99（ms） | 1.38 / 1.62 | 1.24 / 1.46 |
| `/api/programs/{id}` p95 / p99（ms） | 0.19 / 0.30 | 0.39 / 0.68 |

3 種類の番組の API の応答は A' と一致し、収集中の SIGKILL 20 回で欠けたり壊れたりしたデータは
なかった。`/api/programs/{id}` は A' より遅いが、1 ms 未満で許容値（+5 ms）に収まる。

## 残りの追加検証（D5、D6、D8、B2、B3）

[#18](https://github.com/fetburner/mirakc/issues/18) の追加構成のうち、D5、D6、D8 は PoC を
作らずに打ち切る。#18 は、利点が確認できない場合は理由を記録して打ち切ることを認めている。
いずれも必要な場面が出てきたら見直す。B2 は #89 で PoC を作って比べた（後述）。B3 は利用側が
あるので別に評価した（後述）。

### D5: 検索用の列と詳細の分離、covering index

- 番組の API に条件で検索する機能がない。読み出しは、番組 ID、サービス、全件のいずれかである。
- ID とサービスを指定した読み出しは、`EXPLAIN QUERY PLAN` で主キーか索引を使っている。全件の
  取得は、保存してある API の JSON をそのまま連結する。
- 列を足して速くなる読み出しがなく、索引を足すと更新と容量が増える。
- `data` と `api` の両方を持つので DB が大きい（86 MB）点は残る。これは検索ではなく保存の問題で
  ある。

### D6: EPG の公開世代と一貫したスナップショット

- 番組はサービスごとに 1 つの transaction で保存し、読み出しは 1 つの読み取り transaction で
  行うので、サービス単位では 1 つの版が返る。
- 全サービスをまたぐ応答は、単一の時点の snapshot ではない。まだ保存していない番組（メモリ）を
  先に取り、その後で DB を読む。サービスの一覧も別に取る。A' と同じ程度の契約でよければ、全件の
  世代管理は要らないので打ち切る。
- サービス単位の revision と updated_at を番組と同じ transaction で持つ案（ETag、変更した
  サービスの特定、鮮度の監視に使える）は、全件の世代管理とは別で、ここでは検討していない。

### D8: JSON に代わるバイナリ payload

- 番組の一覧は保存した API の JSON を連結するので、解析しない。形式を変えて効くのは、収集のたびに
  行う section の読み直しである。
- 2 回の計測で、サーバーのプロセスの CPU 時間は job 1 回で 250〜610 ms だった。section の読み直し
  の経過時間（CPU 時間ではない）は 86〜155 ms、うち JSON の解析は 54〜101 ms だった（23.9 MB。
  手元の x86_64 の仮想マシン。`bench/results/18/collect-probe.txt`。計測のコードは
  `collect-probe.patch` と `collect-probe.py`）。
- 収集は既定で 1 日 2 回なので、1 日の CPU 時間としては小さい。収集中の応答の遅れや録画への
  干渉は、この計測では判定していない。版の互換性と依存が増えるので、形式は変えない。
- 収集の CPU 時間が A' の許容値（1.1 倍）を超える点は残る。直すなら、変わらない section を
  読み直さない案を先に試す（未検証）。版番号は循環するので、版番号の一致だけでは内容の一致と
  みなせない。日付、section の識別、欠損、サービスの変更も確かめる必要がある。効果が足りなければ
  D8 を見直す。

### B2: 部分インデックスによる予約キュー（採用しない案）

省メモリの利点は小さい。予約キューはメモリの `BinaryHeap` で、1 件は数十バイトであり、予約
1,000 件でも数十 KB にしかならない。一方、キューを DB から引くと、録画の開始が DB の読み出しに
依存する。

ただし、#18 の検討には、汎用のデータ管理の自前実装をなくす目的もある。今の B は、`schedules`
表、`HashMap`、`BinaryHeap` を併せて持ち、部分インデックス `schedules_queue` があっても実行
キューは `rebuild_queue()` で組み直している。状態、キュー、タイマーの同期を減らせるかは、メモリ
とは別に比べる必要がある。

[#89](https://github.com/fetburner/mirakc/issues/89) で、次の予約を SQL で引く PoC を作って比べた。
予約がメモリに残るのでコードは減らず（本体は約 60 行増）、保存前の変更と DB の失敗のためにメモリからの
組み立ても残る。採用しない案とする。詳しくは
[`bench/results/89/README.md`](../bench/results/89/README.md) にある。

### B3: 予約・record の変更ログ（変更ログは作らない案。B3a は小さな修正で足りる）

差分の取得を必要とする利用側はある。
[rokuban の watcher の設計](https://github.com/fetburner/rokuban/blob/main/docs/recording/watcher.md)
は、予定も record も残っていない録画失敗と、record の破損は、イベントの配信でしか拾えないと
している。再接続のときに再送されるのは `recording.record-saved` だけである。そこで、重大な録画
失敗と record の破損の保持と取得（B3a）の要件とコストを評価した。

要件: 利用側が停止や切断をしていても、後から録画失敗（予約の番組と理由）と record の破損
（record の ID と理由）を取得できる。

今の mirakc で取得できる範囲:

| 出来事 | 後から取得する方法 |
|---|---|
| record が残る失敗（I/O、pipeline の異常終了、プロセスの停止） | records API（有効な場合） |
| record のない失敗（開始の失敗、期限切れ、番組の終了、EPG から番組が消えた） | `GET /api/recording/history`（番組の開始から 72 時間） |
| EPG からサービスが消えて予約が消えた | なし（イベントだけ。history に入らない） |
| record の破損 | なし（イベントだけ） |

rokuban は history を読んでいない。失敗した予約はすぐ history に移るので、
`GET /api/recording/schedules/{id}` は 404 になり、この API には `failed` の予約が出ない
（upstream で history が加わってからの動作）。このため rokuban は、record のない失敗を、接続して
いる間も記録できない（開始の失敗は `main` と `trial-sqlite` で実際に確かめた。ほかはコードを
読んだ判断）。上の設計の「失敗した予定が残っていれば回収できる」経路も使われない。

コスト:

- rokuban: 突き合わせで history も読み、`recording.failed` の処理では 404 のときに history を
  引く。突き合わせ 1 回につき GET が 1 つ増える。mirakc の変更は要らない。同じ番組が失敗の後に
  成功した場合の扱いは、テストで確かめる必要がある。
- mirakc: サービスが消えて予約を消すときにも history に入れる（コードの TODO）。新しい表や API は
  要らない。
- record の破損の履歴: 作らない案とする。新しい保存先と API が必要になる。保存の失敗が原因の
  破損は、同じ DB に記録できるとは限らない。rokuban は品質の記録にだけ使っている。

このため、変更ログ、予約と record の revision（B3b）、SSE の履歴の再送（B3c）は作らない案とする。
72 時間を超える停止と `DELETE /api/recording/history` の後は、取りこぼす。

上の 2 つの修正は [rokuban#2746](https://github.com/fetburner/rokuban/pull/2746) と
[mirakc#83](https://github.com/fetburner/mirakc/pull/83) で出した。rokuban は、予約を番組終了後の
保持猶予で消すので、回収できるのはその前までである。

## タイムシフトの番組情報（#84）

[#84](https://github.com/fetburner/mirakc/issues/84) で、番組の情報をメモリから SQLite に移し、
変わった行だけを保存する PoC を作った。現実的な規模（録画機 8 台、各約 220 番組）の結果:

| 指標 | 現行の JSON | PoC（DB を共有） |
|---|---|---|
| 待機中の PSS | 30.4 MiB | 28.1 MiB |
| 番組の一覧（p50） | 1.1 ms | 2.4 ms |
| 1 日の書き込み（推定） | 5.8〜8.2 GB | 約 0.1 GB |

事前に決めた数値の基準は満たし、強制終了と書き込みの失敗の試験も、現行と同じ結果だった。ただし
コードは約 500 行増え、単純にはならない。主に書き込みを減らすために採用する案とする。JSON からの
取り込みは作っていない。条件、全結果、判定、残っていることは
[`bench/results/84/README.md`](../bench/results/84/README.md) にある。

## TS の配信バッファ（#85、SQLite は使わない）

[#85](https://github.com/fetburner/mirakc/issues/85) で、配信キューのメモリと録画の欠落を測った。
受信の遅い Web のクライアントがいると、同じチューナーの録画の TS が欠落することが分かった
（`main` で再現）。直す案では欠落しない。キューの大きさと構造は変えない案とする。条件、結果、直す案は
[`bench/results/85/README.md`](../bench/results/85/README.md) にある。

## 常駐するデータの追加の検証（#86、#87、#88）

| 対象 | 測った量 | 案 |
|---|---|---|
| [#86](https://github.com/fetburner/mirakc/issues/86) 予約の番組詳細 | 詳細を落とすと 1,000 件で約 5 MiB 減（上限ではない） | 単独では保留。#89・#90 との組み合わせは未検証 |
| [#87](https://github.com/fetburner/mirakc/issues/87) 録画履歴 | 100 件で約 1 MiB（予約と同じと仮定した推定） | 検証を続ける |
| [#88](https://github.com/fetburner/mirakc/issues/88) チャンク位置 | 8 台 × 1 TB で約 1.5 MiB | 打ち切る |

条件と結果は [`bench/results/86/README.md`](../bench/results/86/README.md) と
[`bench/results/88/README.md`](../bench/results/88/README.md) にある。

