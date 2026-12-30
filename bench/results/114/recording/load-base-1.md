# base (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T04:05:29+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.827 | 10.827 | 10.827 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.614 | 3.614 | 3.614 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.428 | 7.428 | 7.428 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.827 | 10.827 | 10.827 | 1 |
| programs_by_service (before recording) | latency max | ms | 11.041 | 11.041 | 11.041 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.642 | 1.642 | 1.642 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.252 | 2.252 | 2.252 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 9.707 | 9.707 | 9.707 | 1 |
| programs_by_service (recording) | latency max | ms | 30.018 | 30.018 | 30.018 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.46 | 1.46 | 1.46 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.29 | 2.29 | 2.29 | 1 |
| programs_by_service (recording) | latency p99 | ms | 11.665 | 11.665 | 11.665 | 1 |
| record_by_id (after stop) | latency max | ms | 24.625 | 24.625 | 24.625 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.597 | 4.597 | 4.597 | 1 |
| record_by_id (after stop) | latency p95 | ms | 10.524 | 10.524 | 10.524 | 1 |
| record_by_id (after stop) | latency p99 | ms | 24.625 | 24.625 | 24.625 | 1 |
| record_by_id (before recording) | latency max | ms | 17.675 | 17.675 | 17.675 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.455 | 1.455 | 1.455 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.331 | 2.331 | 2.331 | 1 |
| record_by_id (before recording) | latency p99 | ms | 3.525 | 3.525 | 3.525 | 1 |
| record_by_id (recording) | latency max | ms | 38.205 | 38.205 | 38.205 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.302 | 1.302 | 1.302 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.299 | 2.299 | 2.299 | 1 |
| record_by_id (recording) | latency p99 | ms | 19.828 | 19.828 | 19.828 | 1 |
| record_delete (recording) | latency max | ms | 22.201 | 22.201 | 22.201 | 1 |
| record_delete (recording) | latency p50 | ms | 2.621 | 2.621 | 2.621 | 1 |
| record_delete (recording) | latency p95 | ms | 22.114 | 22.114 | 22.114 | 1 |
| record_delete (recording) | latency p99 | ms | 22.201 | 22.201 | 22.201 | 1 |
| recording | cgroup_current max | bytes | 579657728 | 579657728 | 579657728 | 1 |
| recording | cgroup_current p50 | bytes | 578473984 | 578473984 | 578473984 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638278 | 638278 | 638278 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 45.039 | 45.039 | 45.039 | 1 |
| recording | start_delay p50 | ms | 35.597 | 35.597 | 35.597 | 1 |
| recording | start_request max | ms | 22.606 | 22.606 | 22.606 | 1 |
| recording | start_request p50 | ms | 9.727 | 9.727 | 9.727 | 1 |
| recording | stop_delay max | ms | -1.188 | -1.188 | -1.188 | 1 |
| recording | stop_delay p50 | ms | -6.509 | -6.509 | -6.509 | 1 |
| recording | stop_request max | ms | 1.648 | 1.648 | 1.648 | 1 |
| recording | stop_request p50 | ms | 0.421 | 0.421 | 0.421 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 152 | 152 | 152 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 23.194 | 23.194 | 23.194 | 1 |
| records_list (after stop) | latency p50 | ms | 15.936 | 15.936 | 15.936 | 1 |
| records_list (after stop) | latency p95 | ms | 22.436 | 22.436 | 22.436 | 1 |
| records_list (after stop) | latency p99 | ms | 23.194 | 23.194 | 23.194 | 1 |
| records_list (before recording) | latency max | ms | 39.796 | 39.796 | 39.796 | 1 |
| records_list (before recording) | latency p50 | ms | 16.01 | 16.01 | 16.01 | 1 |
| records_list (before recording) | latency p95 | ms | 17.943 | 17.943 | 17.943 | 1 |
| records_list (before recording) | latency p99 | ms | 24.744 | 24.744 | 24.744 | 1 |
| records_list (recording) | latency max | ms | 34.22 | 34.22 | 34.22 | 1 |
| records_list (recording) | latency p50 | ms | 14.886 | 14.886 | 14.886 | 1 |
| records_list (recording) | latency p95 | ms | 17.432 | 17.432 | 17.432 | 1 |
| records_list (recording) | latency p99 | ms | 25.912 | 25.912 | 25.912 | 1 |
| whole_run | cgroup_peak | bytes | 602742784 | 602742784 | 602742784 | 1 |
| whole_run | cpu_ms | ms | 35730 | 35730 | 35730 | 1 |
| whole_run | database_file_updates | count | 0 | 0 | 0 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 17 | 17 | 17 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 70836224 | 70836224 | 70836224 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
