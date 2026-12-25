# B-delete (aarch64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:43:03+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 139.448 | 139.448 | 139.448 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 9.527 | 9.527 | 9.527 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 14.987 | 14.987 | 14.987 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 139.448 | 139.448 | 139.448 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.923 | 2.923 | 2.923 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.472 | 1.472 | 1.472 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.583 | 2.583 | 2.583 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.923 | 2.923 | 2.923 | 1 |
| programs_by_service (recording) | latency max | ms | 6.441 | 6.441 | 6.441 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.948 | 1.948 | 1.948 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.004 | 3.004 | 3.004 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.545 | 3.545 | 3.545 | 1 |
| record_by_id (after stop) | latency max | ms | 305.321 | 305.321 | 305.321 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.895 | 7.895 | 7.895 | 1 |
| record_by_id (after stop) | latency p95 | ms | 15.507 | 15.507 | 15.507 | 1 |
| record_by_id (after stop) | latency p99 | ms | 305.321 | 305.321 | 305.321 | 1 |
| record_by_id (before recording) | latency max | ms | 100.943 | 100.943 | 100.943 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.396 | 3.396 | 3.396 | 1 |
| record_by_id (before recording) | latency p95 | ms | 6.367 | 6.367 | 6.367 | 1 |
| record_by_id (before recording) | latency p99 | ms | 100.943 | 100.943 | 100.943 | 1 |
| record_by_id (recording) | latency max | ms | 304.739 | 304.739 | 304.739 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.592 | 3.592 | 3.592 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.859 | 6.859 | 6.859 | 1 |
| record_by_id (recording) | latency p99 | ms | 99.591 | 99.591 | 99.591 | 1 |
| record_delete (recording) | latency max | ms | 175.967 | 175.967 | 175.967 | 1 |
| record_delete (recording) | latency p50 | ms | 21.438 | 21.438 | 21.438 | 1 |
| record_delete (recording) | latency p95 | ms | 153.151 | 153.151 | 153.151 | 1 |
| record_delete (recording) | latency p99 | ms | 175.967 | 175.967 | 175.967 | 1 |
| recording | cgroup_current max | bytes | 824037376 | 824037376 | 824037376 | 1 |
| recording | cgroup_current p50 | bytes | 815652864 | 815652864 | 815652864 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641241 | 641241 | 641241 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 162.839 | 162.839 | 162.839 | 1 |
| recording | start_delay p50 | ms | 32.295 | 32.295 | 32.295 | 1 |
| recording | start_request max | ms | 260.092 | 260.092 | 260.092 | 1 |
| recording | start_request p50 | ms | 13.319 | 13.319 | 13.319 | 1 |
| recording | stop_delay max | ms | 8.297 | 8.297 | 8.297 | 1 |
| recording | stop_delay p50 | ms | -3.813 | -3.813 | -3.813 | 1 |
| recording | stop_request max | ms | 16.725 | 16.725 | 16.725 | 1 |
| recording | stop_request p50 | ms | 0.586 | 0.586 | 0.586 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 241.833 | 241.833 | 241.833 | 1 |
| records_list (after stop) | latency p50 | ms | 120.443 | 120.443 | 120.443 | 1 |
| records_list (after stop) | latency p95 | ms | 170.485 | 170.485 | 170.485 | 1 |
| records_list (after stop) | latency p99 | ms | 241.833 | 241.833 | 241.833 | 1 |
| records_list (before recording) | latency max | ms | 233.375 | 233.375 | 233.375 | 1 |
| records_list (before recording) | latency p50 | ms | 100.596 | 100.596 | 100.596 | 1 |
| records_list (before recording) | latency p95 | ms | 105.118 | 105.118 | 105.118 | 1 |
| records_list (before recording) | latency p99 | ms | 233.375 | 233.375 | 233.375 | 1 |
| records_list (recording) | latency max | ms | 371.61 | 371.61 | 371.61 | 1 |
| records_list (recording) | latency p50 | ms | 101.147 | 101.147 | 101.147 | 1 |
| records_list (recording) | latency p95 | ms | 106.555 | 106.555 | 106.555 | 1 |
| records_list (recording) | latency p99 | ms | 158.43 | 158.43 | 158.43 | 1 |
| schedule_add (after stop) | latency max | ms | 322.545 | 322.545 | 322.545 | 1 |
| schedule_add (after stop) | latency p50 | ms | 9.021 | 9.021 | 9.021 | 1 |
| schedule_add (after stop) | latency p95 | ms | 147.409 | 147.409 | 147.409 | 1 |
| schedule_add (after stop) | latency p99 | ms | 322.545 | 322.545 | 322.545 | 1 |
| schedule_add (before recording) | latency max | ms | 170.919 | 170.919 | 170.919 | 1 |
| schedule_add (before recording) | latency p50 | ms | 20.744 | 20.744 | 20.744 | 1 |
| schedule_add (before recording) | latency p95 | ms | 139.776 | 139.776 | 139.776 | 1 |
| schedule_add (before recording) | latency p99 | ms | 170.919 | 170.919 | 170.919 | 1 |
| schedule_add (recording) | latency max | ms | 448.51 | 448.51 | 448.51 | 1 |
| schedule_add (recording) | latency p50 | ms | 21.314 | 21.314 | 21.314 | 1 |
| schedule_add (recording) | latency p95 | ms | 145.519 | 145.519 | 145.519 | 1 |
| schedule_add (recording) | latency p99 | ms | 171.679 | 171.679 | 171.679 | 1 |
| whole_run | cgroup_peak | bytes | 875728896 | 875728896 | 875728896 | 1 |
| whole_run | cpu_ms | ms | 141080 | 141080 | 141080 | 1 |
| whole_run | database_file_updates | count | 1503 | 1503 | 1503 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 307580928 | 307580928 | 307580928 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
