# B-wal (aarch64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:14:08+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 132.828 | 132.828 | 132.828 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.438 | 6.438 | 6.438 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.251 | 10.251 | 10.251 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 132.828 | 132.828 | 132.828 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.734 | 4.734 | 4.734 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.372 | 1.372 | 1.372 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.198 | 2.198 | 2.198 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.734 | 4.734 | 4.734 | 1 |
| programs_by_service (recording) | latency max | ms | 4.204 | 4.204 | 4.204 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.655 | 1.655 | 1.655 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.356 | 2.356 | 2.356 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.763 | 2.763 | 2.763 | 1 |
| record_by_id (after stop) | latency max | ms | 14.774 | 14.774 | 14.774 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.032 | 8.032 | 8.032 | 1 |
| record_by_id (after stop) | latency p95 | ms | 11.722 | 11.722 | 11.722 | 1 |
| record_by_id (after stop) | latency p99 | ms | 14.774 | 14.774 | 14.774 | 1 |
| record_by_id (before recording) | latency max | ms | 5.136 | 5.136 | 5.136 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.613 | 2.613 | 2.613 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.27 | 3.27 | 3.27 | 1 |
| record_by_id (before recording) | latency p99 | ms | 5.136 | 5.136 | 5.136 | 1 |
| record_by_id (recording) | latency max | ms | 120.964 | 120.964 | 120.964 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.735 | 2.735 | 2.735 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.527 | 3.527 | 3.527 | 1 |
| record_by_id (recording) | latency p99 | ms | 42.105 | 42.105 | 42.105 | 1 |
| record_delete (recording) | latency max | ms | 128.713 | 128.713 | 128.713 | 1 |
| record_delete (recording) | latency p50 | ms | 14.212 | 14.212 | 14.212 | 1 |
| record_delete (recording) | latency p95 | ms | 72.844 | 72.844 | 72.844 | 1 |
| record_delete (recording) | latency p99 | ms | 128.713 | 128.713 | 128.713 | 1 |
| recording | cgroup_current max | bytes | 831868928 | 831868928 | 831868928 | 1 |
| recording | cgroup_current p50 | bytes | 806150144 | 806150144 | 806150144 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638888.5 | 638888.5 | 638888.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 100.716 | 100.716 | 100.716 | 1 |
| recording | start_delay p50 | ms | 27.367 | 27.367 | 27.367 | 1 |
| recording | start_request max | ms | 137.382 | 137.382 | 137.382 | 1 |
| recording | start_request p50 | ms | 7.619 | 7.619 | 7.619 | 1 |
| recording | stop_delay max | ms | 13.431 | 13.431 | 13.431 | 1 |
| recording | stop_delay p50 | ms | -4.204 | -4.204 | -4.204 | 1 |
| recording | stop_request max | ms | 16.299 | 16.299 | 16.299 | 1 |
| recording | stop_request p50 | ms | 0.649 | 0.649 | 0.649 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 114 | 114 | 114 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 345.22 | 345.22 | 345.22 | 1 |
| records_list (after stop) | latency p50 | ms | 112.486 | 112.486 | 112.486 | 1 |
| records_list (after stop) | latency p95 | ms | 217.842 | 217.842 | 217.842 | 1 |
| records_list (after stop) | latency p99 | ms | 345.22 | 345.22 | 345.22 | 1 |
| records_list (before recording) | latency max | ms | 199.671 | 199.671 | 199.671 | 1 |
| records_list (before recording) | latency p50 | ms | 98.004 | 98.004 | 98.004 | 1 |
| records_list (before recording) | latency p95 | ms | 107.251 | 107.251 | 107.251 | 1 |
| records_list (before recording) | latency p99 | ms | 199.671 | 199.671 | 199.671 | 1 |
| records_list (recording) | latency max | ms | 231.484 | 231.484 | 231.484 | 1 |
| records_list (recording) | latency p50 | ms | 95.338 | 95.338 | 95.338 | 1 |
| records_list (recording) | latency p95 | ms | 99.586 | 99.586 | 99.586 | 1 |
| records_list (recording) | latency p99 | ms | 106.928 | 106.928 | 106.928 | 1 |
| whole_run | cgroup_peak | bytes | 880775168 | 880775168 | 880775168 | 1 |
| whole_run | cpu_ms | ms | 132160 | 132160 | 132160 | 1 |
| whole_run | database_file_updates | count | 9 | 9 | 9 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 311144448 | 311144448 | 311144448 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
