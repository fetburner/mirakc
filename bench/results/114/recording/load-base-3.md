# base (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T04:16:21+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 12.575 | 12.575 | 12.575 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 5.081 | 5.081 | 5.081 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.298 | 11.298 | 11.298 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 12.575 | 12.575 | 12.575 | 1 |
| programs_by_service (before recording) | latency max | ms | 31.008 | 31.008 | 31.008 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.519 | 1.519 | 1.519 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.121 | 2.121 | 2.121 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 6.897 | 6.897 | 6.897 | 1 |
| programs_by_service (recording) | latency max | ms | 41.86 | 41.86 | 41.86 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.609 | 1.609 | 1.609 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.343 | 2.343 | 2.343 | 1 |
| programs_by_service (recording) | latency p99 | ms | 19.116 | 19.116 | 19.116 | 1 |
| record_by_id (after stop) | latency max | ms | 35.202 | 35.202 | 35.202 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.085 | 6.085 | 6.085 | 1 |
| record_by_id (after stop) | latency p95 | ms | 13.84 | 13.84 | 13.84 | 1 |
| record_by_id (after stop) | latency p99 | ms | 35.202 | 35.202 | 35.202 | 1 |
| record_by_id (before recording) | latency max | ms | 4.439 | 4.439 | 4.439 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.407 | 1.407 | 1.407 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.108 | 2.108 | 2.108 | 1 |
| record_by_id (before recording) | latency p99 | ms | 3.554 | 3.554 | 3.554 | 1 |
| record_by_id (recording) | latency max | ms | 43.12 | 43.12 | 43.12 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.512 | 1.512 | 1.512 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.49 | 2.49 | 2.49 | 1 |
| record_by_id (recording) | latency p99 | ms | 14.356 | 14.356 | 14.356 | 1 |
| record_delete (recording) | latency max | ms | 59.594 | 59.594 | 59.594 | 1 |
| record_delete (recording) | latency p50 | ms | 2.594 | 2.594 | 2.594 | 1 |
| record_delete (recording) | latency p95 | ms | 59.069 | 59.069 | 59.069 | 1 |
| record_delete (recording) | latency p99 | ms | 59.594 | 59.594 | 59.594 | 1 |
| recording | cgroup_current max | bytes | 579817472 | 579817472 | 579817472 | 1 |
| recording | cgroup_current p50 | bytes | 578922496 | 578922496 | 578922496 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638278 | 638278 | 638278 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 60.277 | 60.277 | 60.277 | 1 |
| recording | start_delay p50 | ms | 31.877 | 31.877 | 31.877 | 1 |
| recording | start_request max | ms | 26.554 | 26.554 | 26.554 | 1 |
| recording | start_request p50 | ms | 7.655 | 7.655 | 7.655 | 1 |
| recording | stop_delay max | ms | -2.966 | -2.966 | -2.966 | 1 |
| recording | stop_delay p50 | ms | -5.22 | -5.22 | -5.22 | 1 |
| recording | stop_request max | ms | 4.142 | 4.142 | 4.142 | 1 |
| recording | stop_request p50 | ms | 0.717 | 0.717 | 0.717 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 152 | 152 | 152 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 38.329 | 38.329 | 38.329 | 1 |
| records_list (after stop) | latency p50 | ms | 19.844 | 19.844 | 19.844 | 1 |
| records_list (after stop) | latency p95 | ms | 28.341 | 28.341 | 28.341 | 1 |
| records_list (after stop) | latency p99 | ms | 38.329 | 38.329 | 38.329 | 1 |
| records_list (before recording) | latency max | ms | 38.05 | 38.05 | 38.05 | 1 |
| records_list (before recording) | latency p50 | ms | 16.077 | 16.077 | 16.077 | 1 |
| records_list (before recording) | latency p95 | ms | 17.495 | 17.495 | 17.495 | 1 |
| records_list (before recording) | latency p99 | ms | 20.862 | 20.862 | 20.862 | 1 |
| records_list (recording) | latency max | ms | 44.223 | 44.223 | 44.223 | 1 |
| records_list (recording) | latency p50 | ms | 16.282 | 16.282 | 16.282 | 1 |
| records_list (recording) | latency p95 | ms | 17.705 | 17.705 | 17.705 | 1 |
| records_list (recording) | latency p99 | ms | 31.996 | 31.996 | 31.996 | 1 |
| whole_run | cgroup_peak | bytes | 603381760 | 603381760 | 603381760 | 1 |
| whole_run | cpu_ms | ms | 37980 | 37980 | 37980 | 1 |
| whole_run | database_file_updates | count | 0 | 0 | 0 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 17 | 17 | 17 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 71868416 | 71868416 | 71868416 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
