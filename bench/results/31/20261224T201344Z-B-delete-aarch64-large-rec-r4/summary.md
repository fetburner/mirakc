# B-delete (aarch64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:13:44+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.355 | 4.355 | 4.355 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.14 | 2.14 | 2.14 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.118 | 4.118 | 4.118 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.355 | 4.355 | 4.355 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.443 | 2.443 | 2.443 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.918 | 0.918 | 0.918 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.161 | 1.161 | 1.161 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.177 | 2.177 | 2.177 | 1 |
| programs_by_service (recording) | latency max | ms | 4.818 | 4.818 | 4.818 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.02 | 1.02 | 1.02 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.234 | 1.234 | 1.234 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.618 | 1.618 | 1.618 | 1 |
| record_by_id (after stop) | latency max | ms | 14.626 | 14.626 | 14.626 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.203 | 3.203 | 3.203 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.068 | 7.068 | 7.068 | 1 |
| record_by_id (after stop) | latency p99 | ms | 14.626 | 14.626 | 14.626 | 1 |
| record_by_id (before recording) | latency max | ms | 43.041 | 43.041 | 43.041 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.368 | 1.368 | 1.368 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.138 | 2.138 | 2.138 | 1 |
| record_by_id (before recording) | latency p99 | ms | 5.198 | 5.198 | 5.198 | 1 |
| record_by_id (recording) | latency max | ms | 143.353 | 143.353 | 143.353 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.575 | 1.575 | 1.575 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.233 | 2.233 | 2.233 | 1 |
| record_by_id (recording) | latency p99 | ms | 12.828 | 12.828 | 12.828 | 1 |
| record_delete (recording) | latency max | ms | 314.717 | 314.717 | 314.717 | 1 |
| record_delete (recording) | latency p50 | ms | 10.559 | 10.559 | 10.559 | 1 |
| record_delete (recording) | latency p95 | ms | 97.365 | 97.365 | 97.365 | 1 |
| record_delete (recording) | latency p99 | ms | 314.717 | 314.717 | 314.717 | 1 |
| recording | cgroup_current max | bytes | 840708096 | 840708096 | 840708096 | 1 |
| recording | cgroup_current p50 | bytes | 819826688 | 819826688 | 819826688 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 47.194 | 47.194 | 47.194 | 1 |
| recording | start_delay p50 | ms | 17.316 | 17.316 | 17.316 | 1 |
| recording | start_request max | ms | 98.307 | 98.307 | 98.307 | 1 |
| recording | start_request p50 | ms | 6.807 | 6.807 | 6.807 | 1 |
| recording | stop_delay max | ms | 31.682 | 31.682 | 31.682 | 1 |
| recording | stop_delay p50 | ms | -8.459 | -8.459 | -8.459 | 1 |
| recording | stop_request max | ms | 40.536 | 40.536 | 40.536 | 1 |
| recording | stop_request p50 | ms | 0.857 | 0.857 | 0.857 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 181.289 | 181.289 | 181.289 | 1 |
| records_list (after stop) | latency p50 | ms | 88.522 | 88.522 | 88.522 | 1 |
| records_list (after stop) | latency p95 | ms | 102.226 | 102.226 | 102.226 | 1 |
| records_list (after stop) | latency p99 | ms | 181.289 | 181.289 | 181.289 | 1 |
| records_list (before recording) | latency max | ms | 162.991 | 162.991 | 162.991 | 1 |
| records_list (before recording) | latency p50 | ms | 83.039 | 83.039 | 83.039 | 1 |
| records_list (before recording) | latency p95 | ms | 86.039 | 86.039 | 86.039 | 1 |
| records_list (before recording) | latency p99 | ms | 136.345 | 136.345 | 136.345 | 1 |
| records_list (recording) | latency max | ms | 567.048 | 567.048 | 567.048 | 1 |
| records_list (recording) | latency p50 | ms | 82.165 | 82.165 | 82.165 | 1 |
| records_list (recording) | latency p95 | ms | 85.142 | 85.142 | 85.142 | 1 |
| records_list (recording) | latency p99 | ms | 145.059 | 145.059 | 145.059 | 1 |
| whole_run | cgroup_peak | bytes | 879947776 | 879947776 | 879947776 | 1 |
| whole_run | cpu_ms | ms | 124180 | 124180 | 124180 | 1 |
| whole_run | database_file_updates | count | 214 | 214 | 214 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 325083136 | 325083136 | 325083136 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
