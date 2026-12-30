# #114 Prepared Statement のキャッシュの評価

rusqlite の `cache` feature と `prepare_cached()` で、compile 済みの statement を transaction を
またいで使い回すと、CPU と応答の時間がどれだけ減るかを測る。比べる相手は `trial-sqlite` の
101c810d。

## 判定の基準（測る前に決めた）

次をすべて満たせば採用の候補にする。

1. 動作: 既存のテストが成功する。API の応答が今と同じ。schema が変わった後の再 prepare、
   エラーの後の再利用、接続の close をテストで確かめる。永続化と復旧の契約は変えない。
2. 効果: 実際の経路（HTTP API の 1 件取得、番組の保存、予約と録画の保存、タイムシフトの保存）の
   どれかで、1 操作あたりの CPU 時間か p50 が 10% 以上短くなり、交互に 3 回測ったすべてで
   向きが同じ。
3. 悪化しない: どの経路も、CPU 時間と p50 と p95 の中央値が今より 5% を超えて悪化しない。
4. メモリ: cache に残る statement（`SQLITE_DBSTATUS_STMT_USED` の全接続の合計）が 256 KiB
   以下。API に負荷をかけた後の PSS の増加が 512 KiB 以下、最大の RSS の増加が 1 MiB 以下。
5. 追加の大きさ: バイナリの増加が 100 KiB 以下で、増える依存は `hashlink` とその依存だけ。

容量は、最もよい値との差が 2% 以内になる最小の値を選ぶ。2 を満たさなければ採用しない。
microbenchmark の結果は理由の説明に使い、判定には使わない。
