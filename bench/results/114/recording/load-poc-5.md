# poc (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T04:30:02+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.81 | 11.81 | 11.81 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.789 | 3.789 | 3.789 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.35 | 11.35 | 11.35 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.81 | 11.81 | 11.81 | 1 |
| programs_by_service (before recording) | latency max | ms | 24.445 | 24.445 | 24.445 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.666 | 1.666 | 1.666 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.207 | 2.207 | 2.207 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 9.122 | 9.122 | 9.122 | 1 |
| programs_by_service (recording) | latency max | ms | 28.806 | 28.806 | 28.806 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.627 | 1.627 | 1.627 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.248 | 2.248 | 2.248 | 1 |
| programs_by_service (recording) | latency p99 | ms | 7.193 | 7.193 | 7.193 | 1 |
| record_by_id (after stop) | latency max | ms | 25.786 | 25.786 | 25.786 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.008 | 5.008 | 5.008 | 1 |
| record_by_id (after stop) | latency p95 | ms | 18.252 | 18.252 | 18.252 | 1 |
| record_by_id (after stop) | latency p99 | ms | 25.786 | 25.786 | 25.786 | 1 |
| record_by_id (before recording) | latency max | ms | 28.849 | 28.849 | 28.849 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.662 | 1.662 | 1.662 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.335 | 2.335 | 2.335 | 1 |
| record_by_id (before recording) | latency p99 | ms | 21.885 | 21.885 | 21.885 | 1 |
| record_by_id (recording) | latency max | ms | 42.481 | 42.481 | 42.481 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.64 | 1.64 | 1.64 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.613 | 2.613 | 2.613 | 1 |
| record_by_id (recording) | latency p99 | ms | 21.117 | 21.117 | 21.117 | 1 |
| record_delete (recording) | latency max | ms | 45.296 | 45.296 | 45.296 | 1 |
| record_delete (recording) | latency p50 | ms | 2.727 | 2.727 | 2.727 | 1 |
| record_delete (recording) | latency p95 | ms | 43.782 | 43.782 | 43.782 | 1 |
| record_delete (recording) | latency p99 | ms | 45.296 | 45.296 | 45.296 | 1 |
| recording | cgroup_current max | bytes | 580628480 | 580628480 | 580628480 | 1 |
| recording | cgroup_current p50 | bytes | 579960832 | 579960832 | 579960832 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638453 | 638453 | 638453 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 73.974 | 73.974 | 73.974 | 1 |
| recording | start_delay p50 | ms | 42.147 | 42.147 | 42.147 | 1 |
| recording | start_request max | ms | 40.374 | 40.374 | 40.374 | 1 |
| recording | start_request p50 | ms | 11.4 | 11.4 | 11.4 | 1 |
| recording | stop_delay max | ms | -3.755 | -3.755 | -3.755 | 1 |
| recording | stop_delay p50 | ms | -6.807 | -6.807 | -6.807 | 1 |
| recording | stop_request max | ms | 2.554 | 2.554 | 2.554 | 1 |
| recording | stop_request p50 | ms | 0.853 | 0.853 | 0.853 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 68 | 68 | 68 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 41.08 | 41.08 | 41.08 | 1 |
| records_list (after stop) | latency p50 | ms | 19.012 | 19.012 | 19.012 | 1 |
| records_list (after stop) | latency p95 | ms | 28.849 | 28.849 | 28.849 | 1 |
| records_list (after stop) | latency p99 | ms | 41.08 | 41.08 | 41.08 | 1 |
| records_list (before recording) | latency max | ms | 25.285 | 25.285 | 25.285 | 1 |
| records_list (before recording) | latency p50 | ms | 16.576 | 16.576 | 16.576 | 1 |
| records_list (before recording) | latency p95 | ms | 17.762 | 17.762 | 17.762 | 1 |
| records_list (before recording) | latency p99 | ms | 19.995 | 19.995 | 19.995 | 1 |
| records_list (recording) | latency max | ms | 45.511 | 45.511 | 45.511 | 1 |
| records_list (recording) | latency p50 | ms | 16.269 | 16.269 | 16.269 | 1 |
| records_list (recording) | latency p95 | ms | 18.039 | 18.039 | 18.039 | 1 |
| records_list (recording) | latency p99 | ms | 29.234 | 29.234 | 29.234 | 1 |
| whole_run | cgroup_peak | bytes | 604504064 | 604504064 | 604504064 | 1 |
| whole_run | cpu_ms | ms | 38980 | 38980 | 38980 | 1 |
| whole_run | database_file_updates | count | 0 | 0 | 0 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 17 | 17 | 17 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 71843840 | 71843840 | 71843840 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
