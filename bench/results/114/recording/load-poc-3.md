# poc (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T04:19:05+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 16.657 | 16.657 | 16.657 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.397 | 6.397 | 6.397 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.62 | 11.62 | 11.62 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 16.657 | 16.657 | 16.657 | 1 |
| programs_by_service (before recording) | latency max | ms | 18.841 | 18.841 | 18.841 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.587 | 1.587 | 1.587 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.09 | 2.09 | 2.09 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 6.489 | 6.489 | 6.489 | 1 |
| programs_by_service (recording) | latency max | ms | 39.223 | 39.223 | 39.223 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.622 | 1.622 | 1.622 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.146 | 2.146 | 2.146 | 1 |
| programs_by_service (recording) | latency p99 | ms | 14.121 | 14.121 | 14.121 | 1 |
| record_by_id (after stop) | latency max | ms | 21.868 | 21.868 | 21.868 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.482 | 6.482 | 6.482 | 1 |
| record_by_id (after stop) | latency p95 | ms | 13.435 | 13.435 | 13.435 | 1 |
| record_by_id (after stop) | latency p99 | ms | 21.868 | 21.868 | 21.868 | 1 |
| record_by_id (before recording) | latency max | ms | 10.927 | 10.927 | 10.927 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.451 | 1.451 | 1.451 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.278 | 2.278 | 2.278 | 1 |
| record_by_id (before recording) | latency p99 | ms | 5.168 | 5.168 | 5.168 | 1 |
| record_by_id (recording) | latency max | ms | 33.485 | 33.485 | 33.485 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.569 | 1.569 | 1.569 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.342 | 2.342 | 2.342 | 1 |
| record_by_id (recording) | latency p99 | ms | 10.011 | 10.011 | 10.011 | 1 |
| record_delete (recording) | latency max | ms | 37.578 | 37.578 | 37.578 | 1 |
| record_delete (recording) | latency p50 | ms | 2.406 | 2.406 | 2.406 | 1 |
| record_delete (recording) | latency p95 | ms | 35.596 | 35.596 | 35.596 | 1 |
| record_delete (recording) | latency p99 | ms | 37.578 | 37.578 | 37.578 | 1 |
| recording | cgroup_current max | bytes | 580263936 | 580263936 | 580263936 | 1 |
| recording | cgroup_current p50 | bytes | 579545088 | 579545088 | 579545088 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638976 | 638976 | 638976 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 75.694 | 75.694 | 75.694 | 1 |
| recording | start_delay p50 | ms | 36.31 | 36.31 | 36.31 | 1 |
| recording | start_request max | ms | 62.906 | 62.906 | 62.906 | 1 |
| recording | start_request p50 | ms | 17.49 | 17.49 | 17.49 | 1 |
| recording | stop_delay max | ms | 0.588 | 0.588 | 0.588 | 1 |
| recording | stop_delay p50 | ms | -3.21 | -3.21 | -3.21 | 1 |
| recording | stop_request max | ms | 4.21 | 4.21 | 4.21 | 1 |
| recording | stop_request p50 | ms | 0.635 | 0.635 | 0.635 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 31.885 | 31.885 | 31.885 | 1 |
| records_list (after stop) | latency p50 | ms | 19.291 | 19.291 | 19.291 | 1 |
| records_list (after stop) | latency p95 | ms | 24.049 | 24.049 | 24.049 | 1 |
| records_list (after stop) | latency p99 | ms | 31.885 | 31.885 | 31.885 | 1 |
| records_list (before recording) | latency max | ms | 28.698 | 28.698 | 28.698 | 1 |
| records_list (before recording) | latency p50 | ms | 16.382 | 16.382 | 16.382 | 1 |
| records_list (before recording) | latency p95 | ms | 17.508 | 17.508 | 17.508 | 1 |
| records_list (before recording) | latency p99 | ms | 21.912 | 21.912 | 21.912 | 1 |
| records_list (recording) | latency max | ms | 36.528 | 36.528 | 36.528 | 1 |
| records_list (recording) | latency p50 | ms | 16.348 | 16.348 | 16.348 | 1 |
| records_list (recording) | latency p95 | ms | 17.799 | 17.799 | 17.799 | 1 |
| records_list (recording) | latency p99 | ms | 27.918 | 27.918 | 27.918 | 1 |
| whole_run | cgroup_peak | bytes | 608292864 | 608292864 | 608292864 | 1 |
| whole_run | cpu_ms | ms | 38460 | 38460 | 38460 | 1 |
| whole_run | database_file_updates | count | 0 | 0 | 0 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 17 | 17 | 17 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 73007104 | 73007104 | 73007104 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
