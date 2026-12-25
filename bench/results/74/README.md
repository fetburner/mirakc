# 構成 C（EIT の永続化を SQLite にする）の比較（#74）

| 構成 | 中身 |
|---|---|
| A' | `main`（#16 の対策を入れた JSON。`ee90a71`） |
| B | 録画側を SQLite にしたもの（`trial-sqlite` の `4d0da69` と同じ内容） |
| C | B に、EIT の section を SQLite に保存する変更を足したもの |

## 測定条件

- x86_64 の仮想マシン 1 台（手元）。GitHub の runner でも実機でもないので、時間は目安。
- fixture: 66 サービス、番組 17,045 件、予約 10 件、record 100 件。`schedules.json` は 23.9 MB、
  C の DB は 27.5 MB。
- `update-schedules` を 20 秒ごとに実行した。「変更あり」は、実行のたびに更新後の EIT と元の EIT を
  切り替える（3 時間の区切り 798 個が変わる）。
- C の `epg.sqlite` は既定値（WAL、`synchronous=NORMAL`、cache 2 MiB）。

## 保存 1 回あたり

| | A' | B | C |
|---|---|---|---|
| 書き込み量（変更なし） | 23.9 MB | 24.0 MB | 0 MB |
| 書き込み量（変更あり） | — | 24.0 MB | 9.7 MB |
| 保存時間（変更なし） | 57 ms | 57 ms | 0.3 ms |
| 保存時間（変更あり） | — | 57 ms | 32 ms |
| `cache-dir` のファイルの sync（変更あり。ディレクトリを除く） | — | 1 回 | 3 回 |
| 保存中の番組 API の最大の待ち時間（中央値） | 0.5 ms | 0.4 ms | 0.5 ms 以下 |
| 収集と保存の前後の番組 API の p95 / p99（変更あり） | — | 0.60 / 1.55 ms | 0.61 / 1.27 ms |

## メモリと起動

| | B | C |
|---|---|---|
| 再起動後の待機中の PSS | 94.3 MiB | 95.7 MiB |
| 再起動後、データが返るまで | 378 ms | 329 ms |
| 2 回目以降の起動で更新を 6 回繰り返したときのピーク RSS（2 回ずつ） | 122.5、128.3 MiB | 122.9、123.0 MiB |
| 初回起動（C は `schedules.json` を取り込む）のピーク RSS | 144 MiB | 163 MiB |
| 初回起動で録画 4 本と EPG の更新を並走させたときのピーク RSS | 174 MiB | 214 MiB |

番組はどちらもメモリに全件を持つので、待機中のメモリは変わらない。初回起動のピークは C の方が大きい
（`MALLOC_ARENA_MAX=1` でも +20 MiB 程度）。

## 整合性

- `check_epg.py`: A' と C の `GET /api/programs` は、収集の直後、更新後の EIT の収集後、再起動後の
  いずれも同じだった。
- 保存の前後で C を 20 回 SIGKILL した。DB の `integrity_check` はすべて ok で、次の起動で番組を
  復元できた。
- 録画 4 本と EPG の収集を並走させても、B、C とも packet の欠落と重複はなく、録画の開始の遅れも
  同じ程度だった。

## 保存の形式

- `<cache-dir>/epg.sqlite3`。録画の DB とは分けた。
- サービスごとの 3 時間の区切り（basic と extended の section）を 1 行にする。受信した section が
  今の内容と違う区切りだけを、1 つの transaction で書く。
- 初回は `schedules.json` を取り込む。取り込んだ後の JSON は更新しない。
- DB が開けない、読めない場合は消して作り直す（番組は収集し直せる）。
- services と clocks は JSON のまま。
- downgrade すると古い `schedules.json` を読む。次の収集で新しくなる。

## 再現手順

`<bench>` は `bench/` のディレクトリ。

```console
$ python3 bench/results/74/measure_epg.py <bench> <mirakc> 6
$ TOGGLE=1 python3 bench/results/74/measure_epg.py <bench> <mirakc> 8
$ python3 bench/results/74/check_epg.py <bench> <A' の mirakc> <C の mirakc>
$ python3 bench/results/74/record_while_saving.py <bench> saves.txt --binary <mirakc> --label C \
    --runs 1 --cycles 3 --duration 40 --baseline-secs 20 --records 100 --schedules 10
```
