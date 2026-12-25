# 構成 D（番組の検索も SQLite にする）の比較（#75）

C の上に 2 段階で作り、それぞれを測った。

| 構成 | 受信した section | 番組の map | commit の件名 |
|---|---|---|---|
| C | メモリと DB | メモリ | `keep the EIT sections in SQLite for the configuration C` |
| D1 | DB だけ（収集中のサービスはメモリ） | メモリ | `keep the EIT sections only in the database for the configuration D` |
| D2 | D1 と同じ | DB だけ（問い合わせのたびに読む） | `read the programs from the database for the configuration D` |

C の番組の持ち方と検索は、A'・B と同じである。

## 測定条件

- x86_64 の仮想マシン 1 台（手元）。GitHub の runner でも実機でもないので、許容値の正式な判定
  （#31 の比較計測）はしていない。
- fixture: 66 サービス、番組 17,045 件、予約 10 件、record 100 件。
- 「変更あり」は、収集のたびに更新後の EIT と元の EIT を切り替える。

## メモリ

| | C | D1 | D2 |
|---|---|---|---|
| 再起動後の待機中の PSS | 94.6 MiB | 67.3 MiB | 40.7 MiB |
| 番組の API を呼んだ後の PSS | 166.7 MiB | 140.1 MiB | 89.2 MiB |
| そのときのピーク RSS | 188.7 MiB | 161.3 MiB | 110.4 MiB |
| 録画 4 本と収集を並走させたときのピーク RSS | 195 MiB | 161 MiB | 133 MiB |

## API の応答時間（p50 / p99、ms）

| | C | D1 | D2 |
|---|---|---|---|
| `GET /api/programs/{id}` | 0.12 / 0.24 | 0.12 / 0.21 | 0.17 / 0.54 |
| `GET /api/services/{id}/programs` | 0.91 / 1.28 | 0.92 / 1.24 | 1.88 / 2.69 |
| `GET /api/programs`（全件） | 55 / 64 | 57 / 72 | 113 / 129 |
| 全件の取得 1 回の CPU 時間 | 53 ms | 54 ms | 109 ms |
| 録画と収集の並走中のサービス別の取得（p99） | 2.8 | 6.6 | 10.6 |

## EPG の収集と保存（変更あり）

| | C | D1 | D2 |
|---|---|---|---|
| job の時間 | 276 ms | 260 ms | 400 ms |
| job 中の番組 API の p99 / 最大 | 1.3 / 5.8 ms | 3.0 / 15 ms | 6.1 / 32 ms |
| 書き込み量 | 9.7 MB | 8.7 MB | 16.1 MB |
| `epg.sqlite3` の大きさ | 27 MB | 27 MB | 55 MB |

変更がない場合の書き込みは、どれも 0。

## 許容値（#25）との比較（参考）

- D1: 上の条件では、API の p99 は「1.2 倍以内か +5 ms 以内」に収まる。
- D2: 全件の取得の p99 が 2 倍、並走中のサービス別の取得が +7.8 ms で、超える。CPU 時間も超える。

## 整合性

- `bench/results/74/check_epg.py`: D2 の `GET /api/programs` は、収集の直後、更新後の EIT の収集後、
  再起動後のいずれも A' と同じだった。保存の前後の SIGKILL 20 回で DB は壊れなかった。
- 録画と収集を並走させても、packet の欠落と重複はなかった。

## 再現手順

```console
$ python3 bench/results/75/measure_queries.py <bench> <mirakc> 3
$ TOGGLE=1 python3 bench/results/75/measure_epg.py <bench> <mirakc> 6
$ python3 bench/results/74/record_while_saving.py <bench> saves.txt --binary <mirakc> --label D \
    --runs 1 --cycles 3 --duration 40 --baseline-secs 20 --records 100 --schedules 10
```
