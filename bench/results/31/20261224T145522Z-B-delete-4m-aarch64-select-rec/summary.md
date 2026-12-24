# B-delete-4m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:55:22+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 13.763 | 13.763 | 13.763 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.588 | 6.588 | 6.588 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.957 | 10.957 | 10.957 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 13.763 | 13.763 | 13.763 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.052 | 4.052 | 4.052 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.444 | 1.444 | 1.444 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.994 | 1.994 | 1.994 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.052 | 4.052 | 4.052 | 1 |
| programs_by_service (recording) | latency max | ms | 6.149 | 6.149 | 6.149 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.732 | 1.732 | 1.732 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.47 | 2.47 | 2.47 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.327 | 4.327 | 4.327 | 1 |
| record_by_id (after stop) | latency max | ms | 444.22 | 444.22 | 444.22 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.525 | 8.525 | 8.525 | 1 |
| record_by_id (after stop) | latency p95 | ms | 12.982 | 12.982 | 12.982 | 1 |
| record_by_id (after stop) | latency p99 | ms | 444.22 | 444.22 | 444.22 | 1 |
| record_by_id (before recording) | latency max | ms | 100.049 | 100.049 | 100.049 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.401 | 3.401 | 3.401 | 1 |
| record_by_id (before recording) | latency p95 | ms | 6.141 | 6.141 | 6.141 | 1 |
| record_by_id (before recording) | latency p99 | ms | 100.049 | 100.049 | 100.049 | 1 |
| record_by_id (recording) | latency max | ms | 680.232 | 680.232 | 680.232 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.694 | 3.694 | 3.694 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.184 | 6.184 | 6.184 | 1 |
| record_by_id (recording) | latency p99 | ms | 71.608 | 71.608 | 71.608 | 1 |
| record_delete (recording) | latency max | ms | 548.429 | 548.429 | 548.429 | 1 |
| record_delete (recording) | latency p50 | ms | 11.467 | 11.467 | 11.467 | 1 |
| record_delete (recording) | latency p95 | ms | 130.097 | 130.097 | 130.097 | 1 |
| record_delete (recording) | latency p99 | ms | 548.429 | 548.429 | 548.429 | 1 |
| recording | cgroup_current max | bytes | 996253696 | 996253696 | 996253696 | 1 |
| recording | cgroup_current p50 | bytes | 952676352 | 952676352 | 952676352 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638801 | 638801 | 638801 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 571.298 | 571.298 | 571.298 | 1 |
| recording | start_delay p50 | ms | 25.699 | 25.699 | 25.699 | 1 |
| recording | start_request max | ms | 551.732 | 551.732 | 551.732 | 1 |
| recording | start_request p50 | ms | 8.319 | 8.319 | 8.319 | 1 |
| recording | stop_delay max | ms | 11.456 | 11.456 | 11.456 | 1 |
| recording | stop_delay p50 | ms | -3.235 | -3.235 | -3.235 | 1 |
| recording | stop_request max | ms | 20.824 | 20.824 | 20.824 | 1 |
| recording | stop_request p50 | ms | 2.134 | 2.134 | 2.134 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 198.098 | 198.098 | 198.098 | 1 |
| records_list (after stop) | latency p50 | ms | 116.361 | 116.361 | 116.361 | 1 |
| records_list (after stop) | latency p95 | ms | 161.212 | 161.212 | 161.212 | 1 |
| records_list (after stop) | latency p99 | ms | 198.098 | 198.098 | 198.098 | 1 |
| records_list (before recording) | latency max | ms | 209.7 | 209.7 | 209.7 | 1 |
| records_list (before recording) | latency p50 | ms | 96.149 | 96.149 | 96.149 | 1 |
| records_list (before recording) | latency p95 | ms | 113.034 | 113.034 | 113.034 | 1 |
| records_list (before recording) | latency p99 | ms | 209.7 | 209.7 | 209.7 | 1 |
| records_list (recording) | latency max | ms | 637.643 | 637.643 | 637.643 | 1 |
| records_list (recording) | latency p50 | ms | 99.056 | 99.056 | 99.056 | 1 |
| records_list (recording) | latency p95 | ms | 107.995 | 107.995 | 107.995 | 1 |
| records_list (recording) | latency p99 | ms | 132.491 | 132.491 | 132.491 | 1 |
| schedule_add (after stop) | latency max | ms | 600.227 | 600.227 | 600.227 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.698 | 6.698 | 6.698 | 1 |
| schedule_add (after stop) | latency p95 | ms | 85.609 | 85.609 | 85.609 | 1 |
| schedule_add (after stop) | latency p99 | ms | 600.227 | 600.227 | 600.227 | 1 |
| schedule_add (before recording) | latency max | ms | 170.332 | 170.332 | 170.332 | 1 |
| schedule_add (before recording) | latency p50 | ms | 13.804 | 13.804 | 13.804 | 1 |
| schedule_add (before recording) | latency p95 | ms | 128.691 | 128.691 | 128.691 | 1 |
| schedule_add (before recording) | latency p99 | ms | 131.767 | 131.767 | 131.767 | 1 |
| schedule_add (recording) | latency max | ms | 698.404 | 698.404 | 698.404 | 1 |
| schedule_add (recording) | latency p50 | ms | 15.381 | 15.381 | 15.381 | 1 |
| schedule_add (recording) | latency p95 | ms | 132.74 | 132.74 | 132.74 | 1 |
| schedule_add (recording) | latency p99 | ms | 150.121 | 150.121 | 150.121 | 1 |
| whole_run | cgroup_peak | bytes | 1036759040 | 1036759040 | 1036759040 | 1 |
| whole_run | cpu_ms | ms | 139110 | 139110 | 139110 | 1 |
| whole_run | database_file_updates | count | 1452 | 1452 | 1452 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 469614592 | 469614592 | 469614592 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
