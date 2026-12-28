# #93 services と clocks を EPG の DB に置く PoC

`services.json` と `clocks.json` をやめて EPG の DB の `services`、`clocks` テーブルに置き、
`segments`、`programs`、`clocks` は `services` を `ON DELETE CASCADE` で参照する。サービスと時計の
メモリのキャッシュは残す。比べる相手は `trial-sqlite` の 8d317774（D3 と 2 つの JSON）。

## 判定の基準（測る前に決めた）

1. 動作: 既存のテストが成功し、同じデータで起動した API（services、channels、programs）が順序を
   含めて一致する。JSON と今の版の DB から移行しても EPG が残り、途中で止まってもやり直せる。
2. 参照整合性: サービスを削除すると section・番組・時計が SQLite の cascade で消え、戻ったサービスは
   収集し直せる。scan に失敗したチャンネルのサービスは残る。
3. 障害: DB に書けなくても（ENOSPC など）サーバーは止まらず、API は最新の状態を返し、次の保存で
   DB に反映される。
4. 単純化（採否の主な基準）: 別々に保存する正本が 3 つから 1 つになり、自前で同期する状態が減り、
   `mirakc-core/src/epg` の本体の認知的複雑度が増えない。
5. 起動時間: 現実的な規模で、起動から API が応答するまで（5 回の中央値）の増加が +10% 以内。

時計の問い合わせはメモリから返すままで変えないので、測らない。
