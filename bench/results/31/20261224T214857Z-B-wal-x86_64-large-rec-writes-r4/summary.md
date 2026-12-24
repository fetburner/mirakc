# B-wal (x86_64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:48:57+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.787 | 10.787 | 10.787 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.147 | 4.147 | 4.147 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.687 | 9.687 | 9.687 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.787 | 10.787 | 10.787 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.614 | 2.614 | 2.614 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.447 | 1.447 | 1.447 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.273 | 2.273 | 2.273 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.614 | 2.614 | 2.614 | 1 |
| programs_by_service (recording) | latency max | ms | 8.639 | 8.639 | 8.639 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.629 | 1.629 | 1.629 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.42 | 2.42 | 2.42 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.105 | 3.105 | 3.105 | 1 |
| record_by_id (after stop) | latency max | ms | 144.135 | 144.135 | 144.135 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.508 | 6.508 | 6.508 | 1 |
| record_by_id (after stop) | latency p95 | ms | 11.062 | 11.062 | 11.062 | 1 |
| record_by_id (after stop) | latency p99 | ms | 144.135 | 144.135 | 144.135 | 1 |
| record_by_id (before recording) | latency max | ms | 98.272 | 98.272 | 98.272 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.141 | 3.141 | 3.141 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.806 | 4.806 | 4.806 | 1 |
| record_by_id (before recording) | latency p99 | ms | 98.272 | 98.272 | 98.272 | 1 |
| record_by_id (recording) | latency max | ms | 421.567 | 421.567 | 421.567 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.035 | 3.035 | 3.035 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.879 | 4.879 | 4.879 | 1 |
| record_by_id (recording) | latency p99 | ms | 83.05 | 83.05 | 83.05 | 1 |
| record_delete (recording) | latency max | ms | 229.346 | 229.346 | 229.346 | 1 |
| record_delete (recording) | latency p50 | ms | 5.036 | 5.036 | 5.036 | 1 |
| record_delete (recording) | latency p95 | ms | 141.076 | 141.076 | 141.076 | 1 |
| record_delete (recording) | latency p99 | ms | 229.346 | 229.346 | 229.346 | 1 |
| recording | cgroup_current max | bytes | 880889856 | 880889856 | 880889856 | 1 |
| recording | cgroup_current p50 | bytes | 822886400 | 822886400 | 822886400 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638976 | 638976 | 638976 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 187.602 | 187.602 | 187.602 | 1 |
| recording | start_delay p50 | ms | 33.723 | 33.723 | 33.723 | 1 |
| recording | start_request max | ms | 229.39 | 229.39 | 229.39 | 1 |
| recording | start_request p50 | ms | 6.729 | 6.729 | 6.729 | 1 |
| recording | stop_delay max | ms | 25.508 | 25.508 | 25.508 | 1 |
| recording | stop_delay p50 | ms | -6.476 | -6.476 | -6.476 | 1 |
| recording | stop_request max | ms | 30.386 | 30.386 | 30.386 | 1 |
| recording | stop_request p50 | ms | 1.041 | 1.041 | 1.041 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 251.159 | 251.159 | 251.159 | 1 |
| records_list (after stop) | latency p50 | ms | 122.421 | 122.421 | 122.421 | 1 |
| records_list (after stop) | latency p95 | ms | 237.796 | 237.796 | 237.796 | 1 |
| records_list (after stop) | latency p99 | ms | 251.159 | 251.159 | 251.159 | 1 |
| records_list (before recording) | latency max | ms | 238.82 | 238.82 | 238.82 | 1 |
| records_list (before recording) | latency p50 | ms | 100.187 | 100.187 | 100.187 | 1 |
| records_list (before recording) | latency p95 | ms | 107.254 | 107.254 | 107.254 | 1 |
| records_list (before recording) | latency p99 | ms | 238.82 | 238.82 | 238.82 | 1 |
| records_list (recording) | latency max | ms | 257.258 | 257.258 | 257.258 | 1 |
| records_list (recording) | latency p50 | ms | 103.204 | 103.204 | 103.204 | 1 |
| records_list (recording) | latency p95 | ms | 111.958 | 111.958 | 111.958 | 1 |
| records_list (recording) | latency p99 | ms | 202.001 | 202.001 | 202.001 | 1 |
| schedule_add (after stop) | latency max | ms | 196.925 | 196.925 | 196.925 | 1 |
| schedule_add (after stop) | latency p50 | ms | 5.828 | 5.828 | 5.828 | 1 |
| schedule_add (after stop) | latency p95 | ms | 144.939 | 144.939 | 144.939 | 1 |
| schedule_add (after stop) | latency p99 | ms | 196.925 | 196.925 | 196.925 | 1 |
| schedule_add (before recording) | latency max | ms | 200.712 | 200.712 | 200.712 | 1 |
| schedule_add (before recording) | latency p50 | ms | 16.287 | 16.287 | 16.287 | 1 |
| schedule_add (before recording) | latency p95 | ms | 133.222 | 133.222 | 133.222 | 1 |
| schedule_add (before recording) | latency p99 | ms | 200.712 | 200.712 | 200.712 | 1 |
| schedule_add (recording) | latency max | ms | 422.449 | 422.449 | 422.449 | 1 |
| schedule_add (recording) | latency p50 | ms | 4.081 | 4.081 | 4.081 | 1 |
| schedule_add (recording) | latency p95 | ms | 136.363 | 136.363 | 136.363 | 1 |
| schedule_add (recording) | latency p99 | ms | 156.614 | 156.614 | 156.614 | 1 |
| whole_run | cgroup_peak | bytes | 883802112 | 883802112 | 883802112 | 1 |
| whole_run | cpu_ms | ms | 140530 | 140530 | 140530 | 1 |
| whole_run | database_file_updates | count | 25 | 25 | 25 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 329764864 | 329764864 | 329764864 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
