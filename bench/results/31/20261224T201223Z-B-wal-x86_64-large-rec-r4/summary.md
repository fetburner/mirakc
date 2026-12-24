# B-wal (x86_64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:12:23+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 14.551 | 14.551 | 14.551 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.484 | 3.484 | 3.484 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.312 | 7.312 | 7.312 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 14.551 | 14.551 | 14.551 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.489 | 3.489 | 3.489 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.269 | 1.269 | 1.269 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.342 | 2.342 | 2.342 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.489 | 3.489 | 3.489 | 1 |
| programs_by_service (recording) | latency max | ms | 5.358 | 5.358 | 5.358 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.555 | 1.555 | 1.555 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.286 | 2.286 | 2.286 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.985 | 2.985 | 2.985 | 1 |
| record_by_id (after stop) | latency max | ms | 95.919 | 95.919 | 95.919 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.864 | 6.864 | 6.864 | 1 |
| record_by_id (after stop) | latency p95 | ms | 11.537 | 11.537 | 11.537 | 1 |
| record_by_id (after stop) | latency p99 | ms | 95.919 | 95.919 | 95.919 | 1 |
| record_by_id (before recording) | latency max | ms | 8.458 | 8.458 | 8.458 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.419 | 2.419 | 2.419 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.89 | 3.89 | 3.89 | 1 |
| record_by_id (before recording) | latency p99 | ms | 8.458 | 8.458 | 8.458 | 1 |
| record_by_id (recording) | latency max | ms | 585.109 | 585.109 | 585.109 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.627 | 2.627 | 2.627 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.805 | 3.805 | 3.805 | 1 |
| record_by_id (recording) | latency p99 | ms | 98.653 | 98.653 | 98.653 | 1 |
| record_delete (recording) | latency max | ms | 224.7 | 224.7 | 224.7 | 1 |
| record_delete (recording) | latency p50 | ms | 12.299 | 12.299 | 12.299 | 1 |
| record_delete (recording) | latency p95 | ms | 137.744 | 137.744 | 137.744 | 1 |
| record_delete (recording) | latency p99 | ms | 224.7 | 224.7 | 224.7 | 1 |
| recording | cgroup_current max | bytes | 821313536 | 821313536 | 821313536 | 1 |
| recording | cgroup_current p50 | bytes | 810967040 | 810967040 | 810967040 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640370 | 640370 | 640370 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 169.867 | 169.867 | 169.867 | 1 |
| recording | start_delay p50 | ms | 35.355 | 35.355 | 35.355 | 1 |
| recording | start_request max | ms | 146.989 | 146.989 | 146.989 | 1 |
| recording | start_request p50 | ms | 11.111 | 11.111 | 11.111 | 1 |
| recording | stop_delay max | ms | 59.271 | 59.271 | 59.271 | 1 |
| recording | stop_delay p50 | ms | -5.32 | -5.32 | -5.32 | 1 |
| recording | stop_request max | ms | 60.3 | 60.3 | 60.3 | 1 |
| recording | stop_request p50 | ms | 0.666 | 0.666 | 0.666 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 84 | 84 | 84 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 292.393 | 292.393 | 292.393 | 1 |
| records_list (after stop) | latency p50 | ms | 123.366 | 123.366 | 123.366 | 1 |
| records_list (after stop) | latency p95 | ms | 227.292 | 227.292 | 227.292 | 1 |
| records_list (after stop) | latency p99 | ms | 292.393 | 292.393 | 292.393 | 1 |
| records_list (before recording) | latency max | ms | 139.82 | 139.82 | 139.82 | 1 |
| records_list (before recording) | latency p50 | ms | 100.252 | 100.252 | 100.252 | 1 |
| records_list (before recording) | latency p95 | ms | 105.528 | 105.528 | 105.528 | 1 |
| records_list (before recording) | latency p99 | ms | 139.82 | 139.82 | 139.82 | 1 |
| records_list (recording) | latency max | ms | 248.704 | 248.704 | 248.704 | 1 |
| records_list (recording) | latency p50 | ms | 103.251 | 103.251 | 103.251 | 1 |
| records_list (recording) | latency p95 | ms | 111.27 | 111.27 | 111.27 | 1 |
| records_list (recording) | latency p99 | ms | 181.292 | 181.292 | 181.292 | 1 |
| whole_run | cgroup_peak | bytes | 869900288 | 869900288 | 869900288 | 1 |
| whole_run | cpu_ms | ms | 138520 | 138520 | 138520 | 1 |
| whole_run | database_file_updates | count | 9 | 9 | 9 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 312156160 | 312156160 | 312156160 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
