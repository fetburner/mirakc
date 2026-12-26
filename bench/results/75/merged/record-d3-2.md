# pr (x86_64)

- binary: mirakc 4.0.0-dev.0 9c32bcd3cf4e30cd4c263c468a72fdd64803646c
- started at: 2026-12-26T12:02:42+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 7.637 | 7.637 | 7.637 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.269 | 3.269 | 3.269 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.173 | 7.173 | 7.173 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 7.637 | 7.637 | 7.637 | 1 |
| programs_by_service (before recording) | latency max | ms | 14.19 | 14.19 | 14.19 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.372 | 1.372 | 1.372 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.914 | 1.914 | 1.914 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 8.998 | 8.998 | 8.998 | 1 |
| programs_by_service (recording) | latency max | ms | 41.108 | 41.108 | 41.108 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.394 | 1.394 | 1.394 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.556 | 2.556 | 2.556 | 1 |
| programs_by_service (recording) | latency p99 | ms | 13.829 | 13.829 | 13.829 | 1 |
| record_by_id (after stop) | latency max | ms | 7.165 | 7.165 | 7.165 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.104 | 3.104 | 3.104 | 1 |
| record_by_id (after stop) | latency p95 | ms | 6.424 | 6.424 | 6.424 | 1 |
| record_by_id (after stop) | latency p99 | ms | 7.165 | 7.165 | 7.165 | 1 |
| record_by_id (before recording) | latency max | ms | 2.166 | 2.166 | 2.166 | 1 |
| record_by_id (before recording) | latency p50 | ms | 0.831 | 0.831 | 0.831 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.304 | 1.304 | 1.304 | 1 |
| record_by_id (before recording) | latency p99 | ms | 1.73 | 1.73 | 1.73 | 1 |
| record_by_id (recording) | latency max | ms | 19.351 | 19.351 | 19.351 | 1 |
| record_by_id (recording) | latency p50 | ms | 0.816 | 0.816 | 0.816 | 1 |
| record_by_id (recording) | latency p95 | ms | 1.258 | 1.258 | 1.258 | 1 |
| record_by_id (recording) | latency p99 | ms | 1.722 | 1.722 | 1.722 | 1 |
| record_delete (recording) | latency max | ms | 41.479 | 41.479 | 41.479 | 1 |
| record_delete (recording) | latency p50 | ms | 2.219 | 2.219 | 2.219 | 1 |
| record_delete (recording) | latency p95 | ms | 28.558 | 28.558 | 28.558 | 1 |
| record_delete (recording) | latency p99 | ms | 41.479 | 41.479 | 41.479 | 1 |
| recording | cgroup_current max | bytes | 581099520 | 581099520 | 581099520 | 1 |
| recording | cgroup_current p50 | bytes | 579502080 | 579502080 | 579502080 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 425635 | 425635 | 425635 | 1 |
| recording | packets p50 | packets | 425373.5 | 425373.5 | 425373.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 57.405 | 57.405 | 57.405 | 1 |
| recording | start_delay p50 | ms | 32.361 | 32.361 | 32.361 | 1 |
| recording | start_request max | ms | 22.552 | 22.552 | 22.552 | 1 |
| recording | start_request p50 | ms | 9.608 | 9.608 | 9.608 | 1 |
| recording | stop_delay max | ms | -0.245 | -0.245 | -0.245 | 1 |
| recording | stop_delay p50 | ms | -7.014 | -7.014 | -7.014 | 1 |
| recording | stop_request max | ms | 1.832 | 1.832 | 1.832 | 1 |
| recording | stop_request p50 | ms | 0.467 | 0.467 | 0.467 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 114 | 114 | 114 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 10.053 | 10.053 | 10.053 | 1 |
| records_list (after stop) | latency p50 | ms | 3.478 | 3.478 | 3.478 | 1 |
| records_list (after stop) | latency p95 | ms | 8.093 | 8.093 | 8.093 | 1 |
| records_list (after stop) | latency p99 | ms | 10.053 | 10.053 | 10.053 | 1 |
| records_list (before recording) | latency max | ms | 16.253 | 16.253 | 16.253 | 1 |
| records_list (before recording) | latency p50 | ms | 2.389 | 2.389 | 2.389 | 1 |
| records_list (before recording) | latency p95 | ms | 2.96 | 2.96 | 2.96 | 1 |
| records_list (before recording) | latency p99 | ms | 3.732 | 3.732 | 3.732 | 1 |
| records_list (recording) | latency max | ms | 38.664 | 38.664 | 38.664 | 1 |
| records_list (recording) | latency p50 | ms | 2.215 | 2.215 | 2.215 | 1 |
| records_list (recording) | latency p95 | ms | 2.825 | 2.825 | 2.825 | 1 |
| records_list (recording) | latency p99 | ms | 3.68 | 3.68 | 3.68 | 1 |
| whole_run | cgroup_peak | bytes | 605003776 | 605003776 | 605003776 | 1 |
| whole_run | cpu_ms | ms | 21530 | 21530 | 21530 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 16 | 16 | 16 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 108027904 | 108027904 | 108027904 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
