# B-wal (x86_64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:39:03+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 140.034 | 140.034 | 140.034 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.106 | 2.106 | 2.106 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 128.095 | 128.095 | 128.095 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 140.034 | 140.034 | 140.034 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.153 | 1.153 | 1.153 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.822 | 0.822 | 0.822 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.067 | 1.067 | 1.067 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.147 | 1.147 | 1.147 | 1 |
| programs_by_service (recording) | latency max | ms | 4.48 | 4.48 | 4.48 | 1 |
| programs_by_service (recording) | latency p50 | ms | 0.986 | 0.986 | 0.986 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.25 | 1.25 | 1.25 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.678 | 1.678 | 1.678 | 1 |
| record_by_id (after stop) | latency max | ms | 125.98 | 125.98 | 125.98 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.724 | 4.724 | 4.724 | 1 |
| record_by_id (after stop) | latency p95 | ms | 94.756 | 94.756 | 94.756 | 1 |
| record_by_id (after stop) | latency p99 | ms | 125.98 | 125.98 | 125.98 | 1 |
| record_by_id (before recording) | latency max | ms | 10.003 | 10.003 | 10.003 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.46 | 1.46 | 1.46 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.189 | 2.189 | 2.189 | 1 |
| record_by_id (before recording) | latency p99 | ms | 4.95 | 4.95 | 4.95 | 1 |
| record_by_id (recording) | latency max | ms | 994.625 | 994.625 | 994.625 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.576 | 1.576 | 1.576 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.383 | 2.383 | 2.383 | 1 |
| record_by_id (recording) | latency p99 | ms | 34.005 | 34.005 | 34.005 | 1 |
| record_delete (recording) | latency max | ms | 303.128 | 303.128 | 303.128 | 1 |
| record_delete (recording) | latency p50 | ms | 2.572 | 2.572 | 2.572 | 1 |
| record_delete (recording) | latency p95 | ms | 197.796 | 197.796 | 197.796 | 1 |
| record_delete (recording) | latency p99 | ms | 303.128 | 303.128 | 303.128 | 1 |
| recording | cgroup_current max | bytes | 858509312 | 858509312 | 858509312 | 1 |
| recording | cgroup_current p50 | bytes | 821350400 | 821350400 | 821350400 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 646296 | 646296 | 646296 | 1 |
| recording | packets p50 | packets | 639324 | 639324 | 639324 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 425.227 | 425.227 | 425.227 | 1 |
| recording | start_delay p50 | ms | 33.647 | 33.647 | 33.647 | 1 |
| recording | start_request max | ms | 480.12 | 480.12 | 480.12 | 1 |
| recording | start_request p50 | ms | 65.017 | 65.017 | 65.017 | 1 |
| recording | stop_delay max | ms | 55.999 | 55.999 | 55.999 | 1 |
| recording | stop_delay p50 | ms | -6.048 | -6.048 | -6.048 | 1 |
| recording | stop_request max | ms | 58.81 | 58.81 | 58.81 | 1 |
| recording | stop_request p50 | ms | 0.521 | 0.521 | 0.521 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 54 | 54 | 54 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 180.943 | 180.943 | 180.943 | 1 |
| records_list (after stop) | latency p50 | ms | 100.315 | 100.315 | 100.315 | 1 |
| records_list (after stop) | latency p95 | ms | 177.267 | 177.267 | 177.267 | 1 |
| records_list (after stop) | latency p99 | ms | 180.943 | 180.943 | 180.943 | 1 |
| records_list (before recording) | latency max | ms | 119.18 | 119.18 | 119.18 | 1 |
| records_list (before recording) | latency p50 | ms | 88.147 | 88.147 | 88.147 | 1 |
| records_list (before recording) | latency p95 | ms | 96.072 | 96.072 | 96.072 | 1 |
| records_list (before recording) | latency p99 | ms | 111.925 | 111.925 | 111.925 | 1 |
| records_list (recording) | latency max | ms | 388.416 | 388.416 | 388.416 | 1 |
| records_list (recording) | latency p50 | ms | 89.513 | 89.513 | 89.513 | 1 |
| records_list (recording) | latency p95 | ms | 99.05 | 99.05 | 99.05 | 1 |
| records_list (recording) | latency p99 | ms | 152.795 | 152.795 | 152.795 | 1 |
| whole_run | cgroup_peak | bytes | 889794560 | 889794560 | 889794560 | 1 |
| whole_run | cpu_ms | ms | 124960 | 124960 | 124960 | 1 |
| whole_run | database_file_updates | count | 8 | 8 | 8 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 330969088 | 330969088 | 330969088 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
