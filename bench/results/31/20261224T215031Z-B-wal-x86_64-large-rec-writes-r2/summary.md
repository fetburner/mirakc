# B-wal (x86_64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:50:32+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 16.965 | 16.965 | 16.965 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 8.351 | 8.351 | 8.351 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 14.796 | 14.796 | 14.796 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 16.965 | 16.965 | 16.965 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.716 | 4.716 | 4.716 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.73 | 1.73 | 1.73 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.8 | 2.8 | 2.8 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.716 | 4.716 | 4.716 | 1 |
| programs_by_service (recording) | latency max | ms | 7.68 | 7.68 | 7.68 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.023 | 2.023 | 2.023 | 1 |
| programs_by_service (recording) | latency p95 | ms | 4.027 | 4.027 | 4.027 | 1 |
| programs_by_service (recording) | latency p99 | ms | 5.08 | 5.08 | 5.08 | 1 |
| record_by_id (after stop) | latency max | ms | 126.549 | 126.549 | 126.549 | 1 |
| record_by_id (after stop) | latency p50 | ms | 9.392 | 9.392 | 9.392 | 1 |
| record_by_id (after stop) | latency p95 | ms | 105.512 | 105.512 | 105.512 | 1 |
| record_by_id (after stop) | latency p99 | ms | 126.549 | 126.549 | 126.549 | 1 |
| record_by_id (before recording) | latency max | ms | 6.169 | 6.169 | 6.169 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.784 | 3.784 | 3.784 | 1 |
| record_by_id (before recording) | latency p95 | ms | 6.067 | 6.067 | 6.067 | 1 |
| record_by_id (before recording) | latency p99 | ms | 6.169 | 6.169 | 6.169 | 1 |
| record_by_id (recording) | latency max | ms | 68.69 | 68.69 | 68.69 | 1 |
| record_by_id (recording) | latency p50 | ms | 4.346 | 4.346 | 4.346 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.228 | 6.228 | 6.228 | 1 |
| record_by_id (recording) | latency p99 | ms | 8.04 | 8.04 | 8.04 | 1 |
| record_delete (recording) | latency max | ms | 116.088 | 116.088 | 116.088 | 1 |
| record_delete (recording) | latency p50 | ms | 8.556 | 8.556 | 8.556 | 1 |
| record_delete (recording) | latency p95 | ms | 54.561 | 54.561 | 54.561 | 1 |
| record_delete (recording) | latency p99 | ms | 116.088 | 116.088 | 116.088 | 1 |
| recording | cgroup_current max | bytes | 833499136 | 833499136 | 833499136 | 1 |
| recording | cgroup_current p50 | bytes | 805523456 | 805523456 | 805523456 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640893 | 640893 | 640893 | 1 |
| recording | packets p50 | packets | 638627 | 638627 | 638627 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 88.563 | 88.563 | 88.563 | 1 |
| recording | start_delay p50 | ms | 41.625 | 41.625 | 41.625 | 1 |
| recording | start_request max | ms | 179.947 | 179.947 | 179.947 | 1 |
| recording | start_request p50 | ms | 7.852 | 7.852 | 7.852 | 1 |
| recording | stop_delay max | ms | 52.83 | 52.83 | 52.83 | 1 |
| recording | stop_delay p50 | ms | -4.543 | -4.543 | -4.543 | 1 |
| recording | stop_request max | ms | 56.957 | 56.957 | 56.957 | 1 |
| recording | stop_request p50 | ms | 1.249 | 1.249 | 1.249 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 56 | 56 | 56 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 350.31 | 350.31 | 350.31 | 1 |
| records_list (after stop) | latency p50 | ms | 166.585 | 166.585 | 166.585 | 1 |
| records_list (after stop) | latency p95 | ms | 253.135 | 253.135 | 253.135 | 1 |
| records_list (after stop) | latency p99 | ms | 350.31 | 350.31 | 350.31 | 1 |
| records_list (before recording) | latency max | ms | 305.562 | 305.562 | 305.562 | 1 |
| records_list (before recording) | latency p50 | ms | 139.962 | 139.962 | 139.962 | 1 |
| records_list (before recording) | latency p95 | ms | 193.228 | 193.228 | 193.228 | 1 |
| records_list (before recording) | latency p99 | ms | 305.562 | 305.562 | 305.562 | 1 |
| records_list (recording) | latency max | ms | 256.671 | 256.671 | 256.671 | 1 |
| records_list (recording) | latency p50 | ms | 141.434 | 141.434 | 141.434 | 1 |
| records_list (recording) | latency p95 | ms | 157.392 | 157.392 | 157.392 | 1 |
| records_list (recording) | latency p99 | ms | 192.042 | 192.042 | 192.042 | 1 |
| schedule_add (after stop) | latency max | ms | 382.286 | 382.286 | 382.286 | 1 |
| schedule_add (after stop) | latency p50 | ms | 12.237 | 12.237 | 12.237 | 1 |
| schedule_add (after stop) | latency p95 | ms | 107.042 | 107.042 | 107.042 | 1 |
| schedule_add (after stop) | latency p99 | ms | 382.286 | 382.286 | 382.286 | 1 |
| schedule_add (before recording) | latency max | ms | 160.566 | 160.566 | 160.566 | 1 |
| schedule_add (before recording) | latency p50 | ms | 4.205 | 4.205 | 4.205 | 1 |
| schedule_add (before recording) | latency p95 | ms | 9.656 | 9.656 | 9.656 | 1 |
| schedule_add (before recording) | latency p99 | ms | 83.034 | 83.034 | 83.034 | 1 |
| schedule_add (recording) | latency max | ms | 308.181 | 308.181 | 308.181 | 1 |
| schedule_add (recording) | latency p50 | ms | 5.987 | 5.987 | 5.987 | 1 |
| schedule_add (recording) | latency p95 | ms | 12.52 | 12.52 | 12.52 | 1 |
| schedule_add (recording) | latency p99 | ms | 78.493 | 78.493 | 78.493 | 1 |
| whole_run | cgroup_peak | bytes | 878411776 | 878411776 | 878411776 | 1 |
| whole_run | cpu_ms | ms | 156790 | 156790 | 156790 | 1 |
| whole_run | database_file_updates | count | 31 | 31 | 31 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 320131072 | 320131072 | 320131072 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
