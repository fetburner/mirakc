# A-prime (x86_64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:06:22+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.423 | 11.423 | 11.423 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.335 | 3.335 | 3.335 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 6.785 | 6.785 | 6.785 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.423 | 11.423 | 11.423 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.439 | 2.439 | 2.439 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.447 | 1.447 | 1.447 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.086 | 2.086 | 2.086 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.439 | 2.439 | 2.439 | 1 |
| programs_by_service (recording) | latency max | ms | 9.609 | 9.609 | 9.609 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.586 | 1.586 | 1.586 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.368 | 2.368 | 2.368 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.873 | 2.873 | 2.873 | 1 |
| record_by_id (after stop) | latency max | ms | 95.019 | 95.019 | 95.019 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.075 | 6.075 | 6.075 | 1 |
| record_by_id (after stop) | latency p95 | ms | 11.388 | 11.388 | 11.388 | 1 |
| record_by_id (after stop) | latency p99 | ms | 95.019 | 95.019 | 95.019 | 1 |
| record_by_id (before recording) | latency max | ms | 408.025 | 408.025 | 408.025 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.375 | 2.375 | 2.375 | 1 |
| record_by_id (before recording) | latency p95 | ms | 48.062 | 48.062 | 48.062 | 1 |
| record_by_id (before recording) | latency p99 | ms | 408.025 | 408.025 | 408.025 | 1 |
| record_by_id (recording) | latency max | ms | 637.156 | 637.156 | 637.156 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.49 | 2.49 | 2.49 | 1 |
| record_by_id (recording) | latency p95 | ms | 22.658 | 22.658 | 22.658 | 1 |
| record_by_id (recording) | latency p99 | ms | 338.009 | 338.009 | 338.009 | 1 |
| record_delete (recording) | latency max | ms | 322.404 | 322.404 | 322.404 | 1 |
| record_delete (recording) | latency p50 | ms | 17.042 | 17.042 | 17.042 | 1 |
| record_delete (recording) | latency p95 | ms | 136.299 | 136.299 | 136.299 | 1 |
| record_delete (recording) | latency p99 | ms | 322.404 | 322.404 | 322.404 | 1 |
| recording | cgroup_current max | bytes | 964055040 | 964055040 | 964055040 | 1 |
| recording | cgroup_current p50 | bytes | 942977024 | 942977024 | 942977024 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642636 | 642636 | 642636 | 1 |
| recording | packets p50 | packets | 640108.5 | 640108.5 | 640108.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 360.356 | 360.356 | 360.356 | 1 |
| recording | start_delay p50 | ms | 44.744 | 44.744 | 44.744 | 1 |
| recording | start_request max | ms | 345.876 | 345.876 | 345.876 | 1 |
| recording | start_request p50 | ms | 38.843 | 38.843 | 38.843 | 1 |
| recording | stop_delay max | ms | 89.448 | 89.448 | 89.448 | 1 |
| recording | stop_delay p50 | ms | -1.573 | -1.573 | -1.573 | 1 |
| recording | stop_request max | ms | 100.004 | 100.004 | 100.004 | 1 |
| recording | stop_request p50 | ms | 6.868 | 6.868 | 6.868 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 108 | 108 | 108 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 759.442 | 759.442 | 759.442 | 1 |
| records_list (after stop) | latency p50 | ms | 174.286 | 174.286 | 174.286 | 1 |
| records_list (after stop) | latency p95 | ms | 341.991 | 341.991 | 341.991 | 1 |
| records_list (after stop) | latency p99 | ms | 759.442 | 759.442 | 759.442 | 1 |
| records_list (before recording) | latency max | ms | 362.545 | 362.545 | 362.545 | 1 |
| records_list (before recording) | latency p50 | ms | 160.631 | 160.631 | 160.631 | 1 |
| records_list (before recording) | latency p95 | ms | 197.073 | 197.073 | 197.073 | 1 |
| records_list (before recording) | latency p99 | ms | 362.545 | 362.545 | 362.545 | 1 |
| records_list (recording) | latency max | ms | 360.533 | 360.533 | 360.533 | 1 |
| records_list (recording) | latency p50 | ms | 160.781 | 160.781 | 160.781 | 1 |
| records_list (recording) | latency p95 | ms | 190.98 | 190.98 | 190.98 | 1 |
| records_list (recording) | latency p99 | ms | 253.913 | 253.913 | 253.913 | 1 |
| whole_run | cgroup_peak | bytes | 1006841856 | 1006841856 | 1006841856 | 1 |
| whole_run | cpu_ms | ms | 181530 | 181530 | 181530 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 422264832 | 422264832 | 422264832 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
