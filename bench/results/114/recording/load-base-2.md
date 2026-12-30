# base (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T04:10:54+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 24.113 | 24.113 | 24.113 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.721 | 4.721 | 4.721 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.216 | 11.216 | 11.216 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 24.113 | 24.113 | 24.113 | 1 |
| programs_by_service (before recording) | latency max | ms | 14.548 | 14.548 | 14.548 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.479 | 1.479 | 1.479 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.256 | 2.256 | 2.256 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 7.572 | 7.572 | 7.572 | 1 |
| programs_by_service (recording) | latency max | ms | 36.997 | 36.997 | 36.997 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.606 | 1.606 | 1.606 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.144 | 2.144 | 2.144 | 1 |
| programs_by_service (recording) | latency p99 | ms | 14.102 | 14.102 | 14.102 | 1 |
| record_by_id (after stop) | latency max | ms | 19.555 | 19.555 | 19.555 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.129 | 6.129 | 6.129 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.291 | 14.291 | 14.291 | 1 |
| record_by_id (after stop) | latency p99 | ms | 19.555 | 19.555 | 19.555 | 1 |
| record_by_id (before recording) | latency max | ms | 22.043 | 22.043 | 22.043 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.253 | 1.253 | 1.253 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.159 | 2.159 | 2.159 | 1 |
| record_by_id (before recording) | latency p99 | ms | 6.141 | 6.141 | 6.141 | 1 |
| record_by_id (recording) | latency max | ms | 37.503 | 37.503 | 37.503 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.493 | 1.493 | 1.493 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.378 | 2.378 | 2.378 | 1 |
| record_by_id (recording) | latency p99 | ms | 14.843 | 14.843 | 14.843 | 1 |
| record_delete (recording) | latency max | ms | 38.336 | 38.336 | 38.336 | 1 |
| record_delete (recording) | latency p50 | ms | 2.512 | 2.512 | 2.512 | 1 |
| record_delete (recording) | latency p95 | ms | 34.123 | 34.123 | 34.123 | 1 |
| record_delete (recording) | latency p99 | ms | 38.336 | 38.336 | 38.336 | 1 |
| recording | cgroup_current max | bytes | 580366336 | 580366336 | 580366336 | 1 |
| recording | cgroup_current p50 | bytes | 579555328 | 579555328 | 579555328 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638453 | 638453 | 638453 | 1 |
| recording | packets p50 | packets | 638104 | 638104 | 638104 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 72.033 | 72.033 | 72.033 | 1 |
| recording | start_delay p50 | ms | 34.753 | 34.753 | 34.753 | 1 |
| recording | start_request max | ms | 41.941 | 41.941 | 41.941 | 1 |
| recording | start_request p50 | ms | 8.227 | 8.227 | 8.227 | 1 |
| recording | stop_delay max | ms | -0.509 | -0.509 | -0.509 | 1 |
| recording | stop_delay p50 | ms | -7.263 | -7.263 | -7.263 | 1 |
| recording | stop_request max | ms | 2.066 | 2.066 | 2.066 | 1 |
| recording | stop_request p50 | ms | 0.686 | 0.686 | 0.686 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 26.921 | 26.921 | 26.921 | 1 |
| records_list (after stop) | latency p50 | ms | 19.699 | 19.699 | 19.699 | 1 |
| records_list (after stop) | latency p95 | ms | 24.743 | 24.743 | 24.743 | 1 |
| records_list (after stop) | latency p99 | ms | 26.921 | 26.921 | 26.921 | 1 |
| records_list (before recording) | latency max | ms | 36.064 | 36.064 | 36.064 | 1 |
| records_list (before recording) | latency p50 | ms | 15.135 | 15.135 | 15.135 | 1 |
| records_list (before recording) | latency p95 | ms | 17.635 | 17.635 | 17.635 | 1 |
| records_list (before recording) | latency p99 | ms | 27.962 | 27.962 | 27.962 | 1 |
| records_list (recording) | latency max | ms | 42.692 | 42.692 | 42.692 | 1 |
| records_list (recording) | latency p50 | ms | 16.413 | 16.413 | 16.413 | 1 |
| records_list (recording) | latency p95 | ms | 17.843 | 17.843 | 17.843 | 1 |
| records_list (recording) | latency p99 | ms | 29.81 | 29.81 | 29.81 | 1 |
| whole_run | cgroup_peak | bytes | 603545600 | 603545600 | 603545600 | 1 |
| whole_run | cpu_ms | ms | 37920 | 37920 | 37920 | 1 |
| whole_run | database_file_updates | count | 0 | 0 | 0 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 17 | 17 | 17 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 71880704 | 71880704 | 71880704 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
