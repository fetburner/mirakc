# B-wal (aarch64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:47:35+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.656 | 11.656 | 11.656 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.233 | 6.233 | 6.233 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.826 | 9.826 | 9.826 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.656 | 11.656 | 11.656 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.615 | 2.615 | 2.615 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.173 | 1.173 | 1.173 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.725 | 1.725 | 1.725 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.615 | 2.615 | 2.615 | 1 |
| programs_by_service (recording) | latency max | ms | 99.663 | 99.663 | 99.663 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.485 | 1.485 | 1.485 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.911 | 1.911 | 1.911 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.891 | 2.891 | 2.891 | 1 |
| record_by_id (after stop) | latency max | ms | 14.76 | 14.76 | 14.76 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.757 | 7.757 | 7.757 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.015 | 14.015 | 14.015 | 1 |
| record_by_id (after stop) | latency p99 | ms | 14.76 | 14.76 | 14.76 | 1 |
| record_by_id (before recording) | latency max | ms | 23.353 | 23.353 | 23.353 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.698 | 2.698 | 2.698 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.576 | 3.576 | 3.576 | 1 |
| record_by_id (before recording) | latency p99 | ms | 23.353 | 23.353 | 23.353 | 1 |
| record_by_id (recording) | latency max | ms | 95.697 | 95.697 | 95.697 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.777 | 2.777 | 2.777 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.882 | 3.882 | 3.882 | 1 |
| record_by_id (recording) | latency p99 | ms | 12.224 | 12.224 | 12.224 | 1 |
| record_delete (recording) | latency max | ms | 135.442 | 135.442 | 135.442 | 1 |
| record_delete (recording) | latency p50 | ms | 3.342 | 3.342 | 3.342 | 1 |
| record_delete (recording) | latency p95 | ms | 123.139 | 123.139 | 123.139 | 1 |
| record_delete (recording) | latency p99 | ms | 135.442 | 135.442 | 135.442 | 1 |
| recording | cgroup_current max | bytes | 991789056 | 991789056 | 991789056 | 1 |
| recording | cgroup_current p50 | bytes | 970043392 | 970043392 | 970043392 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 639237 | 639237 | 639237 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 152.078 | 152.078 | 152.078 | 1 |
| recording | start_delay p50 | ms | 22.236 | 22.236 | 22.236 | 1 |
| recording | start_request max | ms | 133.458 | 133.458 | 133.458 | 1 |
| recording | start_request p50 | ms | 6.121 | 6.121 | 6.121 | 1 |
| recording | stop_delay max | ms | 31.147 | 31.147 | 31.147 | 1 |
| recording | stop_delay p50 | ms | -4.732 | -4.732 | -4.732 | 1 |
| recording | stop_request max | ms | 32.006 | 32.006 | 32.006 | 1 |
| recording | stop_request p50 | ms | 1.445 | 1.445 | 1.445 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 184.886 | 184.886 | 184.886 | 1 |
| records_list (after stop) | latency p50 | ms | 108.623 | 108.623 | 108.623 | 1 |
| records_list (after stop) | latency p95 | ms | 130.117 | 130.117 | 130.117 | 1 |
| records_list (after stop) | latency p99 | ms | 184.886 | 184.886 | 184.886 | 1 |
| records_list (before recording) | latency max | ms | 119.53 | 119.53 | 119.53 | 1 |
| records_list (before recording) | latency p50 | ms | 93.977 | 93.977 | 93.977 | 1 |
| records_list (before recording) | latency p95 | ms | 106.788 | 106.788 | 106.788 | 1 |
| records_list (before recording) | latency p99 | ms | 119.53 | 119.53 | 119.53 | 1 |
| records_list (recording) | latency max | ms | 209.958 | 209.958 | 209.958 | 1 |
| records_list (recording) | latency p50 | ms | 94.477 | 94.477 | 94.477 | 1 |
| records_list (recording) | latency p95 | ms | 101.359 | 101.359 | 101.359 | 1 |
| records_list (recording) | latency p99 | ms | 157.083 | 157.083 | 157.083 | 1 |
| whole_run | cgroup_peak | bytes | 1032093696 | 1032093696 | 1032093696 | 1 |
| whole_run | cpu_ms | ms | 133090 | 133090 | 133090 | 1 |
| whole_run | database_file_updates | count | 8 | 8 | 8 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 501264384 | 501264384 | 501264384 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
