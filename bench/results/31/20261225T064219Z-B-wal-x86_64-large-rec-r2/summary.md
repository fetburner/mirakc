# B-wal (x86_64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:42:19+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 97.211 | 97.211 | 97.211 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.638 | 2.638 | 2.638 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.42 | 5.42 | 5.42 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 97.211 | 97.211 | 97.211 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.799 | 1.799 | 1.799 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.908 | 0.908 | 0.908 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.297 | 1.297 | 1.297 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.461 | 1.461 | 1.461 | 1 |
| programs_by_service (recording) | latency max | ms | 3 | 3 | 3 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.107 | 1.107 | 1.107 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.454 | 1.454 | 1.454 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.836 | 1.836 | 1.836 | 1 |
| record_by_id (after stop) | latency max | ms | 9.739 | 9.739 | 9.739 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.207 | 3.207 | 3.207 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.188 | 7.188 | 7.188 | 1 |
| record_by_id (after stop) | latency p99 | ms | 9.739 | 9.739 | 9.739 | 1 |
| record_by_id (before recording) | latency max | ms | 5.443 | 5.443 | 5.443 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.294 | 1.294 | 1.294 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.368 | 2.368 | 2.368 | 1 |
| record_by_id (before recording) | latency p99 | ms | 4.466 | 4.466 | 4.466 | 1 |
| record_by_id (recording) | latency max | ms | 38.721 | 38.721 | 38.721 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.336 | 1.336 | 1.336 | 1 |
| record_by_id (recording) | latency p95 | ms | 1.915 | 1.915 | 1.915 | 1 |
| record_by_id (recording) | latency p99 | ms | 7.345 | 7.345 | 7.345 | 1 |
| record_delete (recording) | latency max | ms | 51.538 | 51.538 | 51.538 | 1 |
| record_delete (recording) | latency p50 | ms | 8.333 | 8.333 | 8.333 | 1 |
| record_delete (recording) | latency p95 | ms | 29.468 | 29.468 | 29.468 | 1 |
| record_delete (recording) | latency p99 | ms | 51.538 | 51.538 | 51.538 | 1 |
| recording | cgroup_current max | bytes | 834187264 | 834187264 | 834187264 | 1 |
| recording | cgroup_current p50 | bytes | 806563840 | 806563840 | 806563840 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639150 | 639150 | 639150 | 1 |
| recording | packets p50 | packets | 638365.5 | 638365.5 | 638365.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 76.144 | 76.144 | 76.144 | 1 |
| recording | start_delay p50 | ms | 26.699 | 26.699 | 26.699 | 1 |
| recording | start_request max | ms | 95.432 | 95.432 | 95.432 | 1 |
| recording | start_request p50 | ms | 4.417 | 4.417 | 4.417 | 1 |
| recording | stop_delay max | ms | 9.14 | 9.14 | 9.14 | 1 |
| recording | stop_delay p50 | ms | -6.79 | -6.79 | -6.79 | 1 |
| recording | stop_request max | ms | 12.94 | 12.94 | 12.94 | 1 |
| recording | stop_request p50 | ms | 0.603 | 0.603 | 0.603 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 121.631 | 121.631 | 121.631 | 1 |
| records_list (after stop) | latency p50 | ms | 88.79 | 88.79 | 88.79 | 1 |
| records_list (after stop) | latency p95 | ms | 104.974 | 104.974 | 104.974 | 1 |
| records_list (after stop) | latency p99 | ms | 121.631 | 121.631 | 121.631 | 1 |
| records_list (before recording) | latency max | ms | 100.412 | 100.412 | 100.412 | 1 |
| records_list (before recording) | latency p50 | ms | 73.05 | 73.05 | 73.05 | 1 |
| records_list (before recording) | latency p95 | ms | 78.689 | 78.689 | 78.689 | 1 |
| records_list (before recording) | latency p99 | ms | 98.196 | 98.196 | 98.196 | 1 |
| records_list (recording) | latency max | ms | 117.928 | 117.928 | 117.928 | 1 |
| records_list (recording) | latency p50 | ms | 74.756 | 74.756 | 74.756 | 1 |
| records_list (recording) | latency p95 | ms | 79.164 | 79.164 | 79.164 | 1 |
| records_list (recording) | latency p99 | ms | 96.855 | 96.855 | 96.855 | 1 |
| whole_run | cgroup_peak | bytes | 861077504 | 861077504 | 861077504 | 1 |
| whole_run | cpu_ms | ms | 118820 | 118820 | 118820 | 1 |
| whole_run | database_file_updates | count | 7 | 7 | 7 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 315781120 | 315781120 | 315781120 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
