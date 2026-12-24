# B-delete-16m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:56:37+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 103.722 | 103.722 | 103.722 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.934 | 2.934 | 2.934 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 8.569 | 8.569 | 8.569 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 103.722 | 103.722 | 103.722 | 1 |
| programs_by_service (before recording) | latency max | ms | 8.62 | 8.62 | 8.62 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.196 | 1.196 | 1.196 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.7 | 1.7 | 1.7 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 8.566 | 8.566 | 8.566 | 1 |
| programs_by_service (recording) | latency max | ms | 6.357 | 6.357 | 6.357 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.393 | 1.393 | 1.393 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.87 | 1.87 | 1.87 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.346 | 3.346 | 3.346 | 1 |
| record_by_id (after stop) | latency max | ms | 11.842 | 11.842 | 11.842 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.034 | 6.034 | 6.034 | 1 |
| record_by_id (after stop) | latency p95 | ms | 10.712 | 10.712 | 10.712 | 1 |
| record_by_id (after stop) | latency p99 | ms | 11.842 | 11.842 | 11.842 | 1 |
| record_by_id (before recording) | latency max | ms | 29.841 | 29.841 | 29.841 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.218 | 3.218 | 3.218 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.143 | 5.143 | 5.143 | 1 |
| record_by_id (before recording) | latency p99 | ms | 12.647 | 12.647 | 12.647 | 1 |
| record_by_id (recording) | latency max | ms | 30.295 | 30.295 | 30.295 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.161 | 3.161 | 3.161 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.57 | 4.57 | 4.57 | 1 |
| record_by_id (recording) | latency p99 | ms | 5.689 | 5.689 | 5.689 | 1 |
| record_delete (recording) | latency max | ms | 111.161 | 111.161 | 111.161 | 1 |
| record_delete (recording) | latency p50 | ms | 9.505 | 9.505 | 9.505 | 1 |
| record_delete (recording) | latency p95 | ms | 57.255 | 57.255 | 57.255 | 1 |
| record_delete (recording) | latency p99 | ms | 111.161 | 111.161 | 111.161 | 1 |
| recording | cgroup_current max | bytes | 975310848 | 975310848 | 975310848 | 1 |
| recording | cgroup_current p50 | bytes | 923693056 | 923693056 | 923693056 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640021 | 640021 | 640021 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 59.442 | 59.442 | 59.442 | 1 |
| recording | start_delay p50 | ms | 25.022 | 25.022 | 25.022 | 1 |
| recording | start_request max | ms | 114.262 | 114.262 | 114.262 | 1 |
| recording | start_request p50 | ms | 8.136 | 8.136 | 8.136 | 1 |
| recording | stop_delay max | ms | 36.498 | 36.498 | 36.498 | 1 |
| recording | stop_delay p50 | ms | -6.165 | -6.165 | -6.165 | 1 |
| recording | stop_request max | ms | 37.351 | 37.351 | 37.351 | 1 |
| recording | stop_request p50 | ms | 1.365 | 1.365 | 1.365 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 48 | 48 | 48 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 232.528 | 232.528 | 232.528 | 1 |
| records_list (after stop) | latency p50 | ms | 99.119 | 99.119 | 99.119 | 1 |
| records_list (after stop) | latency p95 | ms | 156.178 | 156.178 | 156.178 | 1 |
| records_list (after stop) | latency p99 | ms | 232.528 | 232.528 | 232.528 | 1 |
| records_list (before recording) | latency max | ms | 107.959 | 107.959 | 107.959 | 1 |
| records_list (before recording) | latency p50 | ms | 82.198 | 82.198 | 82.198 | 1 |
| records_list (before recording) | latency p95 | ms | 89.789 | 89.789 | 89.789 | 1 |
| records_list (before recording) | latency p99 | ms | 101.401 | 101.401 | 101.401 | 1 |
| records_list (recording) | latency max | ms | 138.678 | 138.678 | 138.678 | 1 |
| records_list (recording) | latency p50 | ms | 84.313 | 84.313 | 84.313 | 1 |
| records_list (recording) | latency p95 | ms | 92.7 | 92.7 | 92.7 | 1 |
| records_list (recording) | latency p99 | ms | 118.079 | 118.079 | 118.079 | 1 |
| schedule_add (after stop) | latency max | ms | 139.853 | 139.853 | 139.853 | 1 |
| schedule_add (after stop) | latency p50 | ms | 15.212 | 15.212 | 15.212 | 1 |
| schedule_add (after stop) | latency p95 | ms | 132.085 | 132.085 | 132.085 | 1 |
| schedule_add (after stop) | latency p99 | ms | 139.853 | 139.853 | 139.853 | 1 |
| schedule_add (before recording) | latency max | ms | 16.017 | 16.017 | 16.017 | 1 |
| schedule_add (before recording) | latency p50 | ms | 11.157 | 11.157 | 11.157 | 1 |
| schedule_add (before recording) | latency p95 | ms | 15.247 | 15.247 | 15.247 | 1 |
| schedule_add (before recording) | latency p99 | ms | 15.788 | 15.788 | 15.788 | 1 |
| schedule_add (recording) | latency max | ms | 157.394 | 157.394 | 157.394 | 1 |
| schedule_add (recording) | latency p50 | ms | 11.283 | 11.283 | 11.283 | 1 |
| schedule_add (recording) | latency p95 | ms | 14.829 | 14.829 | 14.829 | 1 |
| schedule_add (recording) | latency p99 | ms | 128.852 | 128.852 | 128.852 | 1 |
| whole_run | cgroup_peak | bytes | 1002000384 | 1002000384 | 1002000384 | 1 |
| whole_run | cpu_ms | ms | 130080 | 130080 | 130080 | 1 |
| whole_run | database_file_updates | count | 1353 | 1353 | 1353 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 470716416 | 470716416 | 470716416 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
