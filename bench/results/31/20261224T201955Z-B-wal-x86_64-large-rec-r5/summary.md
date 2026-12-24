# B-wal (x86_64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:19:56+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 216.319 | 216.319 | 216.319 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.274 | 6.274 | 6.274 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.026 | 13.026 | 13.026 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 216.319 | 216.319 | 216.319 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.661 | 3.661 | 3.661 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.28 | 1.28 | 1.28 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.246 | 3.246 | 3.246 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.661 | 3.661 | 3.661 | 1 |
| programs_by_service (recording) | latency max | ms | 5.567 | 5.567 | 5.567 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.684 | 1.684 | 1.684 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.081 | 3.081 | 3.081 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.078 | 4.078 | 4.078 | 1 |
| record_by_id (after stop) | latency max | ms | 139.806 | 139.806 | 139.806 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.086 | 10.086 | 10.086 | 1 |
| record_by_id (after stop) | latency p95 | ms | 18.472 | 18.472 | 18.472 | 1 |
| record_by_id (after stop) | latency p99 | ms | 139.806 | 139.806 | 139.806 | 1 |
| record_by_id (before recording) | latency max | ms | 5.259 | 5.259 | 5.259 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.463 | 3.463 | 3.463 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.568 | 4.568 | 4.568 | 1 |
| record_by_id (before recording) | latency p99 | ms | 5.259 | 5.259 | 5.259 | 1 |
| record_by_id (recording) | latency max | ms | 342.821 | 342.821 | 342.821 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.642 | 3.642 | 3.642 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.788 | 4.788 | 4.788 | 1 |
| record_by_id (recording) | latency p99 | ms | 6.446 | 6.446 | 6.446 | 1 |
| record_delete (recording) | latency max | ms | 164.391 | 164.391 | 164.391 | 1 |
| record_delete (recording) | latency p50 | ms | 9.299 | 9.299 | 9.299 | 1 |
| record_delete (recording) | latency p95 | ms | 108.884 | 108.884 | 108.884 | 1 |
| record_delete (recording) | latency p99 | ms | 164.391 | 164.391 | 164.391 | 1 |
| recording | cgroup_current max | bytes | 805605376 | 805605376 | 805605376 | 1 |
| recording | cgroup_current p50 | bytes | 800985088 | 800985088 | 800985088 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640893 | 640893 | 640893 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 45.296 | 45.296 | 45.296 | 1 |
| recording | start_delay p50 | ms | 34.503 | 34.503 | 34.503 | 1 |
| recording | start_request max | ms | 164.181 | 164.181 | 164.181 | 1 |
| recording | start_request p50 | ms | 4.725 | 4.725 | 4.725 | 1 |
| recording | stop_delay max | ms | 73.49 | 73.49 | 73.49 | 1 |
| recording | stop_delay p50 | ms | -3.364 | -3.364 | -3.364 | 1 |
| recording | stop_request max | ms | 212.841 | 212.841 | 212.841 | 1 |
| recording | stop_request p50 | ms | 1.675 | 1.675 | 1.675 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 40 | 40 | 40 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 341.683 | 341.683 | 341.683 | 1 |
| records_list (after stop) | latency p50 | ms | 159.64 | 159.64 | 159.64 | 1 |
| records_list (after stop) | latency p95 | ms | 299.472 | 299.472 | 299.472 | 1 |
| records_list (after stop) | latency p99 | ms | 341.683 | 341.683 | 341.683 | 1 |
| records_list (before recording) | latency max | ms | 220.411 | 220.411 | 220.411 | 1 |
| records_list (before recording) | latency p50 | ms | 136.269 | 136.269 | 136.269 | 1 |
| records_list (before recording) | latency p95 | ms | 154.016 | 154.016 | 154.016 | 1 |
| records_list (before recording) | latency p99 | ms | 220.411 | 220.411 | 220.411 | 1 |
| records_list (recording) | latency max | ms | 209.726 | 209.726 | 209.726 | 1 |
| records_list (recording) | latency p50 | ms | 139.981 | 139.981 | 139.981 | 1 |
| records_list (recording) | latency p95 | ms | 146.134 | 146.134 | 146.134 | 1 |
| records_list (recording) | latency p99 | ms | 191.643 | 191.643 | 191.643 | 1 |
| whole_run | cgroup_peak | bytes | 868286464 | 868286464 | 868286464 | 1 |
| whole_run | cpu_ms | ms | 155220 | 155220 | 155220 | 1 |
| whole_run | database_file_updates | count | 8 | 8 | 8 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 308150272 | 308150272 | 308150272 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
