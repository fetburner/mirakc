# B-delete (x86_64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:46:47+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 8.536 | 8.536 | 8.536 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.949 | 2.949 | 2.949 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 6.174 | 6.174 | 6.174 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 8.536 | 8.536 | 8.536 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.223 | 2.223 | 2.223 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.072 | 1.072 | 1.072 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.533 | 1.533 | 1.533 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.199 | 2.199 | 2.199 | 1 |
| programs_by_service (recording) | latency max | ms | 2.952 | 2.952 | 2.952 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.316 | 1.316 | 1.316 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.776 | 1.776 | 1.776 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.369 | 2.369 | 2.369 | 1 |
| record_by_id (after stop) | latency max | ms | 57.612 | 57.612 | 57.612 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.131 | 5.131 | 5.131 | 1 |
| record_by_id (after stop) | latency p95 | ms | 9.199 | 9.199 | 9.199 | 1 |
| record_by_id (after stop) | latency p99 | ms | 57.612 | 57.612 | 57.612 | 1 |
| record_by_id (before recording) | latency max | ms | 102.345 | 102.345 | 102.345 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.923 | 1.923 | 1.923 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.919 | 2.919 | 2.919 | 1 |
| record_by_id (before recording) | latency p99 | ms | 94.776 | 94.776 | 94.776 | 1 |
| record_by_id (recording) | latency max | ms | 1064.779 | 1064.779 | 1064.779 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.024 | 2.024 | 2.024 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.206 | 3.206 | 3.206 | 1 |
| record_by_id (recording) | latency p99 | ms | 99.236 | 99.236 | 99.236 | 1 |
| record_delete (recording) | latency max | ms | 400.374 | 400.374 | 400.374 | 1 |
| record_delete (recording) | latency p50 | ms | 12.28 | 12.28 | 12.28 | 1 |
| record_delete (recording) | latency p95 | ms | 164.1 | 164.1 | 164.1 | 1 |
| record_delete (recording) | latency p99 | ms | 400.374 | 400.374 | 400.374 | 1 |
| recording | cgroup_current max | bytes | 827039744 | 827039744 | 827039744 | 1 |
| recording | cgroup_current p50 | bytes | 817217536 | 817217536 | 817217536 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640370 | 640370 | 640370 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 602.529 | 602.529 | 602.529 | 1 |
| recording | start_delay p50 | ms | 30.176 | 30.176 | 30.176 | 1 |
| recording | start_request max | ms | 584.74 | 584.74 | 584.74 | 1 |
| recording | start_request p50 | ms | 9.238 | 9.238 | 9.238 | 1 |
| recording | stop_delay max | ms | 12.382 | 12.382 | 12.382 | 1 |
| recording | stop_delay p50 | ms | -6.794 | -6.794 | -6.794 | 1 |
| recording | stop_request max | ms | 19.315 | 19.315 | 19.315 | 1 |
| recording | stop_request p50 | ms | 0.385 | 0.385 | 0.385 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 200.702 | 200.702 | 200.702 | 1 |
| records_list (after stop) | latency p50 | ms | 105.139 | 105.139 | 105.139 | 1 |
| records_list (after stop) | latency p95 | ms | 170.66 | 170.66 | 170.66 | 1 |
| records_list (after stop) | latency p99 | ms | 200.702 | 200.702 | 200.702 | 1 |
| records_list (before recording) | latency max | ms | 178.872 | 178.872 | 178.872 | 1 |
| records_list (before recording) | latency p50 | ms | 84.224 | 84.224 | 84.224 | 1 |
| records_list (before recording) | latency p95 | ms | 91.1 | 91.1 | 91.1 | 1 |
| records_list (before recording) | latency p99 | ms | 124.976 | 124.976 | 124.976 | 1 |
| records_list (recording) | latency max | ms | 629.876 | 629.876 | 629.876 | 1 |
| records_list (recording) | latency p50 | ms | 86.884 | 86.884 | 86.884 | 1 |
| records_list (recording) | latency p95 | ms | 93.439 | 93.439 | 93.439 | 1 |
| records_list (recording) | latency p99 | ms | 134.963 | 134.963 | 134.963 | 1 |
| whole_run | cgroup_peak | bytes | 875941888 | 875941888 | 875941888 | 1 |
| whole_run | cpu_ms | ms | 126820 | 126820 | 126820 | 1 |
| whole_run | database_file_updates | count | 229 | 229 | 229 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 316346368 | 316346368 | 316346368 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
