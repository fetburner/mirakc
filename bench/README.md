# 保存方式の評価用ツール

[#18](https://github.com/fetburner/mirakc/issues/18) の計測と障害試験に使う。前提と測定条件は
[docs/sqlite-evaluation.md](../docs/sqlite-evaluation.md)。Python 3 の標準ライブラリと `sh` だけで
動く。

## fixture の生成

```console
$ python3 bench/fixtures/generate.py --out /tmp/fx \
    --seed 1 --base-time 1800000000000 --size full --schedules 1000 --records 10000
$ mirakc -c /tmp/fx/config.yml
```

`/tmp/fx` は空か、存在しないディレクトリにする。`manifest.json` に、API で数えられるはずの件数が
入る。

| 引数 | 既定値 | 内容 |
|------|--------|------|
| `--seed` | 1 | 乱数の seed |
| `--base-time` | 現在の分 | 「今」とみなす時刻（UNIX ミリ秒） |
| `--size` | `full` | `full` は 66 サービス、`small` は 9 サービス |
| `--schedules` | 100 | 予約の件数。約 5% は履歴（`finished` / `failed`） |
| `--records` | 1000 | record の件数。約 1% は壊れた JSON |
| `--content-size` | 188000 | content（sparse file）のバイト数 |
| `--unhashed` | 件数の 5%、最大 100 | SHA-256 が未計算の record の件数（下の注意を参照） |
| `--missing-rate` | 0.02 | 欠落させる EIT の segment の割合 |
| `--extended-rate` | 0.6 | extended の EIT がある番組の割合 |
| `--update-rate` | 0.05 | `eit-updated/` で内容が変わる section の割合 |
| `--epg-cache` | なし | 昨日を含む 9 日分の `cache/schedules.json` も書く |
| `--port` | 40772 | mirakc の待ち受けポート |

同じ `--seed`、`--base-time`、`--out` と件数の指定なら、バイト単位で同じ内容になる
（`config.yml` には `--out` の絶対パスが入る）。

```console
$ python3 -m unittest discover -s bench/fixtures
```

### 時刻

mirakc は現在時刻で予約の期限切れと履歴の保持を判定する。`--base-time` を固定した fixture は、
時間がたつと予約が失敗扱いになり、履歴が消える。計測では実行のたびに同じ `--base-time` を
全構成に渡し、その時刻の近くで実行する。

### EPG

- `jobs` の `scan-services`、`sync-clocks`、`update-schedules` は、`mirakc-arib` の代わりに
  `bin/fake-arib.sh` を呼ぶ。チューナーは `bin/fake-tuner.sh`。
- EIT[schedule] の table は 8 日分まで。9 日目（前日）は `--epg-cache` を付けたときだけ入る。
- `<fixture>/use-updated-eit` を作ると、次の収集から `eit-updated/` を返す。
- `cache/services.json` と `cache/clocks.json` は常に書く。消して起動すると、下の「起動時の
  予約の消失」に当たる。

### 予約と record

現行の JSON 形式（`recording/schedules.v1.json`、`records/*.record.json`）で書く。有効な予約は
EIT にある番組で、開始は `--base-time` の 2 時間以上後。

## `29aabd9` で確認した注意点

fixture を作る途中で、現行の main に次の 2 つを確認した。

- **起動時の予約の消失**: EPG のキャッシュが空か、`epg.cache-dir` が未指定だと、起動直後に
  全予約が `Removed from EPG` で削除され、`schedules.v1.json` が `[]` で上書きされる。
- **起動時の停止**: SHA-256 が未計算で content のある record が数百件あると、録画系の API が
  応答しなくなる（300 件では起きず、500 件で起きた）。EPG の API は応答する。
  `--unhashed 600 --records 1000` で再現する。

## ベースラインの計測（実機）

x86_64 の Linux の実機で、構成 A（`29aabd9`）の
[#25](https://github.com/fetburner/mirakc/issues/25) の計測をまとめて実行する。

```console
$ sudo python3 bench/baseline.py
```

- 要るもの: Python 3.11 以上、`git`、`strace`、`findmnt`、C コンパイラ、`rustup`。
  `mirakc-arib` は要らない。
- mirakc のビルドは sudo を実行した利用者で行う。toolchain 1.100.1 がなければ `rustup` が入れる。
- root は、page cache を落とすのと、cgroup でメモリを制限するのに使う。
- 保存の時間を測るので、repository はローカルのディスクに置く。実行中は、ほかの mirakc などの
  負荷を止める。ポート 40999 を使う。
- 4 コアの仮想マシンでの目安は約 3 時間半。はじめに数分の確認を行い、問題があればそこで止まる。
- 途中で失敗した場合は、同じコマンドで残りだけを実行する。
- 結果は `bench/results/25/<日時>-A-<環境名>/` にできる。環境名は、メモリの制限なしと 256 MiB の
  それぞれで API と起動（`x86_64`、`x86_64-mem256m`）と録画の並走（`x86_64-rec`、
  `x86_64-rec-mem256m`）、それに system call の回数（`x86_64-syscalls`）。
- `env.json` に、CPU、メモリ、カーネル、ディスクの情報が入る。
- 作業用のファイルは `bench/.work/` に置く。終わったら消してよい（`git worktree prune` も行う）。

## A / A' / B の比較（実機）

ベースラインと同じ x86_64 の実機で、[#31](https://github.com/fetburner/mirakc/issues/31) の計測を
まとめて実行する。ベースラインの計測が終わってから始める（同じポートを使う）。

```console
$ sudo python3 bench/compare.py
```

- 要るものはベースラインと同じ。
- 測るバイナリの commit は `compare.py` に固定してある。
- 最初に B だけで設定を比べる（journal mode が WAL / `full` と rollback journal / `extra`、
  page cache が 1 / 4 / 16 MiB）。record 10,000 件で、録画中に予約の追加と削除を繰り返して
  checkpoint を重ねる。
- 続けて A、A'、B（WAL）、B（rollback journal）を順に、5 回繰り返す。record 10,000 件と
  100 件、メモリの制限なしと 256 MiB で測る。設定の計測とは別の実行なので、設定を選んだ後で
  測り直す必要はない。
- 終わった計測は飛ばすので、中断して再実行できる。1 周目が終われば、ばらつきを除いた比較が
  できる。
- 全体で 16 時間前後かかる見込み（ベースラインの 4〜5 倍）。`--rounds 3` で短くできるが、
  [評価計画](../docs/sqlite-evaluation.md) は 5 回を求めている。
- `--list` で、計測の一覧と終わったかどうかを表示する。
- 結果は `bench/results/31/`。終了時に表示される手順で commit して push する。

### GitHub Actions で実行する

`bench/run-` で始まるブランチに push すると、`.github/workflows/bench-compare.yml` が、設定の計測と
比較の各回を別々の job で実行する。job の中では A、A'、B を同じ runner で交互に測る。job ごとに
runner が違うので、構成の比較は同じ job の中の値で行う。

x64 と arm64（`ubuntu-24.04-arm`）の runner で同じ計測を実行する。ブランチ名が `-arm64` で終わると
arm64 だけになる。環境名は `uname -m` で始まるので、結果は混ざらない。arm64 の runner はサーバー
向けの CPU の仮想マシンなので、実機（#33）の代わりではなく、分けて扱う。

終わった job は、結果を `bench/results-31/<run ID>-<runner>-<part>` ブランチに push する。job の一部だけを
実行するには `--part select` や `--part round-2` を使う。

### コンテナで実行する

NAS などのコンテナの中では、`sudo` を使わずに root で実行する（`baseline.py` も同じ）。
`git`、`strace`、`findmnt` をコンテナに入れておく。

```console
$ python3 bench/compare.py --skip-memory-limit --skip-cold
```

- `--skip-memory-limit`: cgroup が読み取り専用のときに指定する。256 MiB の条件は測らない。
- `--skip-cold`: page cache を消さない。ホストで他のサービスが動いている場合に指定する。
  cold の値は測らない。

## ハーネス

mirakc のバイナリのパスを受け取り、起動、API の負荷、計測、集計を行う。コマンドライン、設定
ファイル、Web API だけを使うので、どの構成も同じ手順で測れる。Linux 専用。

```console
$ cargo build --locked --release
$ python3 bench/harness/run.py --binary target/release/mirakc --label A --smoke
$ python3 bench/harness/run.py --binary target/release/mirakc --label A \
    --base-time "$BASE_TIME" --schedules 1000 --records 10000 --memory-limit 256M --cold \
    --syscalls --build-info "rustc 1.100.1, release"
```

`--smoke` は 1 分かからない確認用。指定しなければ、評価計画の回数（起動 10 試行、各 API 1,000 要求
以上、5 回）で測る。record が 10,000 件だと一覧 API に時間がかかるので、`--max-scenario-secs` で
上限を付けられる（付けた場合は要求数が 1,000 に満たないことがある。`requests` の行で分かる）。

構成を比べるときは、全構成に同じ `--base-time`（現在時刻に近い値）を渡し、A → A' → B の順に
交互に実行する。

出力は `--out`（既定は `bench/results/adhoc/`）の `env.json`、`trials.jsonl`、`summary.md`。

| scenario | 内容 |
|----------|------|
| `startup` | 起動から最初の応答まで（`http_ready`）と、fixture の予約・番組が全部返るまで（`data_ready`） |
| `idle` | 起動後の RSS / PSS / cgroup の使用量 |
| `programs_*`、`program_by_id` | `/api/programs` の全件、サービス別、ID 指定 |
| `schedules_list`、`schedule_add`、`schedule_delete` | 予約の一覧、追加、削除 |
| `records_list`、`record_by_id` | record の一覧、個別 |
| `whole_run` | peak RSS、cgroup の peak、OOM、CPU 時間、正常終了 |
| `files` | 終了後の保存ファイルのサイズ（content は除く） |

読み方の注意:

- `logical_write_bytes` は `/proc/<pid>/io` の `wchar` で、HTTP の応答とログも含む。保存の書き込み量
  は、`--syscalls` の `file_write_bytes`（fixture 内のファイルへの write の合計）と
  `physical_write_bytes` で比べる。mmap への書き込みはどちらの `file_write_bytes` にも入らない。
- `cpu_ms` の分解能は 10 ms。
- cgroup の値は子プロセスと page cache を含む。cgroup を作れない環境では欠測になる。
- `--cold` は `drop_caches` を使うので root が要る。できない場合は欠測として記録する。
- `--syscalls` は別の実行で、時間は記録しない。`strace` が要る。mirakc が起動するコマンドの
  syscall は数えない。
- 起動時は EPG のジョブも走る。`--epg-fresh` を付けると `MIRAKC_EPG_FRESH_PERIOD` で省く。

## 録画の並走シナリオ

`bench/harness/recording.py` は、手動録画を複数同時に繰り返しながら、ライブ配信、EPG の更新と
保存、record の一覧・個別 API と番組 API、record の削除、SHA-256 の計算を並走させる
（[#23](https://github.com/fetburner/mirakc/issues/23)）。

```console
$ python3 bench/harness/recording.py --binary target/release/mirakc --label A --smoke
$ python3 bench/harness/recording.py --binary target/release/mirakc --label A \
    --base-time "$BASE_TIME" --concurrent 4 --duration 60 --cycles 5 --runs 5
```

チューナーの代わりの `paced_tuner.py` は、チューナーのプロセスの ID、通し番号、生成時刻を書いた
188 バイトの packet を一定の速さ（`--rate`、既定 2 MB/s）で出す。filter は `cat` にするので、
録画の content には出たままの packet が残る。record の欠落は通し番号で調べる（`ts.py`）。
負荷のかけ方は次の引数で変える。0 にするとその負荷はない。

| 引数 | 既定値 | 内容 |
|------|--------|------|
| `--concurrent` | 4 | 同時に録画する数（channel を分ける） |
| `--duration` / `--cycles` | 60 / 5 | 1 回の録画の秒数と、続けて行う回数 |
| `--baseline-secs` | 30 | 最初の録画の前に、録画なしで負荷をかける秒数 |
| `--streams` | 2 | ライブ配信のクライアント数 |
| `--api-interval` | 0.1 | API 要求の間隔（秒） |
| `--epg-update-secs` | 10 | EPG の収集の間隔。EIT を 2 通りで交互に返す |
| `--remove-per-cycle` | 10 | 録画のたびに削除する fixture の record の件数（前の回の録画も消す） |
| `--write-interval` | 0 | 指定した秒数ごとに予約を追加して削除する（0 なら行わない）。WAL の checkpoint を録画に重ねる |

性能とは別に、次のどれかがあれば不合格にして終了コード 1 を返し、`summary.md` の
`Recording integrity` に列挙する。

- 開始・停止の要求が失敗する、record が `finished` にならない、SHA-256 がファイルと合わない
- content の packet の欠落・重複・順序の乱れ、packet でないデータ、別のチューナーのデータの混入
- 停止の要求より `--max-tail-loss-ms`（既定 1000）以上前に生成したデータがない
- API がエラーを返す、ライブ配信が何も受け取れない

`--drop-every N` はチューナーに N 個ごとの packet を捨てさせ、欠落が検出されることを確かめる。

| metric | 内容 |
|--------|------|
| `lost_packets`、`repeated_packets`、`garbage_bytes`、`tuner_changes` | content の欠落と混入 |
| `database_file_updates` | B だけ。録画の間に DB のファイルの更新を観測した回数。WAL では checkpoint の回数の目安 |
| `truncated_bytes` | content の末尾の切れた packet。停止はバイトの境目を問わないので、不合格にしない |
| `start_delay` | 録画の開始要求から、content の最初の packet の生成まで |
| `stop_delay` | 停止要求から、content の最後の packet の生成まで（負なら末尾が入っていない） |
| `latency` | API の応答時間。最初の録画の前（`before recording`）、録画中（`recording`）、停止の後（`after stop`、SHA-256 の計算を含む）に分ける |
| `live_stream` の `lost_packets` | 配信の欠落。受信が遅いと mirakc が捨てるので、不合格にしない |
| `dropped_chunk_warnings`、`epg_updates` | ログにある `No space, drop chunks` の行数と、EPG の収集の回数 |

```console
$ python3 -m unittest discover -s bench/harness
```

## B の実行

`run.py`、`recording.py`、`faults.py` で B を対象にするときは `--storage sqlite` を付ける。設定を
比べるときは、config の `sqlite` の値を `--sqlite` で指定できる。

```console
$ python3 bench/harness/run.py --binary target/release/mirakc --label B --storage sqlite
$ python3 bench/harness/faults.py --binary target/release/mirakc --label B --storage sqlite \
    --sqlite journal-mode=delete --sqlite synchronous=extra
```

- `run.py` と `recording.py` は、計測の前に一度起動して fixture の JSON を DB に取り込み、JSON を
  削除する。取り込みの間は content を別の場所に移し、SHA-256 が先に計算されないようにする。
- `faults.py` は、JSON のファイルの代わりに DB のファイル（`mirakc.sqlite3` と `-wal`、
  `-journal`）の操作を失敗させる。`rename-*` は対象がないので「対象外」にする。
- `faults.py` の強制終了の位置の名前は構成で共通にする。B では `before-write` は DB への
  `write` の直前、`before-rename` は `fdatasync` の直前、`after-rename` は `fdatasync` の後で
  応答の前である。
- B は、保存に失敗した後の再起動を `SIGKILL` で行う。正常終了では、失敗した commit が戻る
  かどうかを調べられない。

## 障害注入と契約検査

`bench/harness/faults.py` は、保存の失敗とプロセスの強制終了を `strace` で注入し、
[評価計画](../docs/sqlite-evaluation.md) の「操作ごとの契約」が守られるかを調べる
（[#24](https://github.com/fetburner/mirakc/issues/24)）。Linux で、`strace` と、動いている
プロセスに attach する権限（root か ptrace の許可）が要る。

```console
$ python3 bench/harness/faults.py --binary target/release/mirakc --label A
$ python3 bench/harness/faults.py --list
$ python3 bench/harness/faults.py --binary target/release/mirakc --label A \
    --scenario 'record-stop/fsync-eio' --scenario 'schedule-kill/*' --verbose
```

シナリオごとに fixture とプロセスを作り直す。出力は `--out`（既定は `bench/results/adhoc/`）の
`summary.md`（合否表）、`results.jsonl`、`env.json` と、合格でなかったシナリオの mirakc のログ。
終了コードは、すべて契約どおりなら 0、契約違反があれば 1、判定できないシナリオがあれば 2。
何も注入できなかったシナリオは、合格ではなく判定不能にする。

| 合否 | 意味 |
|------|------|
| 契約どおり | 応答、イベント、API、再起動後の状態が契約のとおり。API から直せる状態を含む |
| 契約違反 | 契約と違う点がある。内容は `details` に書く |
| 判定不能 | シナリオを最後まで実行できなかった |

| シナリオ | 内容 |
|----------|------|
| `schedule/*`、`schedule-kill/*` | 予約の追加、個別削除、全件削除、タグ削除、履歴削除の保存の失敗と強制終了 |
| `record-start/*`、`record-start-kill/*` | 手動の録画開始 |
| `record-stop/*`、`record-stop-kill/*` | 録画の終了 |
| `recording-process-death` | 録画中のプロセス死（[#8](https://github.com/fetburner/mirakc/issues/8)） |
| `record-failure/*` | 録画の失敗（[#17](https://github.com/fetburner/mirakc/issues/17)） |
| `rescheduling` | `Rescheduling` になった予約がキューに戻る（[#12](https://github.com/fetburner/mirakc/issues/12)） |
| `sse-reconnect` | SSE の切断と再起動の後に API で状態を取り直せる |
| `record-remove/*`、`record-purge/*`、`record-purge-kill/*` | record の削除 |
| `record-without-content`、`content-without-record` | 片方だけが残った状態からの起動 |
| `sha256-remove` | SHA-256 の計算中の record の削除（[#11](https://github.com/fetburner/mirakc/issues/11)） |
| `sha256-save/*`、`sha256-kill` | SHA-256 の反映 |
| `epg-save/*`、`epg-save-kill/*`、`eit-garbage` | EPG の保存の失敗と強制終了、乱れた EIT |
| `corrupt-schedules` | 読めない予約のファイルを上書きしない |
| `database/*` | B だけ。WAL が残った状態での起動、終了時の checkpoint 中の強制終了、壊れた DB |
| `sqlite-example/*` | 同じ注入方法が SQLite を使うプロセスにも使えることの小さな例（Python の `sqlite3`） |

注入の方法（`inject.py`）は次のとおり。

- 失敗: `write`、`fsync` / `fdatasync`、`rename`、`unlink` に `ENOSPC` か `EIO` を返させる。
  `-P` で対象のファイルに絞る。保存前にパスがわからない新しい record は、`write` 以外を
  プロセス全体で失敗させる。
- 強制終了: `.new` への `write` の直前、`rename` の直前に `SIGKILL` を送る（その system call は
  実行されない）。直後は `rename` の戻りを遅らせ、ファイルが置き換わったのを見て `SIGKILL` を送る。

電源断は再現しないので、この結果から電源断への耐性は主張しない。
