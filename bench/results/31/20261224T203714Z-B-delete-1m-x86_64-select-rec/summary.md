# B-delete-1m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:37:14+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 139.241 | 139.241 | 139.241 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.435 | 3.435 | 3.435 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.46 | 9.46 | 9.46 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 139.241 | 139.241 | 139.241 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.372 | 2.372 | 2.372 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.196 | 1.196 | 1.196 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.96 | 1.96 | 1.96 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.372 | 2.372 | 2.372 | 1 |
| programs_by_service (recording) | latency max | ms | 3.433 | 3.433 | 3.433 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.356 | 1.356 | 1.356 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.121 | 2.121 | 2.121 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.758 | 2.758 | 2.758 | 1 |
| record_by_id (after stop) | latency max | ms | 304.812 | 304.812 | 304.812 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.698 | 7.698 | 7.698 | 1 |
| record_by_id (after stop) | latency p95 | ms | 281.863 | 281.863 | 281.863 | 1 |
| record_by_id (after stop) | latency p99 | ms | 304.812 | 304.812 | 304.812 | 1 |
| record_by_id (before recording) | latency max | ms | 716.37 | 716.37 | 716.37 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.718 | 2.718 | 2.718 | 1 |
| record_by_id (before recording) | latency p95 | ms | 290.406 | 290.406 | 290.406 | 1 |
| record_by_id (before recording) | latency p99 | ms | 716.37 | 716.37 | 716.37 | 1 |
| record_by_id (recording) | latency max | ms | 810.8 | 810.8 | 810.8 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.727 | 2.727 | 2.727 | 1 |
| record_by_id (recording) | latency p95 | ms | 225.007 | 225.007 | 225.007 | 1 |
| record_by_id (recording) | latency p99 | ms | 425.934 | 425.934 | 425.934 | 1 |
| record_delete (recording) | latency max | ms | 978.666 | 978.666 | 978.666 | 1 |
| record_delete (recording) | latency p50 | ms | 34.715 | 34.715 | 34.715 | 1 |
| record_delete (recording) | latency p95 | ms | 352.263 | 352.263 | 352.263 | 1 |
| record_delete (recording) | latency p99 | ms | 978.666 | 978.666 | 978.666 | 1 |
| recording | cgroup_current max | bytes | 881532928 | 881532928 | 881532928 | 1 |
| recording | cgroup_current p50 | bytes | 861724672 | 861724672 | 861724672 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 646470 | 646470 | 646470 | 1 |
| recording | packets p50 | packets | 639063 | 639063 | 639063 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 373.349 | 373.349 | 373.349 | 1 |
| recording | start_delay p50 | ms | 61.127 | 61.127 | 61.127 | 1 |
| recording | start_request max | ms | 478.308 | 478.308 | 478.308 | 1 |
| recording | start_request p50 | ms | 64.169 | 64.169 | 64.169 | 1 |
| recording | stop_delay max | ms | 289.218 | 289.218 | 289.218 | 1 |
| recording | stop_delay p50 | ms | -3.754 | -3.754 | -3.754 | 1 |
| recording | stop_request max | ms | 304.982 | 304.982 | 304.982 | 1 |
| recording | stop_request p50 | ms | 1.077 | 1.077 | 1.077 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 680.191 | 680.191 | 680.191 | 1 |
| records_list (after stop) | latency p50 | ms | 137.625 | 137.625 | 137.625 | 1 |
| records_list (after stop) | latency p95 | ms | 273.339 | 273.339 | 273.339 | 1 |
| records_list (after stop) | latency p99 | ms | 680.191 | 680.191 | 680.191 | 1 |
| records_list (before recording) | latency max | ms | 745.199 | 745.199 | 745.199 | 1 |
| records_list (before recording) | latency p50 | ms | 113.186 | 113.186 | 113.186 | 1 |
| records_list (before recording) | latency p95 | ms | 269.082 | 269.082 | 269.082 | 1 |
| records_list (before recording) | latency p99 | ms | 745.199 | 745.199 | 745.199 | 1 |
| records_list (recording) | latency max | ms | 957.017 | 957.017 | 957.017 | 1 |
| records_list (recording) | latency p50 | ms | 114.976 | 114.976 | 114.976 | 1 |
| records_list (recording) | latency p95 | ms | 274.869 | 274.869 | 274.869 | 1 |
| records_list (recording) | latency p99 | ms | 423.351 | 423.351 | 423.351 | 1 |
| schedule_add (after stop) | latency max | ms | 465.539 | 465.539 | 465.539 | 1 |
| schedule_add (after stop) | latency p50 | ms | 153.495 | 153.495 | 153.495 | 1 |
| schedule_add (after stop) | latency p95 | ms | 399.908 | 399.908 | 399.908 | 1 |
| schedule_add (after stop) | latency p99 | ms | 465.539 | 465.539 | 465.539 | 1 |
| schedule_add (before recording) | latency max | ms | 669.204 | 669.204 | 669.204 | 1 |
| schedule_add (before recording) | latency p50 | ms | 22.771 | 22.771 | 22.771 | 1 |
| schedule_add (before recording) | latency p95 | ms | 344.412 | 344.412 | 344.412 | 1 |
| schedule_add (before recording) | latency p99 | ms | 669.204 | 669.204 | 669.204 | 1 |
| schedule_add (recording) | latency max | ms | 1418.529 | 1418.529 | 1418.529 | 1 |
| schedule_add (recording) | latency p50 | ms | 31.008 | 31.008 | 31.008 | 1 |
| schedule_add (recording) | latency p95 | ms | 295.419 | 295.419 | 295.419 | 1 |
| schedule_add (recording) | latency p99 | ms | 463.492 | 463.492 | 463.492 | 1 |
| whole_run | cgroup_peak | bytes | 951988224 | 951988224 | 951988224 | 1 |
| whole_run | cpu_ms | ms | 126590 | 126590 | 126590 | 1 |
| whole_run | database_file_updates | count | 1536 | 1536 | 1536 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 373051392 | 373051392 | 373051392 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
