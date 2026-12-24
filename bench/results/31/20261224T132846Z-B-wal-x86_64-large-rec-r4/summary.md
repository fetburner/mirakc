# B-wal (x86_64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:28:47+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 119.648 | 119.648 | 119.648 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.57 | 2.57 | 2.57 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.989 | 4.989 | 4.989 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 119.648 | 119.648 | 119.648 | 1 |
| programs_by_service (before recording) | latency max | ms | 7.943 | 7.943 | 7.943 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.054 | 1.054 | 1.054 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.335 | 1.335 | 1.335 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.865 | 2.865 | 2.865 | 1 |
| programs_by_service (recording) | latency max | ms | 54.357 | 54.357 | 54.357 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.231 | 1.231 | 1.231 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.505 | 1.505 | 1.505 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.7 | 2.7 | 2.7 | 1 |
| record_by_id (after stop) | latency max | ms | 12.715 | 12.715 | 12.715 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.353 | 5.353 | 5.353 | 1 |
| record_by_id (after stop) | latency p95 | ms | 9.86 | 9.86 | 9.86 | 1 |
| record_by_id (after stop) | latency p99 | ms | 12.715 | 12.715 | 12.715 | 1 |
| record_by_id (before recording) | latency max | ms | 40.644 | 40.644 | 40.644 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.347 | 2.347 | 2.347 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.398 | 3.398 | 3.398 | 1 |
| record_by_id (before recording) | latency p99 | ms | 12.268 | 12.268 | 12.268 | 1 |
| record_by_id (recording) | latency max | ms | 41.427 | 41.427 | 41.427 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.574 | 2.574 | 2.574 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.44 | 3.44 | 3.44 | 1 |
| record_by_id (recording) | latency p99 | ms | 9.336 | 9.336 | 9.336 | 1 |
| record_delete (recording) | latency max | ms | 117.516 | 117.516 | 117.516 | 1 |
| record_delete (recording) | latency p50 | ms | 3.915 | 3.915 | 3.915 | 1 |
| record_delete (recording) | latency p95 | ms | 20.326 | 20.326 | 20.326 | 1 |
| record_delete (recording) | latency p99 | ms | 117.516 | 117.516 | 117.516 | 1 |
| recording | cgroup_current max | bytes | 1015037952 | 1015037952 | 1015037952 | 1 |
| recording | cgroup_current p50 | bytes | 925126656 | 925126656 | 925126656 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639324 | 639324 | 639324 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 77.002 | 77.002 | 77.002 | 1 |
| recording | start_delay p50 | ms | 25.27 | 25.27 | 25.27 | 1 |
| recording | start_request max | ms | 54.989 | 54.989 | 54.989 | 1 |
| recording | start_request p50 | ms | 6.114 | 6.114 | 6.114 | 1 |
| recording | stop_delay max | ms | 5.979 | 5.979 | 5.979 | 1 |
| recording | stop_delay p50 | ms | -3.332 | -3.332 | -3.332 | 1 |
| recording | stop_request max | ms | 13.178 | 13.178 | 13.178 | 1 |
| recording | stop_request p50 | ms | 0.337 | 0.337 | 0.337 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 152 | 152 | 152 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 170.956 | 170.956 | 170.956 | 1 |
| records_list (after stop) | latency p50 | ms | 95.362 | 95.362 | 95.362 | 1 |
| records_list (after stop) | latency p95 | ms | 156.505 | 156.505 | 156.505 | 1 |
| records_list (after stop) | latency p99 | ms | 170.956 | 170.956 | 170.956 | 1 |
| records_list (before recording) | latency max | ms | 114.907 | 114.907 | 114.907 | 1 |
| records_list (before recording) | latency p50 | ms | 82.267 | 82.267 | 82.267 | 1 |
| records_list (before recording) | latency p95 | ms | 92.849 | 92.849 | 92.849 | 1 |
| records_list (before recording) | latency p99 | ms | 108.636 | 108.636 | 108.636 | 1 |
| records_list (recording) | latency max | ms | 135.138 | 135.138 | 135.138 | 1 |
| records_list (recording) | latency p50 | ms | 82.311 | 82.311 | 82.311 | 1 |
| records_list (recording) | latency p95 | ms | 89.816 | 89.816 | 89.816 | 1 |
| records_list (recording) | latency p99 | ms | 114.3 | 114.3 | 114.3 | 1 |
| whole_run | cgroup_peak | bytes | 1069170688 | 1069170688 | 1069170688 | 1 |
| whole_run | cpu_ms | ms | 126740 | 126740 | 126740 | 1 |
| whole_run | database_file_updates | count | 8 | 8 | 8 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 522321920 | 522321920 | 522321920 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
