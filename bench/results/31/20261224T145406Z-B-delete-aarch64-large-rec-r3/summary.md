# B-delete (aarch64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:54:06+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 140.336 | 140.336 | 140.336 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.293 | 6.293 | 6.293 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.624 | 10.624 | 10.624 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 140.336 | 140.336 | 140.336 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.61 | 4.61 | 4.61 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.297 | 1.297 | 1.297 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.584 | 1.584 | 1.584 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.61 | 4.61 | 4.61 | 1 |
| programs_by_service (recording) | latency max | ms | 121.921 | 121.921 | 121.921 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.577 | 1.577 | 1.577 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.063 | 2.063 | 2.063 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.722 | 2.722 | 2.722 | 1 |
| record_by_id (after stop) | latency max | ms | 76.112 | 76.112 | 76.112 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.791 | 8.791 | 8.791 | 1 |
| record_by_id (after stop) | latency p95 | ms | 18.215 | 18.215 | 18.215 | 1 |
| record_by_id (after stop) | latency p99 | ms | 76.112 | 76.112 | 76.112 | 1 |
| record_by_id (before recording) | latency max | ms | 4.09 | 4.09 | 4.09 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.088 | 3.088 | 3.088 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.714 | 3.714 | 3.714 | 1 |
| record_by_id (before recording) | latency p99 | ms | 4.09 | 4.09 | 4.09 | 1 |
| record_by_id (recording) | latency max | ms | 93.852 | 93.852 | 93.852 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.948 | 2.948 | 2.948 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.114 | 4.114 | 4.114 | 1 |
| record_by_id (recording) | latency p99 | ms | 13.885 | 13.885 | 13.885 | 1 |
| record_delete (recording) | latency max | ms | 557.078 | 557.078 | 557.078 | 1 |
| record_delete (recording) | latency p50 | ms | 13.494 | 13.494 | 13.494 | 1 |
| record_delete (recording) | latency p95 | ms | 135.078 | 135.078 | 135.078 | 1 |
| record_delete (recording) | latency p99 | ms | 557.078 | 557.078 | 557.078 | 1 |
| recording | cgroup_current max | bytes | 1033199616 | 1033199616 | 1033199616 | 1 |
| recording | cgroup_current p50 | bytes | 994312192 | 994312192 | 994312192 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641939 | 641939 | 641939 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 371.903 | 371.903 | 371.903 | 1 |
| recording | start_delay p50 | ms | 26.335 | 26.335 | 26.335 | 1 |
| recording | start_request max | ms | 545.372 | 545.372 | 545.372 | 1 |
| recording | start_request p50 | ms | 8.307 | 8.307 | 8.307 | 1 |
| recording | stop_delay max | ms | 66.519 | 66.519 | 66.519 | 1 |
| recording | stop_delay p50 | ms | -5.181 | -5.181 | -5.181 | 1 |
| recording | stop_request max | ms | 69.499 | 69.499 | 69.499 | 1 |
| recording | stop_request p50 | ms | 1.691 | 1.691 | 1.691 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 114 | 114 | 114 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 219.368 | 219.368 | 219.368 | 1 |
| records_list (after stop) | latency p50 | ms | 115.667 | 115.667 | 115.667 | 1 |
| records_list (after stop) | latency p95 | ms | 150.871 | 150.871 | 150.871 | 1 |
| records_list (after stop) | latency p99 | ms | 219.368 | 219.368 | 219.368 | 1 |
| records_list (before recording) | latency max | ms | 294.576 | 294.576 | 294.576 | 1 |
| records_list (before recording) | latency p50 | ms | 95.658 | 95.658 | 95.658 | 1 |
| records_list (before recording) | latency p95 | ms | 109.835 | 109.835 | 109.835 | 1 |
| records_list (before recording) | latency p99 | ms | 294.576 | 294.576 | 294.576 | 1 |
| records_list (recording) | latency max | ms | 572.892 | 572.892 | 572.892 | 1 |
| records_list (recording) | latency p50 | ms | 97.9 | 97.9 | 97.9 | 1 |
| records_list (recording) | latency p95 | ms | 105.598 | 105.598 | 105.598 | 1 |
| records_list (recording) | latency p99 | ms | 178.42 | 178.42 | 178.42 | 1 |
| whole_run | cgroup_peak | bytes | 1080205312 | 1080205312 | 1080205312 | 1 |
| whole_run | cpu_ms | ms | 135540 | 135540 | 135540 | 1 |
| whole_run | database_file_updates | count | 235 | 235 | 235 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 527683584 | 527683584 | 527683584 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
