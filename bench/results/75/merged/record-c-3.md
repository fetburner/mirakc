# c (x86_64)

- binary: mirakc 4.0.0-dev.0 b3d59e6ac87e29535b22e3eca19cfb1e327b63c1
- started at: 2026-12-26T12:11:42+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.553 | 11.553 | 11.553 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.55 | 3.55 | 3.55 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.758 | 10.758 | 10.758 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.553 | 11.553 | 11.553 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.391 | 3.391 | 3.391 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 2.003 | 2.003 | 2.003 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.694 | 2.694 | 2.694 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.982 | 2.982 | 2.982 | 1 |
| programs_by_service (recording) | latency max | ms | 9.283 | 9.283 | 9.283 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.047 | 2.047 | 2.047 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.786 | 2.786 | 2.786 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.259 | 3.259 | 3.259 | 1 |
| record_by_id (after stop) | latency max | ms | 8.758 | 8.758 | 8.758 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.561 | 3.561 | 3.561 | 1 |
| record_by_id (after stop) | latency p95 | ms | 6.963 | 6.963 | 6.963 | 1 |
| record_by_id (after stop) | latency p99 | ms | 8.758 | 8.758 | 8.758 | 1 |
| record_by_id (before recording) | latency max | ms | 2.928 | 2.928 | 2.928 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.032 | 1.032 | 1.032 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.633 | 1.633 | 1.633 | 1 |
| record_by_id (before recording) | latency p99 | ms | 1.964 | 1.964 | 1.964 | 1 |
| record_by_id (recording) | latency max | ms | 3.352 | 3.352 | 3.352 | 1 |
| record_by_id (recording) | latency p50 | ms | 0.912 | 0.912 | 0.912 | 1 |
| record_by_id (recording) | latency p95 | ms | 1.436 | 1.436 | 1.436 | 1 |
| record_by_id (recording) | latency p99 | ms | 1.848 | 1.848 | 1.848 | 1 |
| record_delete (recording) | latency max | ms | 27.438 | 27.438 | 27.438 | 1 |
| record_delete (recording) | latency p50 | ms | 2.335 | 2.335 | 2.335 | 1 |
| record_delete (recording) | latency p95 | ms | 25.235 | 25.235 | 25.235 | 1 |
| record_delete (recording) | latency p99 | ms | 27.438 | 27.438 | 27.438 | 1 |
| recording | cgroup_current max | bytes | 589934592 | 589934592 | 589934592 | 1 |
| recording | cgroup_current p50 | bytes | 583983104 | 583983104 | 583983104 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 425635 | 425635 | 425635 | 1 |
| recording | packets p50 | packets | 425461 | 425461 | 425461 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 68.945 | 68.945 | 68.945 | 1 |
| recording | start_delay p50 | ms | 30.406 | 30.406 | 30.406 | 1 |
| recording | start_request max | ms | 30.777 | 30.777 | 30.777 | 1 |
| recording | start_request p50 | ms | 9.507 | 9.507 | 9.507 | 1 |
| recording | stop_delay max | ms | 0.374 | 0.374 | 0.374 | 1 |
| recording | stop_delay p50 | ms | -4.672 | -4.672 | -4.672 | 1 |
| recording | stop_request max | ms | 3.493 | 3.493 | 3.493 | 1 |
| recording | stop_request p50 | ms | 1.391 | 1.391 | 1.391 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 11.536 | 11.536 | 11.536 | 1 |
| records_list (after stop) | latency p50 | ms | 3.541 | 3.541 | 3.541 | 1 |
| records_list (after stop) | latency p95 | ms | 7.2 | 7.2 | 7.2 | 1 |
| records_list (after stop) | latency p99 | ms | 11.536 | 11.536 | 11.536 | 1 |
| records_list (before recording) | latency max | ms | 5.024 | 5.024 | 5.024 | 1 |
| records_list (before recording) | latency p50 | ms | 2.904 | 2.904 | 2.904 | 1 |
| records_list (before recording) | latency p95 | ms | 3.594 | 3.594 | 3.594 | 1 |
| records_list (before recording) | latency p99 | ms | 4.367 | 4.367 | 4.367 | 1 |
| records_list (recording) | latency max | ms | 6.97 | 6.97 | 6.97 | 1 |
| records_list (recording) | latency p50 | ms | 2.57 | 2.57 | 2.57 | 1 |
| records_list (recording) | latency p95 | ms | 3.062 | 3.062 | 3.062 | 1 |
| records_list (recording) | latency p99 | ms | 3.663 | 3.663 | 3.663 | 1 |
| whole_run | cgroup_peak | bytes | 609210368 | 609210368 | 609210368 | 1 |
| whole_run | cpu_ms | ms | 21170 | 21170 | 21170 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 16 | 16 | 16 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 207413248 | 207413248 | 207413248 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
