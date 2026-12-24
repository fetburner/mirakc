# B-wal (aarch64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:47:21+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 143.843 | 143.843 | 143.843 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.63 | 6.63 | 6.63 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.286 | 12.286 | 12.286 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 143.843 | 143.843 | 143.843 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.214 | 2.214 | 2.214 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.407 | 1.407 | 1.407 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.944 | 1.944 | 1.944 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.214 | 2.214 | 2.214 | 1 |
| programs_by_service (recording) | latency max | ms | 5.969 | 5.969 | 5.969 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.703 | 1.703 | 1.703 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.28 | 2.28 | 2.28 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.224 | 4.224 | 4.224 | 1 |
| record_by_id (after stop) | latency max | ms | 52.86 | 52.86 | 52.86 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.93 | 8.93 | 8.93 | 1 |
| record_by_id (after stop) | latency p95 | ms | 13.199 | 13.199 | 13.199 | 1 |
| record_by_id (after stop) | latency p99 | ms | 52.86 | 52.86 | 52.86 | 1 |
| record_by_id (before recording) | latency max | ms | 39.885 | 39.885 | 39.885 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.159 | 3.159 | 3.159 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.895 | 3.895 | 3.895 | 1 |
| record_by_id (before recording) | latency p99 | ms | 39.885 | 39.885 | 39.885 | 1 |
| record_by_id (recording) | latency max | ms | 659.577 | 659.577 | 659.577 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.233 | 3.233 | 3.233 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.272 | 4.272 | 4.272 | 1 |
| record_by_id (recording) | latency p99 | ms | 51.048 | 51.048 | 51.048 | 1 |
| record_delete (recording) | latency max | ms | 133.033 | 133.033 | 133.033 | 1 |
| record_delete (recording) | latency p50 | ms | 5.438 | 5.438 | 5.438 | 1 |
| record_delete (recording) | latency p95 | ms | 131.691 | 131.691 | 131.691 | 1 |
| record_delete (recording) | latency p99 | ms | 133.033 | 133.033 | 133.033 | 1 |
| recording | cgroup_current max | bytes | 1021186048 | 1021186048 | 1021186048 | 1 |
| recording | cgroup_current p50 | bytes | 996499456 | 996499456 | 996499456 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 638888.5 | 638888.5 | 638888.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 108.091 | 108.091 | 108.091 | 1 |
| recording | start_delay p50 | ms | 25.395 | 25.395 | 25.395 | 1 |
| recording | start_request max | ms | 87.99 | 87.99 | 87.99 | 1 |
| recording | start_request p50 | ms | 6.038 | 6.038 | 6.038 | 1 |
| recording | stop_delay max | ms | 56.352 | 56.352 | 56.352 | 1 |
| recording | stop_delay p50 | ms | -3.573 | -3.573 | -3.573 | 1 |
| recording | stop_request max | ms | 60.683 | 60.683 | 60.683 | 1 |
| recording | stop_request p50 | ms | 2.264 | 2.264 | 2.264 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 56 | 56 | 56 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 149.701 | 149.701 | 149.701 | 1 |
| records_list (after stop) | latency p50 | ms | 118.167 | 118.167 | 118.167 | 1 |
| records_list (after stop) | latency p95 | ms | 140.417 | 140.417 | 140.417 | 1 |
| records_list (after stop) | latency p99 | ms | 149.701 | 149.701 | 149.701 | 1 |
| records_list (before recording) | latency max | ms | 199.562 | 199.562 | 199.562 | 1 |
| records_list (before recording) | latency p50 | ms | 98.991 | 98.991 | 98.991 | 1 |
| records_list (before recording) | latency p95 | ms | 114.554 | 114.554 | 114.554 | 1 |
| records_list (before recording) | latency p99 | ms | 199.562 | 199.562 | 199.562 | 1 |
| records_list (recording) | latency max | ms | 323.247 | 323.247 | 323.247 | 1 |
| records_list (recording) | latency p50 | ms | 100.265 | 100.265 | 100.265 | 1 |
| records_list (recording) | latency p95 | ms | 111.826 | 111.826 | 111.826 | 1 |
| records_list (recording) | latency p99 | ms | 157.165 | 157.165 | 157.165 | 1 |
| whole_run | cgroup_peak | bytes | 1053487104 | 1053487104 | 1053487104 | 1 |
| whole_run | cpu_ms | ms | 138240 | 138240 | 138240 | 1 |
| whole_run | database_file_updates | count | 7 | 7 | 7 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 503918592 | 503918592 | 503918592 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
