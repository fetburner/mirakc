# B-delete (aarch64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:50:28+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 15.78 | 15.78 | 15.78 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.596 | 6.596 | 6.596 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.381 | 10.381 | 10.381 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 15.78 | 15.78 | 15.78 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.132 | 2.132 | 2.132 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.33 | 1.33 | 1.33 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.745 | 1.745 | 1.745 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.132 | 2.132 | 2.132 | 1 |
| programs_by_service (recording) | latency max | ms | 4.052 | 4.052 | 4.052 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.652 | 1.652 | 1.652 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.311 | 2.311 | 2.311 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.745 | 2.745 | 2.745 | 1 |
| record_by_id (after stop) | latency max | ms | 72.311 | 72.311 | 72.311 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.79 | 7.79 | 7.79 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.79 | 14.79 | 14.79 | 1 |
| record_by_id (after stop) | latency p99 | ms | 72.311 | 72.311 | 72.311 | 1 |
| record_by_id (before recording) | latency max | ms | 7.869 | 7.869 | 7.869 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.563 | 2.563 | 2.563 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.347 | 3.347 | 3.347 | 1 |
| record_by_id (before recording) | latency p99 | ms | 7.869 | 7.869 | 7.869 | 1 |
| record_by_id (recording) | latency max | ms | 128.7 | 128.7 | 128.7 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.626 | 2.626 | 2.626 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.451 | 3.451 | 3.451 | 1 |
| record_by_id (recording) | latency p99 | ms | 32.568 | 32.568 | 32.568 | 1 |
| record_delete (recording) | latency max | ms | 348.747 | 348.747 | 348.747 | 1 |
| record_delete (recording) | latency p50 | ms | 12.534 | 12.534 | 12.534 | 1 |
| record_delete (recording) | latency p95 | ms | 127.793 | 127.793 | 127.793 | 1 |
| record_delete (recording) | latency p99 | ms | 348.747 | 348.747 | 348.747 | 1 |
| recording | cgroup_current max | bytes | 822394880 | 822394880 | 822394880 | 1 |
| recording | cgroup_current p50 | bytes | 810659840 | 810659840 | 810659840 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640893 | 640893 | 640893 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 371.116 | 371.116 | 371.116 | 1 |
| recording | start_delay p50 | ms | 29.282 | 29.282 | 29.282 | 1 |
| recording | start_request max | ms | 352.78 | 352.78 | 352.78 | 1 |
| recording | start_request p50 | ms | 12.128 | 12.128 | 12.128 | 1 |
| recording | stop_delay max | ms | 0.452 | 0.452 | 0.452 | 1 |
| recording | stop_delay p50 | ms | -5.624 | -5.624 | -5.624 | 1 |
| recording | stop_request max | ms | 3.105 | 3.105 | 3.105 | 1 |
| recording | stop_request p50 | ms | 0.552 | 0.552 | 0.552 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 341.356 | 341.356 | 341.356 | 1 |
| records_list (after stop) | latency p50 | ms | 112.853 | 112.853 | 112.853 | 1 |
| records_list (after stop) | latency p95 | ms | 231.238 | 231.238 | 231.238 | 1 |
| records_list (after stop) | latency p99 | ms | 341.356 | 341.356 | 341.356 | 1 |
| records_list (before recording) | latency max | ms | 191.033 | 191.033 | 191.033 | 1 |
| records_list (before recording) | latency p50 | ms | 95.613 | 95.613 | 95.613 | 1 |
| records_list (before recording) | latency p95 | ms | 100.332 | 100.332 | 100.332 | 1 |
| records_list (before recording) | latency p99 | ms | 191.033 | 191.033 | 191.033 | 1 |
| records_list (recording) | latency max | ms | 204.017 | 204.017 | 204.017 | 1 |
| records_list (recording) | latency p50 | ms | 95.868 | 95.868 | 95.868 | 1 |
| records_list (recording) | latency p95 | ms | 99.947 | 99.947 | 99.947 | 1 |
| records_list (recording) | latency p99 | ms | 123.312 | 123.312 | 123.312 | 1 |
| whole_run | cgroup_peak | bytes | 879091712 | 879091712 | 879091712 | 1 |
| whole_run | cpu_ms | ms | 132380 | 132380 | 132380 | 1 |
| whole_run | database_file_updates | count | 242 | 242 | 242 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 331730944 | 331730944 | 331730944 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
