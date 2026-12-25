# A (x86_64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:30:34+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 5.756 | 5.756 | 5.756 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.35 | 2.35 | 2.35 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.285 | 5.285 | 5.285 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 5.756 | 5.756 | 5.756 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.261 | 3.261 | 3.261 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.016 | 1.016 | 1.016 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.619 | 1.619 | 1.619 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.261 | 3.261 | 3.261 | 1 |
| programs_by_service (recording) | latency max | ms | 5.652 | 5.652 | 5.652 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.133 | 1.133 | 1.133 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.484 | 1.484 | 1.484 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.436 | 2.436 | 2.436 | 1 |
| record_by_id (after stop) | latency max | ms | 184.698 | 184.698 | 184.698 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.488 | 3.488 | 3.488 | 1 |
| record_by_id (after stop) | latency p95 | ms | 172.176 | 172.176 | 172.176 | 1 |
| record_by_id (after stop) | latency p99 | ms | 184.698 | 184.698 | 184.698 | 1 |
| record_by_id (before recording) | latency max | ms | 4.612 | 4.612 | 4.612 | 1 |
| record_by_id (before recording) | latency p50 | ms | 0.938 | 0.938 | 0.938 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.85 | 1.85 | 1.85 | 1 |
| record_by_id (before recording) | latency p99 | ms | 4.612 | 4.612 | 4.612 | 1 |
| record_by_id (recording) | latency max | ms | 83.867 | 83.867 | 83.867 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.054 | 1.054 | 1.054 | 1 |
| record_by_id (recording) | latency p95 | ms | 8.55 | 8.55 | 8.55 | 1 |
| record_by_id (recording) | latency p99 | ms | 59.145 | 59.145 | 59.145 | 1 |
| record_delete (recording) | latency max | ms | 376.601 | 376.601 | 376.601 | 1 |
| record_delete (recording) | latency p50 | ms | 9.267 | 9.267 | 9.267 | 1 |
| record_delete (recording) | latency p95 | ms | 324.91 | 324.91 | 324.91 | 1 |
| record_delete (recording) | latency p99 | ms | 376.601 | 376.601 | 376.601 | 1 |
| recording | cgroup_current max | bytes | 835780608 | 835780608 | 835780608 | 1 |
| recording | cgroup_current p50 | bytes | 817860608 | 817860608 | 817860608 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642461 | 642461 | 642461 | 1 |
| recording | packets p50 | packets | 639847 | 639847 | 639847 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 356.538 | 356.538 | 356.538 | 1 |
| recording | start_delay p50 | ms | 27.033 | 27.033 | 27.033 | 1 |
| recording | start_request max | ms | 336.793 | 336.793 | 336.793 | 1 |
| recording | start_request p50 | ms | 11.175 | 11.175 | 11.175 | 1 |
| recording | stop_delay max | ms | 255.951 | 255.951 | 255.951 | 1 |
| recording | stop_delay p50 | ms | -3.723 | -3.723 | -3.723 | 1 |
| recording | stop_request max | ms | 256.786 | 256.786 | 256.786 | 1 |
| recording | stop_request p50 | ms | 0.347 | 0.347 | 0.347 | 1 |
| recording | truncated_bytes max | bytes | 180 | 180 | 180 | 1 |
| recording | truncated_bytes p50 | bytes | 72 | 72 | 72 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 629.578 | 629.578 | 629.578 | 1 |
| records_list (after stop) | latency p50 | ms | 275.361 | 275.361 | 275.361 | 1 |
| records_list (after stop) | latency p95 | ms | 598.985 | 598.985 | 598.985 | 1 |
| records_list (after stop) | latency p99 | ms | 629.578 | 629.578 | 629.578 | 1 |
| records_list (before recording) | latency max | ms | 397.086 | 397.086 | 397.086 | 1 |
| records_list (before recording) | latency p50 | ms | 344.963 | 344.963 | 344.963 | 1 |
| records_list (before recording) | latency p95 | ms | 371.573 | 371.573 | 371.573 | 1 |
| records_list (before recording) | latency p99 | ms | 397.086 | 397.086 | 397.086 | 1 |
| records_list (recording) | latency max | ms | 424.585 | 424.585 | 424.585 | 1 |
| records_list (recording) | latency p50 | ms | 348.947 | 348.947 | 348.947 | 1 |
| records_list (recording) | latency p95 | ms | 370.515 | 370.515 | 370.515 | 1 |
| records_list (recording) | latency p99 | ms | 403.04 | 403.04 | 403.04 | 1 |
| whole_run | cgroup_peak | bytes | 885690368 | 885690368 | 885690368 | 1 |
| whole_run | cpu_ms | ms | 278160 | 278160 | 278160 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 319774720 | 319774720 | 319774720 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
