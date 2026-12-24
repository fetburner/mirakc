# B-wal (aarch64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:03:35+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.531 | 4.531 | 4.531 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.116 | 2.116 | 2.116 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.142 | 4.142 | 4.142 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.531 | 4.531 | 4.531 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.053 | 1.053 | 1.053 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.827 | 0.827 | 0.827 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.024 | 1.024 | 1.024 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.047 | 1.047 | 1.047 | 1 |
| programs_by_service (recording) | latency max | ms | 3.956 | 3.956 | 3.956 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.002 | 1.002 | 1.002 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.242 | 1.242 | 1.242 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.578 | 1.578 | 1.578 | 1 |
| record_by_id (after stop) | latency max | ms | 66.465 | 66.465 | 66.465 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.337 | 4.337 | 4.337 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.085 | 7.085 | 7.085 | 1 |
| record_by_id (after stop) | latency p99 | ms | 66.465 | 66.465 | 66.465 | 1 |
| record_by_id (before recording) | latency max | ms | 5.369 | 5.369 | 5.369 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.382 | 1.382 | 1.382 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.827 | 2.827 | 2.827 | 1 |
| record_by_id (before recording) | latency p99 | ms | 3.252 | 3.252 | 3.252 | 1 |
| record_by_id (recording) | latency max | ms | 206.726 | 206.726 | 206.726 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.528 | 1.528 | 1.528 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.05 | 2.05 | 2.05 | 1 |
| record_by_id (recording) | latency p99 | ms | 20.825 | 20.825 | 20.825 | 1 |
| record_delete (recording) | latency max | ms | 205.483 | 205.483 | 205.483 | 1 |
| record_delete (recording) | latency p50 | ms | 2.272 | 2.272 | 2.272 | 1 |
| record_delete (recording) | latency p95 | ms | 91.525 | 91.525 | 91.525 | 1 |
| record_delete (recording) | latency p99 | ms | 205.483 | 205.483 | 205.483 | 1 |
| recording | cgroup_current max | bytes | 838332416 | 838332416 | 838332416 | 1 |
| recording | cgroup_current p50 | bytes | 821460992 | 821460992 | 821460992 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 643159 | 643159 | 643159 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 285.402 | 285.402 | 285.402 | 1 |
| recording | start_delay p50 | ms | 15.674 | 15.674 | 15.674 | 1 |
| recording | start_request max | ms | 402.382 | 402.382 | 402.382 | 1 |
| recording | start_request p50 | ms | 5.558 | 5.558 | 5.558 | 1 |
| recording | stop_delay max | ms | 12.454 | 12.454 | 12.454 | 1 |
| recording | stop_delay p50 | ms | -4.594 | -4.594 | -4.594 | 1 |
| recording | stop_request max | ms | 13.935 | 13.935 | 13.935 | 1 |
| recording | stop_request p50 | ms | 0.247 | 0.247 | 0.247 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 148 | 148 | 148 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 177.839 | 177.839 | 177.839 | 1 |
| records_list (after stop) | latency p50 | ms | 87.727 | 87.727 | 87.727 | 1 |
| records_list (after stop) | latency p95 | ms | 170.21 | 170.21 | 170.21 | 1 |
| records_list (after stop) | latency p99 | ms | 177.839 | 177.839 | 177.839 | 1 |
| records_list (before recording) | latency max | ms | 150.366 | 150.366 | 150.366 | 1 |
| records_list (before recording) | latency p50 | ms | 81.552 | 81.552 | 81.552 | 1 |
| records_list (before recording) | latency p95 | ms | 85.029 | 85.029 | 85.029 | 1 |
| records_list (before recording) | latency p99 | ms | 112.449 | 112.449 | 112.449 | 1 |
| records_list (recording) | latency max | ms | 184.687 | 184.687 | 184.687 | 1 |
| records_list (recording) | latency p50 | ms | 81.215 | 81.215 | 81.215 | 1 |
| records_list (recording) | latency p95 | ms | 83.943 | 83.943 | 83.943 | 1 |
| records_list (recording) | latency p99 | ms | 110.232 | 110.232 | 110.232 | 1 |
| whole_run | cgroup_peak | bytes | 899473408 | 899473408 | 899473408 | 1 |
| whole_run | cpu_ms | ms | 122390 | 122390 | 122390 | 1 |
| whole_run | database_file_updates | count | 9 | 9 | 9 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 327544832 | 327544832 | 327544832 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
