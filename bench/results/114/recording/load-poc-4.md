# poc (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T04:24:33+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 49.474 | 49.474 | 49.474 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 5.361 | 5.361 | 5.361 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.944 | 12.944 | 12.944 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 49.474 | 49.474 | 49.474 | 1 |
| programs_by_service (before recording) | latency max | ms | 9.435 | 9.435 | 9.435 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.58 | 1.58 | 1.58 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.465 | 2.465 | 2.465 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 8.946 | 8.946 | 8.946 | 1 |
| programs_by_service (recording) | latency max | ms | 41.032 | 41.032 | 41.032 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.585 | 1.585 | 1.585 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.259 | 2.259 | 2.259 | 1 |
| programs_by_service (recording) | latency p99 | ms | 11.544 | 11.544 | 11.544 | 1 |
| record_by_id (after stop) | latency max | ms | 20.743 | 20.743 | 20.743 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.603 | 6.603 | 6.603 | 1 |
| record_by_id (after stop) | latency p95 | ms | 12.8 | 12.8 | 12.8 | 1 |
| record_by_id (after stop) | latency p99 | ms | 20.743 | 20.743 | 20.743 | 1 |
| record_by_id (before recording) | latency max | ms | 36.376 | 36.376 | 36.376 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.436 | 1.436 | 1.436 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.305 | 2.305 | 2.305 | 1 |
| record_by_id (before recording) | latency p99 | ms | 8.899 | 8.899 | 8.899 | 1 |
| record_by_id (recording) | latency max | ms | 32.913 | 32.913 | 32.913 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.467 | 1.467 | 1.467 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.373 | 2.373 | 2.373 | 1 |
| record_by_id (recording) | latency p99 | ms | 7.906 | 7.906 | 7.906 | 1 |
| record_delete (recording) | latency max | ms | 40.957 | 40.957 | 40.957 | 1 |
| record_delete (recording) | latency p50 | ms | 2.669 | 2.669 | 2.669 | 1 |
| record_delete (recording) | latency p95 | ms | 37.629 | 37.629 | 37.629 | 1 |
| record_delete (recording) | latency p99 | ms | 40.957 | 40.957 | 40.957 | 1 |
| recording | cgroup_current max | bytes | 581218304 | 581218304 | 581218304 | 1 |
| recording | cgroup_current p50 | bytes | 580360192 | 580360192 | 580360192 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638453 | 638453 | 638453 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 78.431 | 78.431 | 78.431 | 1 |
| recording | start_delay p50 | ms | 34.409 | 34.409 | 34.409 | 1 |
| recording | start_request max | ms | 43.041 | 43.041 | 43.041 | 1 |
| recording | start_request p50 | ms | 7.403 | 7.403 | 7.403 | 1 |
| recording | stop_delay max | ms | -0.505 | -0.505 | -0.505 | 1 |
| recording | stop_delay p50 | ms | -9.236 | -9.236 | -9.236 | 1 |
| recording | stop_request max | ms | 2.116 | 2.116 | 2.116 | 1 |
| recording | stop_request p50 | ms | 0.852 | 0.852 | 0.852 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 124 | 124 | 124 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 50.724 | 50.724 | 50.724 | 1 |
| records_list (after stop) | latency p50 | ms | 19.314 | 19.314 | 19.314 | 1 |
| records_list (after stop) | latency p95 | ms | 25.888 | 25.888 | 25.888 | 1 |
| records_list (after stop) | latency p99 | ms | 50.724 | 50.724 | 50.724 | 1 |
| records_list (before recording) | latency max | ms | 55.413 | 55.413 | 55.413 | 1 |
| records_list (before recording) | latency p50 | ms | 16.385 | 16.385 | 16.385 | 1 |
| records_list (before recording) | latency p95 | ms | 18.332 | 18.332 | 18.332 | 1 |
| records_list (before recording) | latency p99 | ms | 30.364 | 30.364 | 30.364 | 1 |
| records_list (recording) | latency max | ms | 56.09 | 56.09 | 56.09 | 1 |
| records_list (recording) | latency p50 | ms | 16.285 | 16.285 | 16.285 | 1 |
| records_list (recording) | latency p95 | ms | 18.109 | 18.109 | 18.109 | 1 |
| records_list (recording) | latency p99 | ms | 31.897 | 31.897 | 31.897 | 1 |
| whole_run | cgroup_peak | bytes | 604160000 | 604160000 | 604160000 | 1 |
| whole_run | cpu_ms | ms | 37090 | 37090 | 37090 | 1 |
| whole_run | database_file_updates | count | 0 | 0 | 0 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 17 | 17 | 17 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 73216000 | 73216000 | 73216000 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
