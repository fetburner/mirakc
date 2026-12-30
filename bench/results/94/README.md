# #94（D9）DB の接続と worker の分担の比較

第二段階の PoC。比べる元は `trial-sqlite` の 2ff8da63 に #114 の statement cache（rusqlite の
既定の容量）を足したもので、全構成に同じ cache を使う。

## 比べる構成（EPG の DB。page cache の合計は同じ）

| 名前 | 作り |
|---|---|
| d3 | 今の作り。`db` と `bulk` がそれぞれ writer と reader を持つ（4 接続、4 スレッド） |
| rw | `bulk` をなくし、writer と reader を 1 本ずつ持つ（2 接続） |
| one | 1 接続と、長さに上限のある専用の worker 1 本 |
| blocking | 1 接続を `Mutex` で持ち、`spawn_blocking` で実行する（`worker.rs` を使わない） |
| actor | 1 接続で、API の読み出しも EPG の actor を通す |

journal mode は WAL と rollback journal（DELETE）を、同じ `synchronous` で比べる。

## 判定の基準（測る前に決めた）

今より単純な構成は、次をすべて満たせば採用の候補にする。

1. 動作: 既存のテストが成功し、API の応答が同じ。受け付けた job の完了、rollback、shutdown の
   drain、close の後の拒否を保つ。保てないものと、待ち行列の上限がなくなるかは書く。
2. 単独の応答: 1 件、サービス別、全件の取得の CPU と p50 が、今より 10% を超えて悪化しない。
3. 同時の応答: 全件の取得を繰り返している間の 1 件の取得の p99 が、今の 2 倍以下。
4. 録画: TS の完全性が PASS で、開始の遅れの中央値が今より 10% を超えて悪化しない。
5. メモリ: idle と負荷の後の PSS が、今より 1 MiB を超えて増えない。
6. 単純化: 接続と worker の管理の行数か、同期の箇所が減る。
