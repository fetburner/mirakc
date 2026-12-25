# B-wal-16m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:33:43+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.843 | 4.843 | 4.843 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.314 | 2.314 | 2.314 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.439 | 4.439 | 4.439 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.843 | 4.843 | 4.843 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.468 | 1.468 | 1.468 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.924 | 0.924 | 0.924 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.183 | 1.183 | 1.183 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.256 | 1.256 | 1.256 | 1 |
| programs_by_service (recording) | latency max | ms | 91.916 | 91.916 | 91.916 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.092 | 1.092 | 1.092 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.422 | 1.422 | 1.422 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.742 | 1.742 | 1.742 | 1 |
| record_by_id (after stop) | latency max | ms | 6.967 | 6.967 | 6.967 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.295 | 3.295 | 3.295 | 1 |
| record_by_id (after stop) | latency p95 | ms | 6.636 | 6.636 | 6.636 | 1 |
| record_by_id (after stop) | latency p99 | ms | 6.967 | 6.967 | 6.967 | 1 |
| record_by_id (before recording) | latency max | ms | 5.658 | 5.658 | 5.658 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.806 | 1.806 | 1.806 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.151 | 3.151 | 3.151 | 1 |
| record_by_id (before recording) | latency p99 | ms | 5.194 | 5.194 | 5.194 | 1 |
| record_by_id (recording) | latency max | ms | 204.647 | 204.647 | 204.647 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.916 | 1.916 | 1.916 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.07 | 3.07 | 3.07 | 1 |
| record_by_id (recording) | latency p99 | ms | 52.317 | 52.317 | 52.317 | 1 |
| record_delete (recording) | latency max | ms | 307.197 | 307.197 | 307.197 | 1 |
| record_delete (recording) | latency p50 | ms | 5.973 | 5.973 | 5.973 | 1 |
| record_delete (recording) | latency p95 | ms | 120.185 | 120.185 | 120.185 | 1 |
| record_delete (recording) | latency p99 | ms | 307.197 | 307.197 | 307.197 | 1 |
| recording | cgroup_current max | bytes | 889942016 | 889942016 | 889942016 | 1 |
| recording | cgroup_current p50 | bytes | 846893056 | 846893056 | 846893056 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641764 | 641764 | 641764 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 302.5 | 302.5 | 302.5 | 1 |
| recording | start_delay p50 | ms | 16.103 | 16.103 | 16.103 | 1 |
| recording | start_request max | ms | 368.258 | 368.258 | 368.258 | 1 |
| recording | start_request p50 | ms | 5.185 | 5.185 | 5.185 | 1 |
| recording | stop_delay max | ms | 1.211 | 1.211 | 1.211 | 1 |
| recording | stop_delay p50 | ms | -3.471 | -3.471 | -3.471 | 1 |
| recording | stop_request max | ms | 7.731 | 7.731 | 7.731 | 1 |
| recording | stop_request p50 | ms | 0.271 | 0.271 | 0.271 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 152 | 152 | 152 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 176.345 | 176.345 | 176.345 | 1 |
| records_list (after stop) | latency p50 | ms | 88.573 | 88.573 | 88.573 | 1 |
| records_list (after stop) | latency p95 | ms | 163.2 | 163.2 | 163.2 | 1 |
| records_list (after stop) | latency p99 | ms | 176.345 | 176.345 | 176.345 | 1 |
| records_list (before recording) | latency max | ms | 175.335 | 175.335 | 175.335 | 1 |
| records_list (before recording) | latency p50 | ms | 81.209 | 81.209 | 81.209 | 1 |
| records_list (before recording) | latency p95 | ms | 83.989 | 83.989 | 83.989 | 1 |
| records_list (before recording) | latency p99 | ms | 153.294 | 153.294 | 153.294 | 1 |
| records_list (recording) | latency max | ms | 516.544 | 516.544 | 516.544 | 1 |
| records_list (recording) | latency p50 | ms | 82.139 | 82.139 | 82.139 | 1 |
| records_list (recording) | latency p95 | ms | 85.302 | 85.302 | 85.302 | 1 |
| records_list (recording) | latency p99 | ms | 137.515 | 137.515 | 137.515 | 1 |
| schedule_add (after stop) | latency max | ms | 127.286 | 127.286 | 127.286 | 1 |
| schedule_add (after stop) | latency p50 | ms | 7.211 | 7.211 | 7.211 | 1 |
| schedule_add (after stop) | latency p95 | ms | 49.538 | 49.538 | 49.538 | 1 |
| schedule_add (after stop) | latency p99 | ms | 127.286 | 127.286 | 127.286 | 1 |
| schedule_add (before recording) | latency max | ms | 59.133 | 59.133 | 59.133 | 1 |
| schedule_add (before recording) | latency p50 | ms | 9.431 | 9.431 | 9.431 | 1 |
| schedule_add (before recording) | latency p95 | ms | 11.141 | 11.141 | 11.141 | 1 |
| schedule_add (before recording) | latency p99 | ms | 54.391 | 54.391 | 54.391 | 1 |
| schedule_add (recording) | latency max | ms | 336.896 | 336.896 | 336.896 | 1 |
| schedule_add (recording) | latency p50 | ms | 9.654 | 9.654 | 9.654 | 1 |
| schedule_add (recording) | latency p95 | ms | 11.479 | 11.479 | 11.479 | 1 |
| schedule_add (recording) | latency p99 | ms | 79.135 | 79.135 | 79.135 | 1 |
| whole_run | cgroup_peak | bytes | 950235136 | 950235136 | 950235136 | 1 |
| whole_run | cpu_ms | ms | 125050 | 125050 | 125050 | 1 |
| whole_run | database_file_updates | count | 28 | 28 | 28 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 372772864 | 372772864 | 372772864 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
