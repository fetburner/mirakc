# B-wal (x86_64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:16:06+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 14.525 | 14.525 | 14.525 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.219 | 7.219 | 7.219 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.199 | 11.199 | 11.199 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 14.525 | 14.525 | 14.525 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.006 | 4.006 | 4.006 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.463 | 1.463 | 1.463 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.644 | 2.644 | 2.644 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.006 | 4.006 | 4.006 | 1 |
| programs_by_service (recording) | latency max | ms | 6.944 | 6.944 | 6.944 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.706 | 1.706 | 1.706 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.186 | 3.186 | 3.186 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.095 | 4.095 | 4.095 | 1 |
| record_by_id (after stop) | latency max | ms | 24.201 | 24.201 | 24.201 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.086 | 10.086 | 10.086 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.627 | 14.627 | 14.627 | 1 |
| record_by_id (after stop) | latency p99 | ms | 24.201 | 24.201 | 24.201 | 1 |
| record_by_id (before recording) | latency max | ms | 6.126 | 6.126 | 6.126 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.365 | 3.365 | 3.365 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.873 | 4.873 | 4.873 | 1 |
| record_by_id (before recording) | latency p99 | ms | 6.126 | 6.126 | 6.126 | 1 |
| record_by_id (recording) | latency max | ms | 70.345 | 70.345 | 70.345 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.686 | 3.686 | 3.686 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.215 | 5.215 | 5.215 | 1 |
| record_by_id (recording) | latency p99 | ms | 12.761 | 12.761 | 12.761 | 1 |
| record_delete (recording) | latency max | ms | 176.282 | 176.282 | 176.282 | 1 |
| record_delete (recording) | latency p50 | ms | 9.385 | 9.385 | 9.385 | 1 |
| record_delete (recording) | latency p95 | ms | 83.391 | 83.391 | 83.391 | 1 |
| record_delete (recording) | latency p99 | ms | 176.282 | 176.282 | 176.282 | 1 |
| recording | cgroup_current max | bytes | 845418496 | 845418496 | 845418496 | 1 |
| recording | cgroup_current p50 | bytes | 811159552 | 811159552 | 811159552 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641764 | 641764 | 641764 | 1 |
| recording | packets p50 | packets | 638365.5 | 638365.5 | 638365.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 49.658 | 49.658 | 49.658 | 1 |
| recording | start_delay p50 | ms | 35.903 | 35.903 | 35.903 | 1 |
| recording | start_request max | ms | 198.411 | 198.411 | 198.411 | 1 |
| recording | start_request p50 | ms | 5.38 | 5.38 | 5.38 | 1 |
| recording | stop_delay max | ms | 27.072 | 27.072 | 27.072 | 1 |
| recording | stop_delay p50 | ms | -7.757 | -7.757 | -7.757 | 1 |
| recording | stop_request max | ms | 41.748 | 41.748 | 41.748 | 1 |
| recording | stop_request p50 | ms | 0.482 | 0.482 | 0.482 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 435.866 | 435.866 | 435.866 | 1 |
| records_list (after stop) | latency p50 | ms | 164.157 | 164.157 | 164.157 | 1 |
| records_list (after stop) | latency p95 | ms | 343.602 | 343.602 | 343.602 | 1 |
| records_list (after stop) | latency p99 | ms | 435.866 | 435.866 | 435.866 | 1 |
| records_list (before recording) | latency max | ms | 195.953 | 195.953 | 195.953 | 1 |
| records_list (before recording) | latency p50 | ms | 139.891 | 139.891 | 139.891 | 1 |
| records_list (before recording) | latency p95 | ms | 164.304 | 164.304 | 164.304 | 1 |
| records_list (before recording) | latency p99 | ms | 195.953 | 195.953 | 195.953 | 1 |
| records_list (recording) | latency max | ms | 218.985 | 218.985 | 218.985 | 1 |
| records_list (recording) | latency p50 | ms | 142.006 | 142.006 | 142.006 | 1 |
| records_list (recording) | latency p95 | ms | 153.728 | 153.728 | 153.728 | 1 |
| records_list (recording) | latency p99 | ms | 189.953 | 189.953 | 189.953 | 1 |
| whole_run | cgroup_peak | bytes | 898777088 | 898777088 | 898777088 | 1 |
| whole_run | cpu_ms | ms | 156170 | 156170 | 156170 | 1 |
| whole_run | database_file_updates | count | 8 | 8 | 8 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 327356416 | 327356416 | 327356416 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
