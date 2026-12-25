# B-wal (x86_64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:55:12+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 111.616 | 111.616 | 111.616 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.292 | 2.292 | 2.292 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.809 | 5.809 | 5.809 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 111.616 | 111.616 | 111.616 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.709 | 1.709 | 1.709 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.938 | 0.938 | 0.938 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.301 | 1.301 | 1.301 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.456 | 1.456 | 1.456 | 1 |
| programs_by_service (recording) | latency max | ms | 4.796 | 4.796 | 4.796 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.096 | 1.096 | 1.096 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.456 | 1.456 | 1.456 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.863 | 1.863 | 1.863 | 1 |
| record_by_id (after stop) | latency max | ms | 96.59 | 96.59 | 96.59 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.991 | 4.991 | 4.991 | 1 |
| record_by_id (after stop) | latency p95 | ms | 75.095 | 75.095 | 75.095 | 1 |
| record_by_id (after stop) | latency p99 | ms | 96.59 | 96.59 | 96.59 | 1 |
| record_by_id (before recording) | latency max | ms | 10.44 | 10.44 | 10.44 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.813 | 1.813 | 1.813 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.144 | 3.144 | 3.144 | 1 |
| record_by_id (before recording) | latency p99 | ms | 5.522 | 5.522 | 5.522 | 1 |
| record_by_id (recording) | latency max | ms | 541.178 | 541.178 | 541.178 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.924 | 1.924 | 1.924 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.965 | 2.965 | 2.965 | 1 |
| record_by_id (recording) | latency p99 | ms | 55.222 | 55.222 | 55.222 | 1 |
| record_delete (recording) | latency max | ms | 268.697 | 268.697 | 268.697 | 1 |
| record_delete (recording) | latency p50 | ms | 2.892 | 2.892 | 2.892 | 1 |
| record_delete (recording) | latency p95 | ms | 116.263 | 116.263 | 116.263 | 1 |
| record_delete (recording) | latency p99 | ms | 268.697 | 268.697 | 268.697 | 1 |
| recording | cgroup_current max | bytes | 919949312 | 919949312 | 919949312 | 1 |
| recording | cgroup_current p50 | bytes | 847101952 | 847101952 | 847101952 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 645599 | 645599 | 645599 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 324.571 | 324.571 | 324.571 | 1 |
| recording | start_delay p50 | ms | 25.084 | 25.084 | 25.084 | 1 |
| recording | start_request max | ms | 338.822 | 338.822 | 338.822 | 1 |
| recording | start_request p50 | ms | 8.981 | 8.981 | 8.981 | 1 |
| recording | stop_delay max | ms | 17.271 | 17.271 | 17.271 | 1 |
| recording | stop_delay p50 | ms | -2.403 | -2.403 | -2.403 | 1 |
| recording | stop_request max | ms | 29.195 | 29.195 | 29.195 | 1 |
| recording | stop_request p50 | ms | 0.39 | 0.39 | 0.39 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 225.159 | 225.159 | 225.159 | 1 |
| records_list (after stop) | latency p50 | ms | 105.409 | 105.409 | 105.409 | 1 |
| records_list (after stop) | latency p95 | ms | 190.557 | 190.557 | 190.557 | 1 |
| records_list (after stop) | latency p99 | ms | 225.159 | 225.159 | 225.159 | 1 |
| records_list (before recording) | latency max | ms | 184.522 | 184.522 | 184.522 | 1 |
| records_list (before recording) | latency p50 | ms | 87.685 | 87.685 | 87.685 | 1 |
| records_list (before recording) | latency p95 | ms | 91.824 | 91.824 | 91.824 | 1 |
| records_list (before recording) | latency p99 | ms | 120.982 | 120.982 | 120.982 | 1 |
| records_list (recording) | latency max | ms | 329.618 | 329.618 | 329.618 | 1 |
| records_list (recording) | latency p50 | ms | 89.074 | 89.074 | 89.074 | 1 |
| records_list (recording) | latency p95 | ms | 100.591 | 100.591 | 100.591 | 1 |
| records_list (recording) | latency p99 | ms | 146.884 | 146.884 | 146.884 | 1 |
| schedule_add (after stop) | latency max | ms | 155.308 | 155.308 | 155.308 | 1 |
| schedule_add (after stop) | latency p50 | ms | 5.604 | 5.604 | 5.604 | 1 |
| schedule_add (after stop) | latency p95 | ms | 107.539 | 107.539 | 107.539 | 1 |
| schedule_add (after stop) | latency p99 | ms | 155.308 | 155.308 | 155.308 | 1 |
| schedule_add (before recording) | latency max | ms | 126.992 | 126.992 | 126.992 | 1 |
| schedule_add (before recording) | latency p50 | ms | 3.602 | 3.602 | 3.602 | 1 |
| schedule_add (before recording) | latency p95 | ms | 19.961 | 19.961 | 19.961 | 1 |
| schedule_add (before recording) | latency p99 | ms | 125.187 | 125.187 | 125.187 | 1 |
| schedule_add (recording) | latency max | ms | 542.614 | 542.614 | 542.614 | 1 |
| schedule_add (recording) | latency p50 | ms | 15.496 | 15.496 | 15.496 | 1 |
| schedule_add (recording) | latency p95 | ms | 22.539 | 22.539 | 22.539 | 1 |
| schedule_add (recording) | latency p99 | ms | 152.246 | 152.246 | 152.246 | 1 |
| whole_run | cgroup_peak | bytes | 923103232 | 923103232 | 923103232 | 1 |
| whole_run | cpu_ms | ms | 125810 | 125810 | 125810 | 1 |
| whole_run | database_file_updates | count | 25 | 25 | 25 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 359174144 | 359174144 | 359174144 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
