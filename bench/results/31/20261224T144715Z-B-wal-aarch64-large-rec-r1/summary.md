# B-wal (aarch64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:47:15+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 135.665 | 135.665 | 135.665 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.476 | 6.476 | 6.476 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.911 | 13.911 | 13.911 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 135.665 | 135.665 | 135.665 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.527 | 4.527 | 4.527 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.269 | 1.269 | 1.269 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.856 | 1.856 | 1.856 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.527 | 4.527 | 4.527 | 1 |
| programs_by_service (recording) | latency max | ms | 5.856 | 5.856 | 5.856 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.532 | 1.532 | 1.532 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.023 | 2.023 | 2.023 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.437 | 2.437 | 2.437 | 1 |
| record_by_id (after stop) | latency max | ms | 14.526 | 14.526 | 14.526 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.134 | 8.134 | 8.134 | 1 |
| record_by_id (after stop) | latency p95 | ms | 12.07 | 12.07 | 12.07 | 1 |
| record_by_id (after stop) | latency p99 | ms | 14.526 | 14.526 | 14.526 | 1 |
| record_by_id (before recording) | latency max | ms | 75.472 | 75.472 | 75.472 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.837 | 2.837 | 2.837 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.815 | 3.815 | 3.815 | 1 |
| record_by_id (before recording) | latency p99 | ms | 75.472 | 75.472 | 75.472 | 1 |
| record_by_id (recording) | latency max | ms | 98.972 | 98.972 | 98.972 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.893 | 2.893 | 2.893 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.762 | 3.762 | 3.762 | 1 |
| record_by_id (recording) | latency p99 | ms | 7.174 | 7.174 | 7.174 | 1 |
| record_delete (recording) | latency max | ms | 132.8 | 132.8 | 132.8 | 1 |
| record_delete (recording) | latency p50 | ms | 12.137 | 12.137 | 12.137 | 1 |
| record_delete (recording) | latency p95 | ms | 122.084 | 122.084 | 122.084 | 1 |
| record_delete (recording) | latency p99 | ms | 132.8 | 132.8 | 132.8 | 1 |
| recording | cgroup_current max | bytes | 1035419648 | 1035419648 | 1035419648 | 1 |
| recording | cgroup_current p50 | bytes | 994156544 | 994156544 | 994156544 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641067 | 641067 | 641067 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 167.597 | 167.597 | 167.597 | 1 |
| recording | start_delay p50 | ms | 24.753 | 24.753 | 24.753 | 1 |
| recording | start_request max | ms | 147.978 | 147.978 | 147.978 | 1 |
| recording | start_request p50 | ms | 6.517 | 6.517 | 6.517 | 1 |
| recording | stop_delay max | ms | 50.111 | 50.111 | 50.111 | 1 |
| recording | stop_delay p50 | ms | -8.52 | -8.52 | -8.52 | 1 |
| recording | stop_request max | ms | 69.169 | 69.169 | 69.169 | 1 |
| recording | stop_request p50 | ms | 1.433 | 1.433 | 1.433 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 144.681 | 144.681 | 144.681 | 1 |
| records_list (after stop) | latency p50 | ms | 111.832 | 111.832 | 111.832 | 1 |
| records_list (after stop) | latency p95 | ms | 133.625 | 133.625 | 133.625 | 1 |
| records_list (after stop) | latency p99 | ms | 144.681 | 144.681 | 144.681 | 1 |
| records_list (before recording) | latency max | ms | 137.719 | 137.719 | 137.719 | 1 |
| records_list (before recording) | latency p50 | ms | 95.664 | 95.664 | 95.664 | 1 |
| records_list (before recording) | latency p95 | ms | 111.524 | 111.524 | 111.524 | 1 |
| records_list (before recording) | latency p99 | ms | 137.719 | 137.719 | 137.719 | 1 |
| records_list (recording) | latency max | ms | 198.141 | 198.141 | 198.141 | 1 |
| records_list (recording) | latency p50 | ms | 96.366 | 96.366 | 96.366 | 1 |
| records_list (recording) | latency p95 | ms | 103.373 | 103.373 | 103.373 | 1 |
| records_list (recording) | latency p99 | ms | 156.069 | 156.069 | 156.069 | 1 |
| whole_run | cgroup_peak | bytes | 1072136192 | 1072136192 | 1072136192 | 1 |
| whole_run | cpu_ms | ms | 134290 | 134290 | 134290 | 1 |
| whole_run | database_file_updates | count | 8 | 8 | 8 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 519065600 | 519065600 | 519065600 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
