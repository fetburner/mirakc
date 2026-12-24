# B-wal (x86_64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:05:15+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.165 | 11.165 | 11.165 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.686 | 2.686 | 2.686 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.298 | 5.298 | 5.298 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.165 | 11.165 | 11.165 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.547 | 2.547 | 2.547 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.011 | 1.011 | 1.011 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.31 | 1.31 | 1.31 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.824 | 1.824 | 1.824 | 1 |
| programs_by_service (recording) | latency max | ms | 3.092 | 3.092 | 3.092 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.217 | 1.217 | 1.217 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.597 | 1.597 | 1.597 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.053 | 2.053 | 2.053 | 1 |
| record_by_id (after stop) | latency max | ms | 7.954 | 7.954 | 7.954 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.038 | 5.038 | 5.038 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.163 | 7.163 | 7.163 | 1 |
| record_by_id (after stop) | latency p99 | ms | 7.954 | 7.954 | 7.954 | 1 |
| record_by_id (before recording) | latency max | ms | 3.462 | 3.462 | 3.462 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.362 | 1.362 | 1.362 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.975 | 1.975 | 1.975 | 1 |
| record_by_id (before recording) | latency p99 | ms | 3.044 | 3.044 | 3.044 | 1 |
| record_by_id (recording) | latency max | ms | 48.697 | 48.697 | 48.697 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.594 | 1.594 | 1.594 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.27 | 2.27 | 2.27 | 1 |
| record_by_id (recording) | latency p99 | ms | 8.568 | 8.568 | 8.568 | 1 |
| record_delete (recording) | latency max | ms | 115.855 | 115.855 | 115.855 | 1 |
| record_delete (recording) | latency p50 | ms | 2.634 | 2.634 | 2.634 | 1 |
| record_delete (recording) | latency p95 | ms | 56.634 | 56.634 | 56.634 | 1 |
| record_delete (recording) | latency p99 | ms | 115.855 | 115.855 | 115.855 | 1 |
| recording | cgroup_current max | bytes | 847978496 | 847978496 | 847978496 | 1 |
| recording | cgroup_current p50 | bytes | 818724864 | 818724864 | 818724864 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639498 | 639498 | 639498 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 58.183 | 58.183 | 58.183 | 1 |
| recording | start_delay p50 | ms | 25.704 | 25.704 | 25.704 | 1 |
| recording | start_request max | ms | 102.574 | 102.574 | 102.574 | 1 |
| recording | start_request p50 | ms | 4.581 | 4.581 | 4.581 | 1 |
| recording | stop_delay max | ms | 13.73 | 13.73 | 13.73 | 1 |
| recording | stop_delay p50 | ms | -6.559 | -6.559 | -6.559 | 1 |
| recording | stop_request max | ms | 14.655 | 14.655 | 14.655 | 1 |
| recording | stop_request p50 | ms | 0.826 | 0.826 | 0.826 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 170.048 | 170.048 | 170.048 | 1 |
| records_list (after stop) | latency p50 | ms | 93.866 | 93.866 | 93.866 | 1 |
| records_list (after stop) | latency p95 | ms | 108.693 | 108.693 | 108.693 | 1 |
| records_list (after stop) | latency p99 | ms | 170.048 | 170.048 | 170.048 | 1 |
| records_list (before recording) | latency max | ms | 103.246 | 103.246 | 103.246 | 1 |
| records_list (before recording) | latency p50 | ms | 76.69 | 76.69 | 76.69 | 1 |
| records_list (before recording) | latency p95 | ms | 81.567 | 81.567 | 81.567 | 1 |
| records_list (before recording) | latency p99 | ms | 97.625 | 97.625 | 97.625 | 1 |
| records_list (recording) | latency max | ms | 122.264 | 122.264 | 122.264 | 1 |
| records_list (recording) | latency p50 | ms | 79.44 | 79.44 | 79.44 | 1 |
| records_list (recording) | latency p95 | ms | 83.767 | 83.767 | 83.767 | 1 |
| records_list (recording) | latency p99 | ms | 101.483 | 101.483 | 101.483 | 1 |
| whole_run | cgroup_peak | bytes | 908083200 | 908083200 | 908083200 | 1 |
| whole_run | cpu_ms | ms | 121190 | 121190 | 121190 | 1 |
| whole_run | database_file_updates | count | 9 | 9 | 9 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 328445952 | 328445952 | 328445952 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
