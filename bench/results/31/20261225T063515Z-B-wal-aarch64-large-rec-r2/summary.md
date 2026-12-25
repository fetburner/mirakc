# B-wal (aarch64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:35:15+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.334 | 4.334 | 4.334 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.128 | 2.128 | 2.128 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.137 | 4.137 | 4.137 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.334 | 4.334 | 4.334 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.095 | 1.095 | 1.095 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.823 | 0.823 | 0.823 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.019 | 1.019 | 1.019 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.074 | 1.074 | 1.074 | 1 |
| programs_by_service (recording) | latency max | ms | 2.899 | 2.899 | 2.899 | 1 |
| programs_by_service (recording) | latency p50 | ms | 0.957 | 0.957 | 0.957 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.179 | 1.179 | 1.179 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.42 | 1.42 | 1.42 | 1 |
| record_by_id (after stop) | latency max | ms | 6.626 | 6.626 | 6.626 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.647 | 4.647 | 4.647 | 1 |
| record_by_id (after stop) | latency p95 | ms | 5.325 | 5.325 | 5.325 | 1 |
| record_by_id (after stop) | latency p99 | ms | 6.626 | 6.626 | 6.626 | 1 |
| record_by_id (before recording) | latency max | ms | 55.87 | 55.87 | 55.87 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.405 | 1.405 | 1.405 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.684 | 2.684 | 2.684 | 1 |
| record_by_id (before recording) | latency p99 | ms | 49.321 | 49.321 | 49.321 | 1 |
| record_by_id (recording) | latency max | ms | 185.592 | 185.592 | 185.592 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.483 | 1.483 | 1.483 | 1 |
| record_by_id (recording) | latency p95 | ms | 1.936 | 1.936 | 1.936 | 1 |
| record_by_id (recording) | latency p99 | ms | 10.517 | 10.517 | 10.517 | 1 |
| record_delete (recording) | latency max | ms | 281.975 | 281.975 | 281.975 | 1 |
| record_delete (recording) | latency p50 | ms | 2.4 | 2.4 | 2.4 | 1 |
| record_delete (recording) | latency p95 | ms | 98.314 | 98.314 | 98.314 | 1 |
| record_delete (recording) | latency p99 | ms | 281.975 | 281.975 | 281.975 | 1 |
| recording | cgroup_current max | bytes | 849199104 | 849199104 | 849199104 | 1 |
| recording | cgroup_current p50 | bytes | 826855424 | 826855424 | 826855424 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 645076 | 645076 | 645076 | 1 |
| recording | packets p50 | packets | 638714.5 | 638714.5 | 638714.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 263.693 | 263.693 | 263.693 | 1 |
| recording | start_delay p50 | ms | 20.897 | 20.897 | 20.897 | 1 |
| recording | start_request max | ms | 311.004 | 311.004 | 311.004 | 1 |
| recording | start_request p50 | ms | 14.315 | 14.315 | 14.315 | 1 |
| recording | stop_delay max | ms | 24.052 | 24.052 | 24.052 | 1 |
| recording | stop_delay p50 | ms | -7.36 | -7.36 | -7.36 | 1 |
| recording | stop_request max | ms | 36.69 | 36.69 | 36.69 | 1 |
| recording | stop_request p50 | ms | 0.315 | 0.315 | 0.315 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 161.667 | 161.667 | 161.667 | 1 |
| records_list (after stop) | latency p50 | ms | 85.002 | 85.002 | 85.002 | 1 |
| records_list (after stop) | latency p95 | ms | 119.492 | 119.492 | 119.492 | 1 |
| records_list (after stop) | latency p99 | ms | 161.667 | 161.667 | 161.667 | 1 |
| records_list (before recording) | latency max | ms | 85.397 | 85.397 | 85.397 | 1 |
| records_list (before recording) | latency p50 | ms | 78.253 | 78.253 | 78.253 | 1 |
| records_list (before recording) | latency p95 | ms | 80.776 | 80.776 | 80.776 | 1 |
| records_list (before recording) | latency p99 | ms | 83.719 | 83.719 | 83.719 | 1 |
| records_list (recording) | latency max | ms | 315.65 | 315.65 | 315.65 | 1 |
| records_list (recording) | latency p50 | ms | 78.256 | 78.256 | 78.256 | 1 |
| records_list (recording) | latency p95 | ms | 79.808 | 79.808 | 79.808 | 1 |
| records_list (recording) | latency p99 | ms | 101.565 | 101.565 | 101.565 | 1 |
| whole_run | cgroup_peak | bytes | 915062784 | 915062784 | 915062784 | 1 |
| whole_run | cpu_ms | ms | 120460 | 120460 | 120460 | 1 |
| whole_run | database_file_updates | count | 7 | 7 | 7 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 330178560 | 330178560 | 330178560 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
