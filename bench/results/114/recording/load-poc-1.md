# poc (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T04:08:12+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 19.551 | 19.551 | 19.551 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.386 | 3.386 | 3.386 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.762 | 9.762 | 9.762 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 19.551 | 19.551 | 19.551 | 1 |
| programs_by_service (before recording) | latency max | ms | 11.13 | 11.13 | 11.13 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.276 | 1.276 | 1.276 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.82 | 1.82 | 1.82 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.888 | 4.888 | 4.888 | 1 |
| programs_by_service (recording) | latency max | ms | 29.843 | 29.843 | 29.843 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.277 | 1.277 | 1.277 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.851 | 1.851 | 1.851 | 1 |
| programs_by_service (recording) | latency p99 | ms | 8.034 | 8.034 | 8.034 | 1 |
| record_by_id (after stop) | latency max | ms | 13.252 | 13.252 | 13.252 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.34 | 4.34 | 4.34 | 1 |
| record_by_id (after stop) | latency p95 | ms | 11.207 | 11.207 | 11.207 | 1 |
| record_by_id (after stop) | latency p99 | ms | 13.252 | 13.252 | 13.252 | 1 |
| record_by_id (before recording) | latency max | ms | 14.903 | 14.903 | 14.903 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.106 | 1.106 | 1.106 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.729 | 1.729 | 1.729 | 1 |
| record_by_id (before recording) | latency p99 | ms | 13.343 | 13.343 | 13.343 | 1 |
| record_by_id (recording) | latency max | ms | 32.112 | 32.112 | 32.112 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.1 | 1.1 | 1.1 | 1 |
| record_by_id (recording) | latency p95 | ms | 1.84 | 1.84 | 1.84 | 1 |
| record_by_id (recording) | latency p99 | ms | 12.876 | 12.876 | 12.876 | 1 |
| record_delete (recording) | latency max | ms | 68.357 | 68.357 | 68.357 | 1 |
| record_delete (recording) | latency p50 | ms | 2.186 | 2.186 | 2.186 | 1 |
| record_delete (recording) | latency p95 | ms | 31.821 | 31.821 | 31.821 | 1 |
| record_delete (recording) | latency p99 | ms | 68.357 | 68.357 | 68.357 | 1 |
| recording | cgroup_current max | bytes | 581042176 | 581042176 | 581042176 | 1 |
| recording | cgroup_current p50 | bytes | 580794368 | 580794368 | 580794368 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638801 | 638801 | 638801 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 92.518 | 92.518 | 92.518 | 1 |
| recording | start_delay p50 | ms | 34.741 | 34.741 | 34.741 | 1 |
| recording | start_request max | ms | 72.094 | 72.094 | 72.094 | 1 |
| recording | start_request p50 | ms | 12.155 | 12.155 | 12.155 | 1 |
| recording | stop_delay max | ms | -0.138 | -0.138 | -0.138 | 1 |
| recording | stop_delay p50 | ms | -12.558 | -12.558 | -12.558 | 1 |
| recording | stop_request max | ms | 2.678 | 2.678 | 2.678 | 1 |
| recording | stop_request p50 | ms | 1.003 | 1.003 | 1.003 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 114 | 114 | 114 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 28.221 | 28.221 | 28.221 | 1 |
| records_list (after stop) | latency p50 | ms | 16.209 | 16.209 | 16.209 | 1 |
| records_list (after stop) | latency p95 | ms | 22.572 | 22.572 | 22.572 | 1 |
| records_list (after stop) | latency p99 | ms | 28.221 | 28.221 | 28.221 | 1 |
| records_list (before recording) | latency max | ms | 18.365 | 18.365 | 18.365 | 1 |
| records_list (before recording) | latency p50 | ms | 12.4 | 12.4 | 12.4 | 1 |
| records_list (before recording) | latency p95 | ms | 16.274 | 16.274 | 16.274 | 1 |
| records_list (before recording) | latency p99 | ms | 17.053 | 17.053 | 17.053 | 1 |
| records_list (recording) | latency max | ms | 46.864 | 46.864 | 46.864 | 1 |
| records_list (recording) | latency p50 | ms | 12.474 | 12.474 | 12.474 | 1 |
| records_list (recording) | latency p95 | ms | 16.503 | 16.503 | 16.503 | 1 |
| records_list (recording) | latency p99 | ms | 21 | 21 | 21 | 1 |
| whole_run | cgroup_peak | bytes | 609861632 | 609861632 | 609861632 | 1 |
| whole_run | cpu_ms | ms | 33010 | 33010 | 33010 | 1 |
| whole_run | database_file_updates | count | 0 | 0 | 0 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 17 | 17 | 17 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 72994816 | 72994816 | 72994816 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
