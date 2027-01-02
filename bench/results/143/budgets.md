# #143 の合否の基準（測る前に決めた。upstream とは合意していない）

256 MiB の cgroup（swap 0）の中で mirakc と子プロセス（fixture の tuner など）を動かし、録画、EPG の
定期更新、API、ライブ配信、record の削除、予約の追加と削除を同時に行う。どの構成にも同じ基準を使う。

| 項目 | 基準 |
|---|---|
| OOM kill、mirakc の異常終了、panic | 0 件 |
| 録画 | すべて `finished`、TS の欠落と重複が 0、SHA-256 が一致、末尾の欠けが 1 秒以下 |
| 録画の開始の遅れ | 最大 1 秒以下 |
| 1 件の番組、サービス別の番組、1 件の record | p99 が 100 ms 以下 |
| 全件の番組 | p50 が 500 ms 以下 |
| record の一覧 | p99 が 500 ms 以下 |
| 収集 1 回 | 10 秒以下 |
| エラー | API のエラー（更新で消えた番組と record の 404 を除く）と `database is locked` が 0 件 |

- cgroup の使用量が上限に達すること（page cache の回収）は不合格にしない。anon、file、`failcnt`、
  major fault を別に記録する。
- API だけが完走しても、録画を含む全部が基準を満たさなければ合格にしない。
- API の応答の基準は [#139](https://github.com/fetburner/mirakc/pull/139) の予算を引き継ぐ。record の
  一覧と 1 件の基準はこの試験で足した。
