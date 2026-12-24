# B-wal (aarch64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T16:00:52+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 131.051 | 131.051 | 131.051 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.497 | 6.497 | 6.497 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.177 | 13.177 | 13.177 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 131.051 | 131.051 | 131.051 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.877 | 3.877 | 3.877 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.318 | 1.318 | 1.318 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.218 | 2.218 | 2.218 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.877 | 3.877 | 3.877 | 1 |
| programs_by_service (recording) | latency max | ms | 114.378 | 114.378 | 114.378 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.651 | 1.651 | 1.651 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.372 | 2.372 | 2.372 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.685 | 4.685 | 4.685 | 1 |
| record_by_id (after stop) | latency max | ms | 136.653 | 136.653 | 136.653 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.486 | 8.486 | 8.486 | 1 |
| record_by_id (after stop) | latency p95 | ms | 15.348 | 15.348 | 15.348 | 1 |
| record_by_id (after stop) | latency p99 | ms | 136.653 | 136.653 | 136.653 | 1 |
| record_by_id (before recording) | latency max | ms | 122.876 | 122.876 | 122.876 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.45 | 3.45 | 3.45 | 1 |
| record_by_id (before recording) | latency p95 | ms | 9.334 | 9.334 | 9.334 | 1 |
| record_by_id (before recording) | latency p99 | ms | 122.876 | 122.876 | 122.876 | 1 |
| record_by_id (recording) | latency max | ms | 794.41 | 794.41 | 794.41 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.27 | 3.27 | 3.27 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.975 | 4.975 | 4.975 | 1 |
| record_by_id (recording) | latency p99 | ms | 19.478 | 19.478 | 19.478 | 1 |
| record_delete (recording) | latency max | ms | 135.105 | 135.105 | 135.105 | 1 |
| record_delete (recording) | latency p50 | ms | 4.777 | 4.777 | 4.777 | 1 |
| record_delete (recording) | latency p95 | ms | 128.01 | 128.01 | 128.01 | 1 |
| record_delete (recording) | latency p99 | ms | 135.105 | 135.105 | 135.105 | 1 |
| recording | cgroup_current max | bytes | 961744896 | 961744896 | 961744896 | 1 |
| recording | cgroup_current p50 | bytes | 932327424 | 932327424 | 932327424 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640370 | 640370 | 640370 | 1 |
| recording | packets p50 | packets | 639063 | 639063 | 639063 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 73.471 | 73.471 | 73.471 | 1 |
| recording | start_delay p50 | ms | 28.946 | 28.946 | 28.946 | 1 |
| recording | start_request max | ms | 137.954 | 137.954 | 137.954 | 1 |
| recording | start_request p50 | ms | 14.093 | 14.093 | 14.093 | 1 |
| recording | stop_delay max | ms | 25.1 | 25.1 | 25.1 | 1 |
| recording | stop_delay p50 | ms | -8.3 | -8.3 | -8.3 | 1 |
| recording | stop_request max | ms | 31.297 | 31.297 | 31.297 | 1 |
| recording | stop_request p50 | ms | 0.901 | 0.901 | 0.901 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 54 | 54 | 54 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 468.168 | 468.168 | 468.168 | 1 |
| records_list (after stop) | latency p50 | ms | 111.878 | 111.878 | 111.878 | 1 |
| records_list (after stop) | latency p95 | ms | 169.246 | 169.246 | 169.246 | 1 |
| records_list (after stop) | latency p99 | ms | 468.168 | 468.168 | 468.168 | 1 |
| records_list (before recording) | latency max | ms | 166.653 | 166.653 | 166.653 | 1 |
| records_list (before recording) | latency p50 | ms | 95.585 | 95.585 | 95.585 | 1 |
| records_list (before recording) | latency p95 | ms | 105.169 | 105.169 | 105.169 | 1 |
| records_list (before recording) | latency p99 | ms | 166.653 | 166.653 | 166.653 | 1 |
| records_list (recording) | latency max | ms | 681.162 | 681.162 | 681.162 | 1 |
| records_list (recording) | latency p50 | ms | 95.43 | 95.43 | 95.43 | 1 |
| records_list (recording) | latency p95 | ms | 103.434 | 103.434 | 103.434 | 1 |
| records_list (recording) | latency p99 | ms | 131.709 | 131.709 | 131.709 | 1 |
| schedule_add (after stop) | latency max | ms | 475.964 | 475.964 | 475.964 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.934 | 6.934 | 6.934 | 1 |
| schedule_add (after stop) | latency p95 | ms | 135.634 | 135.634 | 135.634 | 1 |
| schedule_add (after stop) | latency p99 | ms | 475.964 | 475.964 | 475.964 | 1 |
| schedule_add (before recording) | latency max | ms | 135.674 | 135.674 | 135.674 | 1 |
| schedule_add (before recording) | latency p50 | ms | 13.838 | 13.838 | 13.838 | 1 |
| schedule_add (before recording) | latency p95 | ms | 126.659 | 126.659 | 126.659 | 1 |
| schedule_add (before recording) | latency p99 | ms | 135.674 | 135.674 | 135.674 | 1 |
| schedule_add (recording) | latency max | ms | 889.494 | 889.494 | 889.494 | 1 |
| schedule_add (recording) | latency p50 | ms | 14.472 | 14.472 | 14.472 | 1 |
| schedule_add (recording) | latency p95 | ms | 129.034 | 129.034 | 129.034 | 1 |
| schedule_add (recording) | latency p99 | ms | 151.449 | 151.449 | 151.449 | 1 |
| whole_run | cgroup_peak | bytes | 1016193024 | 1016193024 | 1016193024 | 1 |
| whole_run | cpu_ms | ms | 134360 | 134360 | 134360 | 1 |
| whole_run | database_file_updates | count | 22 | 22 | 22 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 464957440 | 464957440 | 464957440 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
