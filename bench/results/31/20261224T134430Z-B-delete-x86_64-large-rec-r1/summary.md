# B-delete (x86_64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:44:31+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 158.797 | 158.797 | 158.797 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.362 | 7.362 | 7.362 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.996 | 11.996 | 11.996 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 158.797 | 158.797 | 158.797 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.673 | 2.673 | 2.673 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.692 | 1.692 | 1.692 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.286 | 2.286 | 2.286 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.673 | 2.673 | 2.673 | 1 |
| programs_by_service (recording) | latency max | ms | 8.842 | 8.842 | 8.842 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.698 | 1.698 | 1.698 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.282 | 2.282 | 2.282 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.025 | 3.025 | 3.025 | 1 |
| record_by_id (after stop) | latency max | ms | 230.739 | 230.739 | 230.739 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.479 | 8.479 | 8.479 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.048 | 14.048 | 14.048 | 1 |
| record_by_id (after stop) | latency p99 | ms | 230.739 | 230.739 | 230.739 | 1 |
| record_by_id (before recording) | latency max | ms | 14.974 | 14.974 | 14.974 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.765 | 3.765 | 3.765 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.279 | 5.279 | 5.279 | 1 |
| record_by_id (before recording) | latency p99 | ms | 14.974 | 14.974 | 14.974 | 1 |
| record_by_id (recording) | latency max | ms | 74.976 | 74.976 | 74.976 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.611 | 3.611 | 3.611 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.897 | 4.897 | 4.897 | 1 |
| record_by_id (recording) | latency p99 | ms | 30.392 | 30.392 | 30.392 | 1 |
| record_delete (recording) | latency max | ms | 250.892 | 250.892 | 250.892 | 1 |
| record_delete (recording) | latency p50 | ms | 8.386 | 8.386 | 8.386 | 1 |
| record_delete (recording) | latency p95 | ms | 75.778 | 75.778 | 75.778 | 1 |
| record_delete (recording) | latency p99 | ms | 250.892 | 250.892 | 250.892 | 1 |
| recording | cgroup_current max | bytes | 982020096 | 982020096 | 982020096 | 1 |
| recording | cgroup_current p50 | bytes | 957968384 | 957968384 | 957968384 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638976 | 638976 | 638976 | 1 |
| recording | packets p50 | packets | 638539.5 | 638539.5 | 638539.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 116.289 | 116.289 | 116.289 | 1 |
| recording | start_delay p50 | ms | 36.024 | 36.024 | 36.024 | 1 |
| recording | start_request max | ms | 89.792 | 89.792 | 89.792 | 1 |
| recording | start_request p50 | ms | 8.248 | 8.248 | 8.248 | 1 |
| recording | stop_delay max | ms | 70.852 | 70.852 | 70.852 | 1 |
| recording | stop_delay p50 | ms | -3.371 | -3.371 | -3.371 | 1 |
| recording | stop_request max | ms | 195.418 | 195.418 | 195.418 | 1 |
| recording | stop_request p50 | ms | 0.624 | 0.624 | 0.624 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 369.137 | 369.137 | 369.137 | 1 |
| records_list (after stop) | latency p50 | ms | 133.52 | 133.52 | 133.52 | 1 |
| records_list (after stop) | latency p95 | ms | 294.009 | 294.009 | 294.009 | 1 |
| records_list (after stop) | latency p99 | ms | 369.137 | 369.137 | 369.137 | 1 |
| records_list (before recording) | latency max | ms | 173.949 | 173.949 | 173.949 | 1 |
| records_list (before recording) | latency p50 | ms | 113.135 | 113.135 | 113.135 | 1 |
| records_list (before recording) | latency p95 | ms | 126.279 | 126.279 | 126.279 | 1 |
| records_list (before recording) | latency p99 | ms | 173.949 | 173.949 | 173.949 | 1 |
| records_list (recording) | latency max | ms | 187.761 | 187.761 | 187.761 | 1 |
| records_list (recording) | latency p50 | ms | 113.834 | 113.834 | 113.834 | 1 |
| records_list (recording) | latency p95 | ms | 123.435 | 123.435 | 123.435 | 1 |
| records_list (recording) | latency p99 | ms | 168.231 | 168.231 | 168.231 | 1 |
| whole_run | cgroup_peak | bytes | 1030512640 | 1030512640 | 1030512640 | 1 |
| whole_run | cpu_ms | ms | 148250 | 148250 | 148250 | 1 |
| whole_run | database_file_updates | count | 207 | 207 | 207 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 468221952 | 468221952 | 468221952 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
