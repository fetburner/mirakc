# B-wal (x86_64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:43:18+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 212.751 | 212.751 | 212.751 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.408 | 7.408 | 7.408 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 178.353 | 178.353 | 178.353 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 212.751 | 212.751 | 212.751 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.333 | 4.333 | 4.333 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.479 | 1.479 | 1.479 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.619 | 3.619 | 3.619 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.333 | 4.333 | 4.333 | 1 |
| programs_by_service (recording) | latency max | ms | 6.586 | 6.586 | 6.586 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.735 | 1.735 | 1.735 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.063 | 3.063 | 3.063 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.172 | 4.172 | 4.172 | 1 |
| record_by_id (after stop) | latency max | ms | 22.269 | 22.269 | 22.269 | 1 |
| record_by_id (after stop) | latency p50 | ms | 11.274 | 11.274 | 11.274 | 1 |
| record_by_id (after stop) | latency p95 | ms | 16.633 | 16.633 | 16.633 | 1 |
| record_by_id (after stop) | latency p99 | ms | 22.269 | 22.269 | 22.269 | 1 |
| record_by_id (before recording) | latency max | ms | 54.316 | 54.316 | 54.316 | 1 |
| record_by_id (before recording) | latency p50 | ms | 4.195 | 4.195 | 4.195 | 1 |
| record_by_id (before recording) | latency p95 | ms | 6.484 | 6.484 | 6.484 | 1 |
| record_by_id (before recording) | latency p99 | ms | 54.316 | 54.316 | 54.316 | 1 |
| record_by_id (recording) | latency max | ms | 71.25 | 71.25 | 71.25 | 1 |
| record_by_id (recording) | latency p50 | ms | 4.725 | 4.725 | 4.725 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.539 | 6.539 | 6.539 | 1 |
| record_by_id (recording) | latency p99 | ms | 12.661 | 12.661 | 12.661 | 1 |
| record_delete (recording) | latency max | ms | 112.148 | 112.148 | 112.148 | 1 |
| record_delete (recording) | latency p50 | ms | 5.981 | 5.981 | 5.981 | 1 |
| record_delete (recording) | latency p95 | ms | 105.232 | 105.232 | 105.232 | 1 |
| record_delete (recording) | latency p99 | ms | 112.148 | 112.148 | 112.148 | 1 |
| recording | cgroup_current max | bytes | 1071435776 | 1071435776 | 1071435776 | 1 |
| recording | cgroup_current p50 | bytes | 949764096 | 949764096 | 949764096 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640370 | 640370 | 640370 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 131.309 | 131.309 | 131.309 | 1 |
| recording | start_delay p50 | ms | 36.964 | 36.964 | 36.964 | 1 |
| recording | start_request max | ms | 102.67 | 102.67 | 102.67 | 1 |
| recording | start_request p50 | ms | 7.756 | 7.756 | 7.756 | 1 |
| recording | stop_delay max | ms | 82.095 | 82.095 | 82.095 | 1 |
| recording | stop_delay p50 | ms | -4.886 | -4.886 | -4.886 | 1 |
| recording | stop_request max | ms | 96.402 | 96.402 | 96.402 | 1 |
| recording | stop_request p50 | ms | 0.753 | 0.753 | 0.753 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 56 | 56 | 56 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 385.17 | 385.17 | 385.17 | 1 |
| records_list (after stop) | latency p50 | ms | 167.568 | 167.568 | 167.568 | 1 |
| records_list (after stop) | latency p95 | ms | 275.918 | 275.918 | 275.918 | 1 |
| records_list (after stop) | latency p99 | ms | 385.17 | 385.17 | 385.17 | 1 |
| records_list (before recording) | latency max | ms | 166.131 | 166.131 | 166.131 | 1 |
| records_list (before recording) | latency p50 | ms | 136.405 | 136.405 | 136.405 | 1 |
| records_list (before recording) | latency p95 | ms | 154.397 | 154.397 | 154.397 | 1 |
| records_list (before recording) | latency p99 | ms | 166.131 | 166.131 | 166.131 | 1 |
| records_list (recording) | latency max | ms | 223.1 | 223.1 | 223.1 | 1 |
| records_list (recording) | latency p50 | ms | 143.107 | 143.107 | 143.107 | 1 |
| records_list (recording) | latency p95 | ms | 158.923 | 158.923 | 158.923 | 1 |
| records_list (recording) | latency p99 | ms | 206.375 | 206.375 | 206.375 | 1 |
| whole_run | cgroup_peak | bytes | 1125888000 | 1125888000 | 1125888000 | 1 |
| whole_run | cpu_ms | ms | 156730 | 156730 | 156730 | 1 |
| whole_run | database_file_updates | count | 8 | 8 | 8 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 589230080 | 589230080 | 589230080 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
