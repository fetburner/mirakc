# B-delete (x86_64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:22:13+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 232.476 | 232.476 | 232.476 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.08 | 7.08 | 7.08 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.848 | 11.848 | 11.848 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 232.476 | 232.476 | 232.476 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.134 | 5.134 | 5.134 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.448 | 1.448 | 1.448 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.115 | 3.115 | 3.115 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.134 | 5.134 | 5.134 | 1 |
| programs_by_service (recording) | latency max | ms | 5.456 | 5.456 | 5.456 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.687 | 1.687 | 1.687 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.088 | 3.088 | 3.088 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.004 | 4.004 | 4.004 | 1 |
| record_by_id (after stop) | latency max | ms | 108.394 | 108.394 | 108.394 | 1 |
| record_by_id (after stop) | latency p50 | ms | 9.058 | 9.058 | 9.058 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.277 | 14.277 | 14.277 | 1 |
| record_by_id (after stop) | latency p99 | ms | 108.394 | 108.394 | 108.394 | 1 |
| record_by_id (before recording) | latency max | ms | 8.508 | 8.508 | 8.508 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.555 | 3.555 | 3.555 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.212 | 5.212 | 5.212 | 1 |
| record_by_id (before recording) | latency p99 | ms | 8.508 | 8.508 | 8.508 | 1 |
| record_by_id (recording) | latency max | ms | 55.058 | 55.058 | 55.058 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.699 | 3.699 | 3.699 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.307 | 5.307 | 5.307 | 1 |
| record_by_id (recording) | latency p99 | ms | 17.015 | 17.015 | 17.015 | 1 |
| record_delete (recording) | latency max | ms | 112.673 | 112.673 | 112.673 | 1 |
| record_delete (recording) | latency p50 | ms | 12.413 | 12.413 | 12.413 | 1 |
| record_delete (recording) | latency p95 | ms | 64.34 | 64.34 | 64.34 | 1 |
| record_delete (recording) | latency p99 | ms | 112.673 | 112.673 | 112.673 | 1 |
| recording | cgroup_current max | bytes | 814243840 | 814243840 | 814243840 | 1 |
| recording | cgroup_current p50 | bytes | 812609536 | 812609536 | 812609536 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640544 | 640544 | 640544 | 1 |
| recording | packets p50 | packets | 638627 | 638627 | 638627 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 73.746 | 73.746 | 73.746 | 1 |
| recording | start_delay p50 | ms | 40.038 | 40.038 | 40.038 | 1 |
| recording | start_request max | ms | 163.199 | 163.199 | 163.199 | 1 |
| recording | start_request p50 | ms | 12.595 | 12.595 | 12.595 | 1 |
| recording | stop_delay max | ms | 49.466 | 49.466 | 49.466 | 1 |
| recording | stop_delay p50 | ms | -2.465 | -2.465 | -2.465 | 1 |
| recording | stop_request max | ms | 51.205 | 51.205 | 51.205 | 1 |
| recording | stop_request p50 | ms | 0.49 | 0.49 | 0.49 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 84 | 84 | 84 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 345.072 | 345.072 | 345.072 | 1 |
| records_list (after stop) | latency p50 | ms | 164.11 | 164.11 | 164.11 | 1 |
| records_list (after stop) | latency p95 | ms | 228.57 | 228.57 | 228.57 | 1 |
| records_list (after stop) | latency p99 | ms | 345.072 | 345.072 | 345.072 | 1 |
| records_list (before recording) | latency max | ms | 205.618 | 205.618 | 205.618 | 1 |
| records_list (before recording) | latency p50 | ms | 138.092 | 138.092 | 138.092 | 1 |
| records_list (before recording) | latency p95 | ms | 156.987 | 156.987 | 156.987 | 1 |
| records_list (before recording) | latency p99 | ms | 205.618 | 205.618 | 205.618 | 1 |
| records_list (recording) | latency max | ms | 213.677 | 213.677 | 213.677 | 1 |
| records_list (recording) | latency p50 | ms | 141.373 | 141.373 | 141.373 | 1 |
| records_list (recording) | latency p95 | ms | 150.716 | 150.716 | 150.716 | 1 |
| records_list (recording) | latency p99 | ms | 201.51 | 201.51 | 201.51 | 1 |
| whole_run | cgroup_peak | bytes | 863158272 | 863158272 | 863158272 | 1 |
| whole_run | cpu_ms | ms | 156000 | 156000 | 156000 | 1 |
| whole_run | database_file_updates | count | 225 | 225 | 225 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 317689856 | 317689856 | 317689856 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
