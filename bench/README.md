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
