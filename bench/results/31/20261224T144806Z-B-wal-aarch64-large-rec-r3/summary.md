# B-wal (aarch64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:48:06+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 132.245 | 132.245 | 132.245 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.836 | 4.836 | 4.836 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.339 | 10.339 | 10.339 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 132.245 | 132.245 | 132.245 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.243 | 3.243 | 3.243 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.308 | 1.308 | 1.308 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.062 | 2.062 | 2.062 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.243 | 3.243 | 3.243 | 1 |
| programs_by_service (recording) | latency max | ms | 7.805 | 7.805 | 7.805 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.572 | 1.572 | 1.572 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.057 | 2.057 | 2.057 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.913 | 2.913 | 2.913 | 1 |
| record_by_id (after stop) | latency max | ms | 73.531 | 73.531 | 73.531 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.829 | 8.829 | 8.829 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.592 | 14.592 | 14.592 | 1 |
| record_by_id (after stop) | latency p99 | ms | 73.531 | 73.531 | 73.531 | 1 |
| record_by_id (before recording) | latency max | ms | 46.811 | 46.811 | 46.811 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.283 | 3.283 | 3.283 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.168 | 4.168 | 4.168 | 1 |
| record_by_id (before recording) | latency p99 | ms | 46.811 | 46.811 | 46.811 | 1 |
| record_by_id (recording) | latency max | ms | 774.914 | 774.914 | 774.914 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.996 | 2.996 | 2.996 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.935 | 3.935 | 3.935 | 1 |
| record_by_id (recording) | latency p99 | ms | 45.381 | 45.381 | 45.381 | 1 |
| record_delete (recording) | latency max | ms | 133.068 | 133.068 | 133.068 | 1 |
| record_delete (recording) | latency p50 | ms | 5.111 | 5.111 | 5.111 | 1 |
| record_delete (recording) | latency p95 | ms | 128.892 | 128.892 | 128.892 | 1 |
| record_delete (recording) | latency p99 | ms | 133.068 | 133.068 | 133.068 | 1 |
| recording | cgroup_current max | bytes | 1012711424 | 1012711424 | 1012711424 | 1 |
| recording | cgroup_current p50 | bytes | 953753600 | 953753600 | 953753600 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 92.401 | 92.401 | 92.401 | 1 |
| recording | start_delay p50 | ms | 24.572 | 24.572 | 24.572 | 1 |
| recording | start_request max | ms | 72.799 | 72.799 | 72.799 | 1 |
| recording | start_request p50 | ms | 5.52 | 5.52 | 5.52 | 1 |
| recording | stop_delay max | ms | 2.739 | 2.739 | 2.739 | 1 |
| recording | stop_delay p50 | ms | -3.87 | -3.87 | -3.87 | 1 |
| recording | stop_request max | ms | 120.982 | 120.982 | 120.982 | 1 |
| recording | stop_request p50 | ms | 0.616 | 0.616 | 0.616 | 1 |
| recording | truncated_bytes max | bytes | 172 | 172 | 172 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 222.648 | 222.648 | 222.648 | 1 |
| records_list (after stop) | latency p50 | ms | 111.718 | 111.718 | 111.718 | 1 |
| records_list (after stop) | latency p95 | ms | 173.224 | 173.224 | 173.224 | 1 |
| records_list (after stop) | latency p99 | ms | 222.648 | 222.648 | 222.648 | 1 |
| records_list (before recording) | latency max | ms | 137.086 | 137.086 | 137.086 | 1 |
| records_list (before recording) | latency p50 | ms | 95.701 | 95.701 | 95.701 | 1 |
| records_list (before recording) | latency p95 | ms | 107.608 | 107.608 | 107.608 | 1 |
| records_list (before recording) | latency p99 | ms | 137.086 | 137.086 | 137.086 | 1 |
| records_list (recording) | latency max | ms | 203.679 | 203.679 | 203.679 | 1 |
| records_list (recording) | latency p50 | ms | 96.764 | 96.764 | 96.764 | 1 |
| records_list (recording) | latency p95 | ms | 105.443 | 105.443 | 105.443 | 1 |
| records_list (recording) | latency p99 | ms | 114.696 | 114.696 | 114.696 | 1 |
| whole_run | cgroup_peak | bytes | 1054392320 | 1054392320 | 1054392320 | 1 |
| whole_run | cpu_ms | ms | 134990 | 134990 | 134990 | 1 |
| whole_run | database_file_updates | count | 8 | 8 | 8 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 483774464 | 483774464 | 483774464 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
