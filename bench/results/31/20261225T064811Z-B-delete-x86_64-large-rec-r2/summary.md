# B-delete (x86_64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:48:11+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 96.654 | 96.654 | 96.654 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.525 | 2.525 | 2.525 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.253 | 7.253 | 7.253 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 96.654 | 96.654 | 96.654 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.024 | 3.024 | 3.024 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.011 | 1.011 | 1.011 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.394 | 1.394 | 1.394 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.481 | 1.481 | 1.481 | 1 |
| programs_by_service (recording) | latency max | ms | 3.242 | 3.242 | 3.242 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.098 | 1.098 | 1.098 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.444 | 1.444 | 1.444 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.832 | 1.832 | 1.832 | 1 |
| record_by_id (after stop) | latency max | ms | 15.287 | 15.287 | 15.287 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.216 | 3.216 | 3.216 | 1 |
| record_by_id (after stop) | latency p95 | ms | 5.485 | 5.485 | 5.485 | 1 |
| record_by_id (after stop) | latency p99 | ms | 15.287 | 15.287 | 15.287 | 1 |
| record_by_id (before recording) | latency max | ms | 4.506 | 4.506 | 4.506 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.469 | 1.469 | 1.469 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.339 | 3.339 | 3.339 | 1 |
| record_by_id (before recording) | latency p99 | ms | 3.868 | 3.868 | 3.868 | 1 |
| record_by_id (recording) | latency max | ms | 50.416 | 50.416 | 50.416 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.332 | 1.332 | 1.332 | 1 |
| record_by_id (recording) | latency p95 | ms | 1.96 | 1.96 | 1.96 | 1 |
| record_by_id (recording) | latency p99 | ms | 8.669 | 8.669 | 8.669 | 1 |
| record_delete (recording) | latency max | ms | 91.719 | 91.719 | 91.719 | 1 |
| record_delete (recording) | latency p50 | ms | 9.077 | 9.077 | 9.077 | 1 |
| record_delete (recording) | latency p95 | ms | 51.655 | 51.655 | 51.655 | 1 |
| record_delete (recording) | latency p99 | ms | 91.719 | 91.719 | 91.719 | 1 |
| recording | cgroup_current max | bytes | 848564224 | 848564224 | 848564224 | 1 |
| recording | cgroup_current p50 | bytes | 843649024 | 843649024 | 843649024 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640021 | 640021 | 640021 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 80.457 | 80.457 | 80.457 | 1 |
| recording | start_delay p50 | ms | 28.885 | 28.885 | 28.885 | 1 |
| recording | start_request max | ms | 126.086 | 126.086 | 126.086 | 1 |
| recording | start_request p50 | ms | 9.834 | 9.834 | 9.834 | 1 |
| recording | stop_delay max | ms | 42.322 | 42.322 | 42.322 | 1 |
| recording | stop_delay p50 | ms | -3.492 | -3.492 | -3.492 | 1 |
| recording | stop_request max | ms | 43.535 | 43.535 | 43.535 | 1 |
| recording | stop_request p50 | ms | 0.59 | 0.59 | 0.59 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 201.636 | 201.636 | 201.636 | 1 |
| records_list (after stop) | latency p50 | ms | 87.992 | 87.992 | 87.992 | 1 |
| records_list (after stop) | latency p95 | ms | 108.024 | 108.024 | 108.024 | 1 |
| records_list (after stop) | latency p99 | ms | 201.636 | 201.636 | 201.636 | 1 |
| records_list (before recording) | latency max | ms | 93.799 | 93.799 | 93.799 | 1 |
| records_list (before recording) | latency p50 | ms | 75.945 | 75.945 | 75.945 | 1 |
| records_list (before recording) | latency p95 | ms | 79.68 | 79.68 | 79.68 | 1 |
| records_list (before recording) | latency p99 | ms | 81.196 | 81.196 | 81.196 | 1 |
| records_list (recording) | latency max | ms | 119.762 | 119.762 | 119.762 | 1 |
| records_list (recording) | latency p50 | ms | 73.307 | 73.307 | 73.307 | 1 |
| records_list (recording) | latency p95 | ms | 79.544 | 79.544 | 79.544 | 1 |
| records_list (recording) | latency p99 | ms | 95.269 | 95.269 | 95.269 | 1 |
| whole_run | cgroup_peak | bytes | 897351680 | 897351680 | 897351680 | 1 |
| whole_run | cpu_ms | ms | 118480 | 118480 | 118480 | 1 |
| whole_run | database_file_updates | count | 203 | 203 | 203 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 334741504 | 334741504 | 334741504 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
