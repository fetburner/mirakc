# A-prime (x86_64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T13:37:56+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 21.689 | 21.689 | 21.689 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.171 | 7.171 | 7.171 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 15.026 | 15.026 | 15.026 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 21.689 | 21.689 | 21.689 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.247 | 5.247 | 5.247 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.607 | 1.607 | 1.607 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.035 | 3.035 | 3.035 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.247 | 5.247 | 5.247 | 1 |
| programs_by_service (recording) | latency max | ms | 10.778 | 10.778 | 10.778 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.911 | 1.911 | 1.911 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.409 | 3.409 | 3.409 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.601 | 4.601 | 4.601 | 1 |
| record_by_id (after stop) | latency max | ms | 45.198 | 45.198 | 45.198 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.773 | 10.773 | 10.773 | 1 |
| record_by_id (after stop) | latency p95 | ms | 22.354 | 22.354 | 22.354 | 1 |
| record_by_id (after stop) | latency p99 | ms | 45.198 | 45.198 | 45.198 | 1 |
| record_by_id (before recording) | latency max | ms | 32.05 | 32.05 | 32.05 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.487 | 3.487 | 3.487 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.886 | 4.886 | 4.886 | 1 |
| record_by_id (before recording) | latency p99 | ms | 32.05 | 32.05 | 32.05 | 1 |
| record_by_id (recording) | latency max | ms | 147.654 | 147.654 | 147.654 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.959 | 3.959 | 3.959 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.471 | 6.471 | 6.471 | 1 |
| record_by_id (recording) | latency p99 | ms | 58.574 | 58.574 | 58.574 | 1 |
| record_delete (recording) | latency max | ms | 298.394 | 298.394 | 298.394 | 1 |
| record_delete (recording) | latency p50 | ms | 29.406 | 29.406 | 29.406 | 1 |
| record_delete (recording) | latency p95 | ms | 186.403 | 186.403 | 186.403 | 1 |
| record_delete (recording) | latency p99 | ms | 298.394 | 298.394 | 298.394 | 1 |
| recording | cgroup_current max | bytes | 997445632 | 997445632 | 997445632 | 1 |
| recording | cgroup_current p50 | bytes | 902578176 | 902578176 | 902578176 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 645599 | 645599 | 645599 | 1 |
| recording | packets p50 | packets | 640980 | 640980 | 640980 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 239.647 | 239.647 | 239.647 | 1 |
| recording | start_delay p50 | ms | 41.428 | 41.428 | 41.428 | 1 |
| recording | start_request max | ms | 285.578 | 285.578 | 285.578 | 1 |
| recording | start_request p50 | ms | 39.429 | 39.429 | 39.429 | 1 |
| recording | stop_delay max | ms | 311.919 | 311.919 | 311.919 | 1 |
| recording | stop_delay p50 | ms | -1.897 | -1.897 | -1.897 | 1 |
| recording | stop_request max | ms | 318.589 | 318.589 | 318.589 | 1 |
| recording | stop_request p50 | ms | 1.562 | 1.562 | 1.562 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 90 | 90 | 90 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 562.482 | 562.482 | 562.482 | 1 |
| records_list (after stop) | latency p50 | ms | 267.302 | 267.302 | 267.302 | 1 |
| records_list (after stop) | latency p95 | ms | 529.314 | 529.314 | 529.314 | 1 |
| records_list (after stop) | latency p99 | ms | 562.482 | 562.482 | 562.482 | 1 |
| records_list (before recording) | latency max | ms | 324.918 | 324.918 | 324.918 | 1 |
| records_list (before recording) | latency p50 | ms | 235.13 | 235.13 | 235.13 | 1 |
| records_list (before recording) | latency p95 | ms | 273.526 | 273.526 | 273.526 | 1 |
| records_list (before recording) | latency p99 | ms | 324.918 | 324.918 | 324.918 | 1 |
| records_list (recording) | latency max | ms | 353.334 | 353.334 | 353.334 | 1 |
| records_list (recording) | latency p50 | ms | 244.655 | 244.655 | 244.655 | 1 |
| records_list (recording) | latency p95 | ms | 297.592 | 297.592 | 297.592 | 1 |
| records_list (recording) | latency p99 | ms | 332.276 | 332.276 | 332.276 | 1 |
| whole_run | cgroup_peak | bytes | 1046036480 | 1046036480 | 1046036480 | 1 |
| whole_run | cpu_ms | ms | 209850 | 209850 | 209850 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 474509312 | 474509312 | 474509312 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
