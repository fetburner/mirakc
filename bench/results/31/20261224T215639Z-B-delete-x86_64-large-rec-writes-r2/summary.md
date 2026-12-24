# B-delete (x86_64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:56:39+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 189.064 | 189.064 | 189.064 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 8.781 | 8.781 | 8.781 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 16.514 | 16.514 | 16.514 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 189.064 | 189.064 | 189.064 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.983 | 3.983 | 3.983 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.455 | 1.455 | 1.455 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.408 | 3.408 | 3.408 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.983 | 3.983 | 3.983 | 1 |
| programs_by_service (recording) | latency max | ms | 67.261 | 67.261 | 67.261 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.957 | 1.957 | 1.957 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.8 | 3.8 | 3.8 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.831 | 4.831 | 4.831 | 1 |
| record_by_id (after stop) | latency max | ms | 255.978 | 255.978 | 255.978 | 1 |
| record_by_id (after stop) | latency p50 | ms | 9.781 | 9.781 | 9.781 | 1 |
| record_by_id (after stop) | latency p95 | ms | 95.384 | 95.384 | 95.384 | 1 |
| record_by_id (after stop) | latency p99 | ms | 255.978 | 255.978 | 255.978 | 1 |
| record_by_id (before recording) | latency max | ms | 13.928 | 13.928 | 13.928 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.665 | 3.665 | 3.665 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.543 | 5.543 | 5.543 | 1 |
| record_by_id (before recording) | latency p99 | ms | 13.928 | 13.928 | 13.928 | 1 |
| record_by_id (recording) | latency max | ms | 251.468 | 251.468 | 251.468 | 1 |
| record_by_id (recording) | latency p50 | ms | 4.23 | 4.23 | 4.23 | 1 |
| record_by_id (recording) | latency p95 | ms | 7.094 | 7.094 | 7.094 | 1 |
| record_by_id (recording) | latency p99 | ms | 47.79 | 47.79 | 47.79 | 1 |
| record_delete (recording) | latency max | ms | 378.657 | 378.657 | 378.657 | 1 |
| record_delete (recording) | latency p50 | ms | 12.173 | 12.173 | 12.173 | 1 |
| record_delete (recording) | latency p95 | ms | 108.57 | 108.57 | 108.57 | 1 |
| record_delete (recording) | latency p99 | ms | 378.657 | 378.657 | 378.657 | 1 |
| recording | cgroup_current max | bytes | 891011072 | 891011072 | 891011072 | 1 |
| recording | cgroup_current p50 | bytes | 843853824 | 843853824 | 843853824 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 643507 | 643507 | 643507 | 1 |
| recording | packets p50 | packets | 639150 | 639150 | 639150 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 221.149 | 221.149 | 221.149 | 1 |
| recording | start_delay p50 | ms | 44.03 | 44.03 | 44.03 | 1 |
| recording | start_request max | ms | 449.775 | 449.775 | 449.775 | 1 |
| recording | start_request p50 | ms | 14.072 | 14.072 | 14.072 | 1 |
| recording | stop_delay max | ms | 23.178 | 23.178 | 23.178 | 1 |
| recording | stop_delay p50 | ms | -4.939 | -4.939 | -4.939 | 1 |
| recording | stop_request max | ms | 28.705 | 28.705 | 28.705 | 1 |
| recording | stop_request p50 | ms | 2.347 | 2.347 | 2.347 | 1 |
| recording | truncated_bytes max | bytes | 164 | 164 | 164 | 1 |
| recording | truncated_bytes p50 | bytes | 90 | 90 | 90 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 369.597 | 369.597 | 369.597 | 1 |
| records_list (after stop) | latency p50 | ms | 171.894 | 171.894 | 171.894 | 1 |
| records_list (after stop) | latency p95 | ms | 353.979 | 353.979 | 353.979 | 1 |
| records_list (after stop) | latency p99 | ms | 369.597 | 369.597 | 369.597 | 1 |
| records_list (before recording) | latency max | ms | 412.728 | 412.728 | 412.728 | 1 |
| records_list (before recording) | latency p50 | ms | 139.434 | 139.434 | 139.434 | 1 |
| records_list (before recording) | latency p95 | ms | 148.652 | 148.652 | 148.652 | 1 |
| records_list (before recording) | latency p99 | ms | 412.728 | 412.728 | 412.728 | 1 |
| records_list (recording) | latency max | ms | 239.433 | 239.433 | 239.433 | 1 |
| records_list (recording) | latency p50 | ms | 143.047 | 143.047 | 143.047 | 1 |
| records_list (recording) | latency p95 | ms | 153.393 | 153.393 | 153.393 | 1 |
| records_list (recording) | latency p99 | ms | 195.286 | 195.286 | 195.286 | 1 |
| schedule_add (after stop) | latency max | ms | 252.464 | 252.464 | 252.464 | 1 |
| schedule_add (after stop) | latency p50 | ms | 15.038 | 15.038 | 15.038 | 1 |
| schedule_add (after stop) | latency p95 | ms | 113.706 | 113.706 | 113.706 | 1 |
| schedule_add (after stop) | latency p99 | ms | 252.464 | 252.464 | 252.464 | 1 |
| schedule_add (before recording) | latency max | ms | 270.325 | 270.325 | 270.325 | 1 |
| schedule_add (before recording) | latency p50 | ms | 2.493 | 2.493 | 2.493 | 1 |
| schedule_add (before recording) | latency p95 | ms | 33.286 | 33.286 | 33.286 | 1 |
| schedule_add (before recording) | latency p99 | ms | 161.729 | 161.729 | 161.729 | 1 |
| schedule_add (recording) | latency max | ms | 350.462 | 350.462 | 350.462 | 1 |
| schedule_add (recording) | latency p50 | ms | 6.259 | 6.259 | 6.259 | 1 |
| schedule_add (recording) | latency p95 | ms | 14.649 | 14.649 | 14.649 | 1 |
| schedule_add (recording) | latency p99 | ms | 180.898 | 180.898 | 180.898 | 1 |
| whole_run | cgroup_peak | bytes | 929751040 | 929751040 | 929751040 | 1 |
| whole_run | cpu_ms | ms | 159400 | 159400 | 159400 | 1 |
| whole_run | database_file_updates | count | 1750 | 1750 | 1750 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 352944128 | 352944128 | 352944128 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
