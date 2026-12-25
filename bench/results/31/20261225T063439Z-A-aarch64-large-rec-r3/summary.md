# A (aarch64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:34:39+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.211 | 11.211 | 11.211 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.581 | 3.581 | 3.581 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.318 | 10.318 | 10.318 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.211 | 11.211 | 11.211 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.141 | 3.141 | 3.141 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.642 | 1.642 | 1.642 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.296 | 2.296 | 2.296 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.141 | 3.141 | 3.141 | 1 |
| programs_by_service (recording) | latency max | ms | 19.081 | 19.081 | 19.081 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.88 | 1.88 | 1.88 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.626 | 2.626 | 2.626 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.383 | 4.383 | 4.383 | 1 |
| record_by_id (after stop) | latency max | ms | 950.265 | 950.265 | 950.265 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.196 | 10.196 | 10.196 | 1 |
| record_by_id (after stop) | latency p95 | ms | 369.821 | 369.821 | 369.821 | 1 |
| record_by_id (after stop) | latency p99 | ms | 950.265 | 950.265 | 950.265 | 1 |
| record_by_id (before recording) | latency max | ms | 598.107 | 598.107 | 598.107 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.692 | 2.692 | 2.692 | 1 |
| record_by_id (before recording) | latency p95 | ms | 134.75 | 134.75 | 134.75 | 1 |
| record_by_id (before recording) | latency p99 | ms | 598.107 | 598.107 | 598.107 | 1 |
| record_by_id (recording) | latency max | ms | 801.764 | 801.764 | 801.764 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.654 | 2.654 | 2.654 | 1 |
| record_by_id (recording) | latency p95 | ms | 138.237 | 138.237 | 138.237 | 1 |
| record_by_id (recording) | latency p99 | ms | 434.437 | 434.437 | 434.437 | 1 |
| record_delete (recording) | latency max | ms | 528.212 | 528.212 | 528.212 | 1 |
| record_delete (recording) | latency p50 | ms | 15.026 | 15.026 | 15.026 | 1 |
| record_delete (recording) | latency p95 | ms | 373.691 | 373.691 | 373.691 | 1 |
| record_delete (recording) | latency p99 | ms | 528.212 | 528.212 | 528.212 | 1 |
| recording | cgroup_current max | bytes | 828497920 | 828497920 | 828497920 | 1 |
| recording | cgroup_current p50 | bytes | 813051904 | 813051904 | 813051904 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642984 | 642984 | 642984 | 1 |
| recording | packets p50 | packets | 640108.5 | 640108.5 | 640108.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 549.71 | 549.71 | 549.71 | 1 |
| recording | start_delay p50 | ms | 23.993 | 23.993 | 23.993 | 1 |
| recording | start_request max | ms | 537.416 | 537.416 | 537.416 | 1 |
| recording | start_request p50 | ms | 12.835 | 12.835 | 12.835 | 1 |
| recording | stop_delay max | ms | 401.363 | 401.363 | 401.363 | 1 |
| recording | stop_delay p50 | ms | -1.07 | -1.07 | -1.07 | 1 |
| recording | stop_request max | ms | 402.63 | 402.63 | 402.63 | 1 |
| recording | stop_request p50 | ms | 1.773 | 1.773 | 1.773 | 1 |
| recording | truncated_bytes max | bytes | 160 | 160 | 160 | 1 |
| recording | truncated_bytes p50 | bytes | 70 | 70 | 70 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1153.1 | 1153.1 | 1153.1 | 1 |
| records_list (after stop) | latency p50 | ms | 471.766 | 471.766 | 471.766 | 1 |
| records_list (after stop) | latency p95 | ms | 1004.098 | 1004.098 | 1004.098 | 1 |
| records_list (after stop) | latency p99 | ms | 1153.1 | 1153.1 | 1153.1 | 1 |
| records_list (before recording) | latency max | ms | 561.413 | 561.413 | 561.413 | 1 |
| records_list (before recording) | latency p50 | ms | 441.489 | 441.489 | 441.489 | 1 |
| records_list (before recording) | latency p95 | ms | 520.765 | 520.765 | 520.765 | 1 |
| records_list (before recording) | latency p99 | ms | 561.413 | 561.413 | 561.413 | 1 |
| records_list (recording) | latency max | ms | 851.238 | 851.238 | 851.238 | 1 |
| records_list (recording) | latency p50 | ms | 459.643 | 459.643 | 459.643 | 1 |
| records_list (recording) | latency p95 | ms | 571.377 | 571.377 | 571.377 | 1 |
| records_list (recording) | latency p99 | ms | 724.77 | 724.77 | 724.77 | 1 |
| whole_run | cgroup_peak | bytes | 876843008 | 876843008 | 876843008 | 1 |
| whole_run | cpu_ms | ms | 260640 | 260640 | 260640 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 316813312 | 316813312 | 316813312 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
