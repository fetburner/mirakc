# pr (x86_64)

- binary: mirakc 4.0.0-dev.0 9c32bcd3cf4e30cd4c263c468a72fdd64803646c
- started at: 2026-12-26T11:49:22+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 22.001 | 22.001 | 22.001 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.862 | 3.862 | 3.862 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.754 | 7.754 | 7.754 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 22.001 | 22.001 | 22.001 | 1 |
| programs_by_service (before recording) | latency max | ms | 15.601 | 15.601 | 15.601 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.53 | 1.53 | 1.53 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.085 | 2.085 | 2.085 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 8.203 | 8.203 | 8.203 | 1 |
| programs_by_service (recording) | latency max | ms | 26.845 | 26.845 | 26.845 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.436 | 1.436 | 1.436 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.562 | 2.562 | 2.562 | 1 |
| programs_by_service (recording) | latency p99 | ms | 10.978 | 10.978 | 10.978 | 1 |
| record_by_id (after stop) | latency max | ms | 13.648 | 13.648 | 13.648 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.343 | 3.343 | 3.343 | 1 |
| record_by_id (after stop) | latency p95 | ms | 6.788 | 6.788 | 6.788 | 1 |
| record_by_id (after stop) | latency p99 | ms | 13.648 | 13.648 | 13.648 | 1 |
| record_by_id (before recording) | latency max | ms | 1.768 | 1.768 | 1.768 | 1 |
| record_by_id (before recording) | latency p50 | ms | 0.923 | 0.923 | 0.923 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.249 | 1.249 | 1.249 | 1 |
| record_by_id (before recording) | latency p99 | ms | 1.759 | 1.759 | 1.759 | 1 |
| record_by_id (recording) | latency max | ms | 19.734 | 19.734 | 19.734 | 1 |
| record_by_id (recording) | latency p50 | ms | 0.838 | 0.838 | 0.838 | 1 |
| record_by_id (recording) | latency p95 | ms | 1.199 | 1.199 | 1.199 | 1 |
| record_by_id (recording) | latency p99 | ms | 2.37 | 2.37 | 2.37 | 1 |
| record_delete (recording) | latency max | ms | 22.071 | 22.071 | 22.071 | 1 |
| record_delete (recording) | latency p50 | ms | 2.443 | 2.443 | 2.443 | 1 |
| record_delete (recording) | latency p95 | ms | 20.92 | 20.92 | 20.92 | 1 |
| record_delete (recording) | latency p99 | ms | 22.071 | 22.071 | 22.071 | 1 |
| recording | cgroup_current max | bytes | 580497408 | 580497408 | 580497408 | 1 |
| recording | cgroup_current p50 | bytes | 579657728 | 579657728 | 579657728 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 426158 | 426158 | 426158 | 1 |
| recording | packets p50 | packets | 425460.5 | 425460.5 | 425460.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 62.904 | 62.904 | 62.904 | 1 |
| recording | start_delay p50 | ms | 37.009 | 37.009 | 37.009 | 1 |
| recording | start_request max | ms | 44.09 | 44.09 | 44.09 | 1 |
| recording | start_request p50 | ms | 14.962 | 14.962 | 14.962 | 1 |
| recording | stop_delay max | ms | 0.392 | 0.392 | 0.392 | 1 |
| recording | stop_delay p50 | ms | -8.724 | -8.724 | -8.724 | 1 |
| recording | stop_request max | ms | 2.518 | 2.518 | 2.518 | 1 |
| recording | stop_request p50 | ms | 0.912 | 0.912 | 0.912 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 114 | 114 | 114 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 8.565 | 8.565 | 8.565 | 1 |
| records_list (after stop) | latency p50 | ms | 3.617 | 3.617 | 3.617 | 1 |
| records_list (after stop) | latency p95 | ms | 6.993 | 6.993 | 6.993 | 1 |
| records_list (after stop) | latency p99 | ms | 8.565 | 8.565 | 8.565 | 1 |
| records_list (before recording) | latency max | ms | 6.392 | 6.392 | 6.392 | 1 |
| records_list (before recording) | latency p50 | ms | 2.686 | 2.686 | 2.686 | 1 |
| records_list (before recording) | latency p95 | ms | 3.238 | 3.238 | 3.238 | 1 |
| records_list (before recording) | latency p99 | ms | 5.761 | 5.761 | 5.761 | 1 |
| records_list (recording) | latency max | ms | 13.38 | 13.38 | 13.38 | 1 |
| records_list (recording) | latency p50 | ms | 2.299 | 2.299 | 2.299 | 1 |
| records_list (recording) | latency p95 | ms | 2.897 | 2.897 | 2.897 | 1 |
| records_list (recording) | latency p99 | ms | 4.52 | 4.52 | 4.52 | 1 |
| whole_run | cgroup_peak | bytes | 610086912 | 610086912 | 610086912 | 1 |
| whole_run | cpu_ms | ms | 22320 | 22320 | 22320 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 16 | 16 | 16 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 107651072 | 107651072 | 107651072 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
