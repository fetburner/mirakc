# A-prime (aarch64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T14:41:18+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 128.32 | 128.32 | 128.32 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.222 | 6.222 | 6.222 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.131 | 10.131 | 10.131 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 128.32 | 128.32 | 128.32 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.208 | 2.208 | 2.208 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.303 | 1.303 | 1.303 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.852 | 1.852 | 1.852 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.208 | 2.208 | 2.208 | 1 |
| programs_by_service (recording) | latency max | ms | 13.07 | 13.07 | 13.07 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.677 | 1.677 | 1.677 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.346 | 2.346 | 2.346 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.831 | 2.831 | 2.831 | 1 |
| record_by_id (after stop) | latency max | ms | 132.458 | 132.458 | 132.458 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.081 | 8.081 | 8.081 | 1 |
| record_by_id (after stop) | latency p95 | ms | 41.911 | 41.911 | 41.911 | 1 |
| record_by_id (after stop) | latency p99 | ms | 132.458 | 132.458 | 132.458 | 1 |
| record_by_id (before recording) | latency max | ms | 195.581 | 195.581 | 195.581 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.647 | 2.647 | 2.647 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.485 | 4.485 | 4.485 | 1 |
| record_by_id (before recording) | latency p99 | ms | 195.581 | 195.581 | 195.581 | 1 |
| record_by_id (recording) | latency max | ms | 899.969 | 899.969 | 899.969 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.536 | 2.536 | 2.536 | 1 |
| record_by_id (recording) | latency p95 | ms | 15.403 | 15.403 | 15.403 | 1 |
| record_by_id (recording) | latency p99 | ms | 152.214 | 152.214 | 152.214 | 1 |
| record_delete (recording) | latency max | ms | 408.049 | 408.049 | 408.049 | 1 |
| record_delete (recording) | latency p50 | ms | 14.65 | 14.65 | 14.65 | 1 |
| record_delete (recording) | latency p95 | ms | 92.446 | 92.446 | 92.446 | 1 |
| record_delete (recording) | latency p99 | ms | 408.049 | 408.049 | 408.049 | 1 |
| recording | cgroup_current max | bytes | 1080569856 | 1080569856 | 1080569856 | 1 |
| recording | cgroup_current p50 | bytes | 1037668352 | 1037668352 | 1037668352 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640893 | 640893 | 640893 | 1 |
| recording | packets p50 | packets | 639324.5 | 639324.5 | 639324.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 113.179 | 113.179 | 113.179 | 1 |
| recording | start_delay p50 | ms | 27.928 | 27.928 | 27.928 | 1 |
| recording | start_request max | ms | 137.528 | 137.528 | 137.528 | 1 |
| recording | start_request p50 | ms | 23.044 | 23.044 | 23.044 | 1 |
| recording | stop_delay max | ms | 61.217 | 61.217 | 61.217 | 1 |
| recording | stop_delay p50 | ms | -0.465 | -0.465 | -0.465 | 1 |
| recording | stop_request max | ms | 69.38 | 69.38 | 69.38 | 1 |
| recording | stop_request p50 | ms | 6.006 | 6.006 | 6.006 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 62 | 62 | 62 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 315.717 | 315.717 | 315.717 | 1 |
| records_list (after stop) | latency p50 | ms | 166.683 | 166.683 | 166.683 | 1 |
| records_list (after stop) | latency p95 | ms | 214.247 | 214.247 | 214.247 | 1 |
| records_list (after stop) | latency p99 | ms | 315.717 | 315.717 | 315.717 | 1 |
| records_list (before recording) | latency max | ms | 183.716 | 183.716 | 183.716 | 1 |
| records_list (before recording) | latency p50 | ms | 150.519 | 150.519 | 150.519 | 1 |
| records_list (before recording) | latency p95 | ms | 160.786 | 160.786 | 160.786 | 1 |
| records_list (before recording) | latency p99 | ms | 183.716 | 183.716 | 183.716 | 1 |
| records_list (recording) | latency max | ms | 310.975 | 310.975 | 310.975 | 1 |
| records_list (recording) | latency p50 | ms | 152.387 | 152.387 | 152.387 | 1 |
| records_list (recording) | latency p95 | ms | 160.289 | 160.289 | 160.289 | 1 |
| records_list (recording) | latency p99 | ms | 202.547 | 202.547 | 202.547 | 1 |
| whole_run | cgroup_peak | bytes | 1129193472 | 1129193472 | 1129193472 | 1 |
| whole_run | cpu_ms | ms | 175290 | 175290 | 175290 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 544423936 | 544423936 | 544423936 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
