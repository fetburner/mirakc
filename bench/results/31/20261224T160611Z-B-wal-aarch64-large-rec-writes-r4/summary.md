# B-wal (aarch64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T16:06:11+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 13.894 | 13.894 | 13.894 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.204 | 6.204 | 6.204 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.754 | 10.754 | 10.754 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 13.894 | 13.894 | 13.894 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.285 | 2.285 | 2.285 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.342 | 1.342 | 1.342 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.043 | 2.043 | 2.043 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.285 | 2.285 | 2.285 | 1 |
| programs_by_service (recording) | latency max | ms | 7.224 | 7.224 | 7.224 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.626 | 1.626 | 1.626 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.283 | 2.283 | 2.283 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.429 | 3.429 | 3.429 | 1 |
| record_by_id (after stop) | latency max | ms | 146.773 | 146.773 | 146.773 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.24 | 8.24 | 8.24 | 1 |
| record_by_id (after stop) | latency p95 | ms | 72.627 | 72.627 | 72.627 | 1 |
| record_by_id (after stop) | latency p99 | ms | 146.773 | 146.773 | 146.773 | 1 |
| record_by_id (before recording) | latency max | ms | 6.424 | 6.424 | 6.424 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.194 | 3.194 | 3.194 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.432 | 4.432 | 4.432 | 1 |
| record_by_id (before recording) | latency p99 | ms | 6.424 | 6.424 | 6.424 | 1 |
| record_by_id (recording) | latency max | ms | 516.988 | 516.988 | 516.988 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.182 | 3.182 | 3.182 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.934 | 4.934 | 4.934 | 1 |
| record_by_id (recording) | latency p99 | ms | 51.976 | 51.976 | 51.976 | 1 |
| record_delete (recording) | latency max | ms | 139.566 | 139.566 | 139.566 | 1 |
| record_delete (recording) | latency p50 | ms | 3.76 | 3.76 | 3.76 | 1 |
| record_delete (recording) | latency p95 | ms | 120.705 | 120.705 | 120.705 | 1 |
| record_delete (recording) | latency p99 | ms | 139.566 | 139.566 | 139.566 | 1 |
| recording | cgroup_current max | bytes | 1004916736 | 1004916736 | 1004916736 | 1 |
| recording | cgroup_current p50 | bytes | 991158272 | 991158272 | 991158272 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 102.661 | 102.661 | 102.661 | 1 |
| recording | start_delay p50 | ms | 23.727 | 23.727 | 23.727 | 1 |
| recording | start_request max | ms | 136.187 | 136.187 | 136.187 | 1 |
| recording | start_request p50 | ms | 6.957 | 6.957 | 6.957 | 1 |
| recording | stop_delay max | ms | 9.63 | 9.63 | 9.63 | 1 |
| recording | stop_delay p50 | ms | -5.039 | -5.039 | -5.039 | 1 |
| recording | stop_request max | ms | 14.49 | 14.49 | 14.49 | 1 |
| recording | stop_request p50 | ms | 0.544 | 0.544 | 0.544 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 296.15 | 296.15 | 296.15 | 1 |
| records_list (after stop) | latency p50 | ms | 109.348 | 109.348 | 109.348 | 1 |
| records_list (after stop) | latency p95 | ms | 198.566 | 198.566 | 198.566 | 1 |
| records_list (after stop) | latency p99 | ms | 296.15 | 296.15 | 296.15 | 1 |
| records_list (before recording) | latency max | ms | 211.52 | 211.52 | 211.52 | 1 |
| records_list (before recording) | latency p50 | ms | 96.843 | 96.843 | 96.843 | 1 |
| records_list (before recording) | latency p95 | ms | 107.314 | 107.314 | 107.314 | 1 |
| records_list (before recording) | latency p99 | ms | 211.52 | 211.52 | 211.52 | 1 |
| records_list (recording) | latency max | ms | 590.495 | 590.495 | 590.495 | 1 |
| records_list (recording) | latency p50 | ms | 96.558 | 96.558 | 96.558 | 1 |
| records_list (recording) | latency p95 | ms | 104.324 | 104.324 | 104.324 | 1 |
| records_list (recording) | latency p99 | ms | 141.161 | 141.161 | 141.161 | 1 |
| schedule_add (after stop) | latency max | ms | 250.879 | 250.879 | 250.879 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.379 | 6.379 | 6.379 | 1 |
| schedule_add (after stop) | latency p95 | ms | 117.385 | 117.385 | 117.385 | 1 |
| schedule_add (after stop) | latency p99 | ms | 250.879 | 250.879 | 250.879 | 1 |
| schedule_add (before recording) | latency max | ms | 130.305 | 130.305 | 130.305 | 1 |
| schedule_add (before recording) | latency p50 | ms | 13.659 | 13.659 | 13.659 | 1 |
| schedule_add (before recording) | latency p95 | ms | 123.779 | 123.779 | 123.779 | 1 |
| schedule_add (before recording) | latency p99 | ms | 127.549 | 127.549 | 127.549 | 1 |
| schedule_add (recording) | latency max | ms | 613.41 | 613.41 | 613.41 | 1 |
| schedule_add (recording) | latency p50 | ms | 14.297 | 14.297 | 14.297 | 1 |
| schedule_add (recording) | latency p95 | ms | 129.087 | 129.087 | 129.087 | 1 |
| schedule_add (recording) | latency p99 | ms | 142.881 | 142.881 | 142.881 | 1 |
| whole_run | cgroup_peak | bytes | 1048248320 | 1048248320 | 1048248320 | 1 |
| whole_run | cpu_ms | ms | 135350 | 135350 | 135350 | 1 |
| whole_run | database_file_updates | count | 24 | 24 | 24 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 506191872 | 506191872 | 506191872 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
