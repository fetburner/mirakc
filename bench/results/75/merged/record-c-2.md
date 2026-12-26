# c (x86_64)

- binary: mirakc 4.0.0-dev.0 b3d59e6ac87e29535b22e3eca19cfb1e327b63c1
- started at: 2026-12-26T11:58:22+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.474 | 11.474 | 11.474 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.272 | 3.272 | 3.272 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 6.344 | 6.344 | 6.344 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.474 | 11.474 | 11.474 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.859 | 5.859 | 5.859 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.377 | 1.377 | 1.377 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.918 | 1.918 | 1.918 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.827 | 2.827 | 2.827 | 1 |
| programs_by_service (recording) | latency max | ms | 8.076 | 8.076 | 8.076 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.601 | 1.601 | 1.601 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.314 | 2.314 | 2.314 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.643 | 2.643 | 2.643 | 1 |
| record_by_id (after stop) | latency max | ms | 7.515 | 7.515 | 7.515 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.067 | 3.067 | 3.067 | 1 |
| record_by_id (after stop) | latency p95 | ms | 6.341 | 6.341 | 6.341 | 1 |
| record_by_id (after stop) | latency p99 | ms | 7.515 | 7.515 | 7.515 | 1 |
| record_by_id (before recording) | latency max | ms | 1.44 | 1.44 | 1.44 | 1 |
| record_by_id (before recording) | latency p50 | ms | 0.737 | 0.737 | 0.737 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.009 | 1.009 | 1.009 | 1 |
| record_by_id (before recording) | latency p99 | ms | 1.124 | 1.124 | 1.124 | 1 |
| record_by_id (recording) | latency max | ms | 4 | 4 | 4 | 1 |
| record_by_id (recording) | latency p50 | ms | 0.752 | 0.752 | 0.752 | 1 |
| record_by_id (recording) | latency p95 | ms | 1.048 | 1.048 | 1.048 | 1 |
| record_by_id (recording) | latency p99 | ms | 1.231 | 1.231 | 1.231 | 1 |
| record_delete (recording) | latency max | ms | 24.617 | 24.617 | 24.617 | 1 |
| record_delete (recording) | latency p50 | ms | 2.019 | 2.019 | 2.019 | 1 |
| record_delete (recording) | latency p95 | ms | 19.538 | 19.538 | 19.538 | 1 |
| record_delete (recording) | latency p99 | ms | 24.617 | 24.617 | 24.617 | 1 |
| recording | cgroup_current max | bytes | 577978368 | 577978368 | 577978368 | 1 |
| recording | cgroup_current p50 | bytes | 577212416 | 577212416 | 577212416 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 425635 | 425635 | 425635 | 1 |
| recording | packets p50 | packets | 425373.5 | 425373.5 | 425373.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 44.928 | 44.928 | 44.928 | 1 |
| recording | start_delay p50 | ms | 27.051 | 27.051 | 27.051 | 1 |
| recording | start_request max | ms | 21.368 | 21.368 | 21.368 | 1 |
| recording | start_request p50 | ms | 6.254 | 6.254 | 6.254 | 1 |
| recording | stop_delay max | ms | -0.104 | -0.104 | -0.104 | 1 |
| recording | stop_delay p50 | ms | -9.789 | -9.789 | -9.789 | 1 |
| recording | stop_request max | ms | 2.584 | 2.584 | 2.584 | 1 |
| recording | stop_request p50 | ms | 0.651 | 0.651 | 0.651 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 114 | 114 | 114 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 6.573 | 6.573 | 6.573 | 1 |
| records_list (after stop) | latency p50 | ms | 3.514 | 3.514 | 3.514 | 1 |
| records_list (after stop) | latency p95 | ms | 4.395 | 4.395 | 4.395 | 1 |
| records_list (after stop) | latency p99 | ms | 6.573 | 6.573 | 6.573 | 1 |
| records_list (before recording) | latency max | ms | 2.866 | 2.866 | 2.866 | 1 |
| records_list (before recording) | latency p50 | ms | 2.071 | 2.071 | 2.071 | 1 |
| records_list (before recording) | latency p95 | ms | 2.608 | 2.608 | 2.608 | 1 |
| records_list (before recording) | latency p99 | ms | 2.76 | 2.76 | 2.76 | 1 |
| records_list (recording) | latency max | ms | 16.141 | 16.141 | 16.141 | 1 |
| records_list (recording) | latency p50 | ms | 2.092 | 2.092 | 2.092 | 1 |
| records_list (recording) | latency p95 | ms | 2.647 | 2.647 | 2.647 | 1 |
| records_list (recording) | latency p99 | ms | 3.097 | 3.097 | 3.097 | 1 |
| whole_run | cgroup_peak | bytes | 601579520 | 601579520 | 601579520 | 1 |
| whole_run | cpu_ms | ms | 18070 | 18070 | 18070 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 16 | 16 | 16 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 200740864 | 200740864 | 200740864 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
