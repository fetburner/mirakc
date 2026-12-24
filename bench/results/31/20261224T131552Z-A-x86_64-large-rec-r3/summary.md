# A (x86_64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T13:15:52+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 5.837 | 5.837 | 5.837 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.596 | 2.596 | 2.596 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.462 | 5.462 | 5.462 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 5.837 | 5.837 | 5.837 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.008 | 2.008 | 2.008 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.065 | 1.065 | 1.065 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.358 | 1.358 | 1.358 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.008 | 2.008 | 2.008 | 1 |
| programs_by_service (recording) | latency max | ms | 4.711 | 4.711 | 4.711 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.404 | 1.404 | 1.404 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.762 | 1.762 | 1.762 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.526 | 2.526 | 2.526 | 1 |
| record_by_id (after stop) | latency max | ms | 171.904 | 171.904 | 171.904 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.932 | 5.932 | 5.932 | 1 |
| record_by_id (after stop) | latency p95 | ms | 169.42 | 169.42 | 169.42 | 1 |
| record_by_id (after stop) | latency p99 | ms | 171.904 | 171.904 | 171.904 | 1 |
| record_by_id (before recording) | latency max | ms | 17.653 | 17.653 | 17.653 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.165 | 1.165 | 1.165 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.973 | 1.973 | 1.973 | 1 |
| record_by_id (before recording) | latency p99 | ms | 17.653 | 17.653 | 17.653 | 1 |
| record_by_id (recording) | latency max | ms | 74.248 | 74.248 | 74.248 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.384 | 1.384 | 1.384 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.302 | 2.302 | 2.302 | 1 |
| record_by_id (recording) | latency p99 | ms | 17.875 | 17.875 | 17.875 | 1 |
| record_delete (recording) | latency max | ms | 319.208 | 319.208 | 319.208 | 1 |
| record_delete (recording) | latency p50 | ms | 10.414 | 10.414 | 10.414 | 1 |
| record_delete (recording) | latency p95 | ms | 273.129 | 273.129 | 273.129 | 1 |
| record_delete (recording) | latency p99 | ms | 319.208 | 319.208 | 319.208 | 1 |
| recording | cgroup_current max | bytes | 847593472 | 847593472 | 847593472 | 1 |
| recording | cgroup_current p50 | bytes | 829837312 | 829837312 | 829837312 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641764 | 641764 | 641764 | 1 |
| recording | packets p50 | packets | 640370 | 640370 | 640370 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 34.034 | 34.034 | 34.034 | 1 |
| recording | start_delay p50 | ms | 23.434 | 23.434 | 23.434 | 1 |
| recording | start_request max | ms | 103.936 | 103.936 | 103.936 | 1 |
| recording | start_request p50 | ms | 9.354 | 9.354 | 9.354 | 1 |
| recording | stop_delay max | ms | 217.203 | 217.203 | 217.203 | 1 |
| recording | stop_delay p50 | ms | -1.01 | -1.01 | -1.01 | 1 |
| recording | stop_request max | ms | 228.556 | 228.556 | 228.556 | 1 |
| recording | stop_request p50 | ms | 4.669 | 4.669 | 4.669 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 128 | 128 | 128 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 408.233 | 408.233 | 408.233 | 1 |
| records_list (after stop) | latency p50 | ms | 289.851 | 289.851 | 289.851 | 1 |
| records_list (after stop) | latency p95 | ms | 378.679 | 378.679 | 378.679 | 1 |
| records_list (after stop) | latency p99 | ms | 408.233 | 408.233 | 408.233 | 1 |
| records_list (before recording) | latency max | ms | 375.573 | 375.573 | 375.573 | 1 |
| records_list (before recording) | latency p50 | ms | 345.314 | 345.314 | 345.314 | 1 |
| records_list (before recording) | latency p95 | ms | 360.189 | 360.189 | 360.189 | 1 |
| records_list (before recording) | latency p99 | ms | 375.573 | 375.573 | 375.573 | 1 |
| records_list (recording) | latency max | ms | 419.885 | 419.885 | 419.885 | 1 |
| records_list (recording) | latency p50 | ms | 350.707 | 350.707 | 350.707 | 1 |
| records_list (recording) | latency p95 | ms | 375.001 | 375.001 | 375.001 | 1 |
| records_list (recording) | latency p99 | ms | 410.529 | 410.529 | 410.529 | 1 |
| whole_run | cgroup_peak | bytes | 900329472 | 900329472 | 900329472 | 1 |
| whole_run | cpu_ms | ms | 277970 | 277970 | 277970 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 316280832 | 316280832 | 316280832 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
