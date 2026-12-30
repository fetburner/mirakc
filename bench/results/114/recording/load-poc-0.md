# poc (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T03:56:26+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 2 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 2 |
| programs_by_service (after stop) | latency max | ms | 19.452 | 17.202 | 21.703 | 2 |
| programs_by_service (after stop) | latency p50 | ms | 5.086 | 4.913 | 5.259 | 2 |
| programs_by_service (after stop) | latency p95 | ms | 12.523 | 11.791 | 13.256 | 2 |
| programs_by_service (after stop) | latency p99 | ms | 19.452 | 17.202 | 21.703 | 2 |
| programs_by_service (before recording) | latency max | ms | 14.469 | 13.56 | 15.378 | 2 |
| programs_by_service (before recording) | latency p50 | ms | 1.607 | 1.568 | 1.646 | 2 |
| programs_by_service (before recording) | latency p95 | ms | 2.56 | 2.483 | 2.637 | 2 |
| programs_by_service (before recording) | latency p99 | ms | 8.707 | 6.987 | 10.427 | 2 |
| programs_by_service (recording) | latency max | ms | 40.532 | 32.678 | 48.387 | 2 |
| programs_by_service (recording) | latency p50 | ms | 1.669 | 1.646 | 1.691 | 2 |
| programs_by_service (recording) | latency p95 | ms | 2.351 | 2.259 | 2.443 | 2 |
| programs_by_service (recording) | latency p99 | ms | 11.486 | 9.204 | 13.768 | 2 |
| record_by_id (after stop) | latency max | ms | 15.072 | 12.437 | 17.707 | 2 |
| record_by_id (after stop) | latency p50 | ms | 7.373 | 6.694 | 8.052 | 2 |
| record_by_id (after stop) | latency p95 | ms | 14.326 | 11.795 | 16.857 | 2 |
| record_by_id (after stop) | latency p99 | ms | 15.072 | 12.437 | 17.707 | 2 |
| record_by_id (before recording) | latency max | ms | 28.564 | 28.365 | 28.764 | 2 |
| record_by_id (before recording) | latency p50 | ms | 1.43 | 1.385 | 1.476 | 2 |
| record_by_id (before recording) | latency p95 | ms | 2.385 | 2.375 | 2.396 | 2 |
| record_by_id (before recording) | latency p99 | ms | 12.735 | 12.462 | 13.008 | 2 |
| record_by_id (recording) | latency max | ms | 42.46 | 39.85 | 45.069 | 2 |
| record_by_id (recording) | latency p50 | ms | 1.586 | 1.552 | 1.62 | 2 |
| record_by_id (recording) | latency p95 | ms | 2.543 | 2.526 | 2.56 | 2 |
| record_by_id (recording) | latency p99 | ms | 18.662 | 16.058 | 21.266 | 2 |
| record_delete (recording) | latency max | ms | 38.068 | 35.938 | 40.198 | 2 |
| record_delete (recording) | latency p50 | ms | 2.609 | 2.574 | 2.644 | 2 |
| record_delete (recording) | latency p95 | ms | 35.964 | 33.583 | 38.346 | 2 |
| record_delete (recording) | latency p99 | ms | 38.068 | 35.938 | 40.198 | 2 |
| recording | cgroup_current max | bytes | 581124096 | 581103616 | 581144576 | 2 |
| recording | cgroup_current p50 | bytes | 580156416 | 580065280 | 580247552 | 2 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 2 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 2 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 2 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 2 |
| recording | packets max | packets | 638365.5 | 638278 | 638453 | 2 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 2 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 2 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 2 |
| recording | start_delay max | ms | 65.306 | 61.904 | 68.708 | 2 |
| recording | start_delay p50 | ms | 35.463 | 35.325 | 35.601 | 2 |
| recording | start_request max | ms | 36.626 | 35.572 | 37.68 | 2 |
| recording | start_request p50 | ms | 6.526 | 4.675 | 8.378 | 2 |
| recording | stop_delay max | ms | -0.647 | -0.916 | -0.379 | 2 |
| recording | stop_delay p50 | ms | -5.842 | -5.95 | -5.734 | 2 |
| recording | stop_request max | ms | 2.203 | 2.162 | 2.244 | 2 |
| recording | stop_request p50 | ms | 0.69 | 0.562 | 0.819 | 2 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 2 |
| recording | truncated_bytes p50 | bytes | 124 | 96 | 152 | 2 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 2 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 2 |
| records_list (after stop) | latency max | ms | 36.511 | 27.562 | 45.46 | 2 |
| records_list (after stop) | latency p50 | ms | 20.28 | 20.043 | 20.516 | 2 |
| records_list (after stop) | latency p95 | ms | 27.518 | 26.167 | 28.87 | 2 |
| records_list (after stop) | latency p99 | ms | 36.511 | 27.562 | 45.46 | 2 |
| records_list (before recording) | latency max | ms | 42.459 | 40.021 | 44.898 | 2 |
| records_list (before recording) | latency p50 | ms | 16.252 | 16.096 | 16.407 | 2 |
| records_list (before recording) | latency p95 | ms | 18.221 | 18.064 | 18.378 | 2 |
| records_list (before recording) | latency p99 | ms | 22.855 | 22.64 | 23.071 | 2 |
| records_list (recording) | latency max | ms | 57.844 | 53.379 | 62.308 | 2 |
| records_list (recording) | latency p50 | ms | 16.515 | 16.448 | 16.581 | 2 |
| records_list (recording) | latency p95 | ms | 18.31 | 18.042 | 18.578 | 2 |
| records_list (recording) | latency p99 | ms | 27.99 | 25.293 | 30.688 | 2 |
| whole_run | cgroup_peak | bytes | 604399616 | 604069888 | 604729344 | 2 |
| whole_run | cpu_ms | ms | 38485 | 37920 | 39050 | 2 |
| whole_run | database_file_updates | count | 0 | 0 | 0 | 2 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 2 |
| whole_run | epg_updates | count | 16.5 | 16 | 17 | 2 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 2 |
| whole_run | peak_rss | bytes | 72493056 | 72249344 | 72736768 | 2 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
