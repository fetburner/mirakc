# A (aarch64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T19:56:08+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.34 | 4.34 | 4.34 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.08 | 2.08 | 2.08 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.338 | 4.338 | 4.338 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.34 | 4.34 | 4.34 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.176 | 2.176 | 2.176 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.004 | 1.004 | 1.004 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.554 | 1.554 | 1.554 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.176 | 2.176 | 2.176 | 1 |
| programs_by_service (recording) | latency max | ms | 7.693 | 7.693 | 7.693 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.213 | 1.213 | 1.213 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.521 | 1.521 | 1.521 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.566 | 2.566 | 2.566 | 1 |
| record_by_id (after stop) | latency max | ms | 327.76 | 327.76 | 327.76 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.168 | 5.168 | 5.168 | 1 |
| record_by_id (after stop) | latency p95 | ms | 245.645 | 245.645 | 245.645 | 1 |
| record_by_id (after stop) | latency p99 | ms | 327.76 | 327.76 | 327.76 | 1 |
| record_by_id (before recording) | latency max | ms | 283.43 | 283.43 | 283.43 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.46 | 1.46 | 1.46 | 1 |
| record_by_id (before recording) | latency p95 | ms | 49.615 | 49.615 | 49.615 | 1 |
| record_by_id (before recording) | latency p99 | ms | 283.43 | 283.43 | 283.43 | 1 |
| record_by_id (recording) | latency max | ms | 361.07 | 361.07 | 361.07 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.458 | 1.458 | 1.458 | 1 |
| record_by_id (recording) | latency p95 | ms | 27.286 | 27.286 | 27.286 | 1 |
| record_by_id (recording) | latency p99 | ms | 273.728 | 273.728 | 273.728 | 1 |
| record_delete (recording) | latency max | ms | 428.627 | 428.627 | 428.627 | 1 |
| record_delete (recording) | latency p50 | ms | 9.912 | 9.912 | 9.912 | 1 |
| record_delete (recording) | latency p95 | ms | 306.886 | 306.886 | 306.886 | 1 |
| record_delete (recording) | latency p99 | ms | 428.627 | 428.627 | 428.627 | 1 |
| recording | cgroup_current max | bytes | 855457792 | 855457792 | 855457792 | 1 |
| recording | cgroup_current p50 | bytes | 809312256 | 809312256 | 809312256 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 646122 | 646122 | 646122 | 1 |
| recording | packets p50 | packets | 640108.5 | 640108.5 | 640108.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 328.014 | 328.014 | 328.014 | 1 |
| recording | start_delay p50 | ms | 15.574 | 15.574 | 15.574 | 1 |
| recording | start_request max | ms | 318.27 | 318.27 | 318.27 | 1 |
| recording | start_request p50 | ms | 7.95 | 7.95 | 7.95 | 1 |
| recording | stop_delay max | ms | 228.074 | 228.074 | 228.074 | 1 |
| recording | stop_delay p50 | ms | -6.649 | -6.649 | -6.649 | 1 |
| recording | stop_request max | ms | 230.065 | 230.065 | 230.065 | 1 |
| recording | stop_request p50 | ms | 0.82 | 0.82 | 0.82 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 663.431 | 663.431 | 663.431 | 1 |
| records_list (after stop) | latency p50 | ms | 345.6 | 345.6 | 345.6 | 1 |
| records_list (after stop) | latency p95 | ms | 595.981 | 595.981 | 595.981 | 1 |
| records_list (after stop) | latency p99 | ms | 663.431 | 663.431 | 663.431 | 1 |
| records_list (before recording) | latency max | ms | 398.083 | 398.083 | 398.083 | 1 |
| records_list (before recording) | latency p50 | ms | 331.386 | 331.386 | 331.386 | 1 |
| records_list (before recording) | latency p95 | ms | 360.355 | 360.355 | 360.355 | 1 |
| records_list (before recording) | latency p99 | ms | 398.083 | 398.083 | 398.083 | 1 |
| records_list (recording) | latency max | ms | 645.847 | 645.847 | 645.847 | 1 |
| records_list (recording) | latency p50 | ms | 340.044 | 340.044 | 340.044 | 1 |
| records_list (recording) | latency p95 | ms | 388.844 | 388.844 | 388.844 | 1 |
| records_list (recording) | latency p99 | ms | 425.621 | 425.621 | 425.621 | 1 |
| whole_run | cgroup_peak | bytes | 895885312 | 895885312 | 895885312 | 1 |
| whole_run | cpu_ms | ms | 238850 | 238850 | 238850 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 312971264 | 312971264 | 312971264 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
