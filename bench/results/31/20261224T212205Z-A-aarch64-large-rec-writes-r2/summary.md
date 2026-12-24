# A (aarch64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T21:22:05+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 45.173 | 45.173 | 45.173 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.431 | 3.431 | 3.431 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.042 | 10.042 | 10.042 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 45.173 | 45.173 | 45.173 | 1 |
| programs_by_service (before recording) | latency max | ms | 24.332 | 24.332 | 24.332 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.802 | 1.802 | 1.802 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.976 | 2.976 | 2.976 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 24.332 | 24.332 | 24.332 | 1 |
| programs_by_service (recording) | latency max | ms | 88.791 | 88.791 | 88.791 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.98 | 1.98 | 1.98 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.754 | 2.754 | 2.754 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.513 | 4.513 | 4.513 | 1 |
| record_by_id (after stop) | latency max | ms | 919.585 | 919.585 | 919.585 | 1 |
| record_by_id (after stop) | latency p50 | ms | 9.81 | 9.81 | 9.81 | 1 |
| record_by_id (after stop) | latency p95 | ms | 423.919 | 423.919 | 423.919 | 1 |
| record_by_id (after stop) | latency p99 | ms | 919.585 | 919.585 | 919.585 | 1 |
| record_by_id (before recording) | latency max | ms | 349.844 | 349.844 | 349.844 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.653 | 2.653 | 2.653 | 1 |
| record_by_id (before recording) | latency p95 | ms | 86.116 | 86.116 | 86.116 | 1 |
| record_by_id (before recording) | latency p99 | ms | 349.844 | 349.844 | 349.844 | 1 |
| record_by_id (recording) | latency max | ms | 521.098 | 521.098 | 521.098 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.577 | 2.577 | 2.577 | 1 |
| record_by_id (recording) | latency p95 | ms | 313.522 | 313.522 | 313.522 | 1 |
| record_by_id (recording) | latency p99 | ms | 397.649 | 397.649 | 397.649 | 1 |
| record_delete (recording) | latency max | ms | 680.106 | 680.106 | 680.106 | 1 |
| record_delete (recording) | latency p50 | ms | 16.531 | 16.531 | 16.531 | 1 |
| record_delete (recording) | latency p95 | ms | 456.169 | 456.169 | 456.169 | 1 |
| record_delete (recording) | latency p99 | ms | 680.106 | 680.106 | 680.106 | 1 |
| recording | cgroup_current max | bytes | 850882560 | 850882560 | 850882560 | 1 |
| recording | cgroup_current p50 | bytes | 812740608 | 812740608 | 812740608 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644902 | 644902 | 644902 | 1 |
| recording | packets p50 | packets | 640108.5 | 640108.5 | 640108.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 575.704 | 575.704 | 575.704 | 1 |
| recording | start_delay p50 | ms | 30.569 | 30.569 | 30.569 | 1 |
| recording | start_request max | ms | 841.017 | 841.017 | 841.017 | 1 |
| recording | start_request p50 | ms | 20.423 | 20.423 | 20.423 | 1 |
| recording | stop_delay max | ms | 387.147 | 387.147 | 387.147 | 1 |
| recording | stop_delay p50 | ms | -1.76 | -1.76 | -1.76 | 1 |
| recording | stop_request max | ms | 389.791 | 389.791 | 389.791 | 1 |
| recording | stop_request p50 | ms | 4.021 | 4.021 | 4.021 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 122 | 122 | 122 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1047.639 | 1047.639 | 1047.639 | 1 |
| records_list (after stop) | latency p50 | ms | 492.756 | 492.756 | 492.756 | 1 |
| records_list (after stop) | latency p95 | ms | 967.627 | 967.627 | 967.627 | 1 |
| records_list (after stop) | latency p99 | ms | 1047.639 | 1047.639 | 1047.639 | 1 |
| records_list (before recording) | latency max | ms | 585.046 | 585.046 | 585.046 | 1 |
| records_list (before recording) | latency p50 | ms | 459.538 | 459.538 | 459.538 | 1 |
| records_list (before recording) | latency p95 | ms | 542.303 | 542.303 | 542.303 | 1 |
| records_list (before recording) | latency p99 | ms | 585.046 | 585.046 | 585.046 | 1 |
| records_list (recording) | latency max | ms | 846.248 | 846.248 | 846.248 | 1 |
| records_list (recording) | latency p50 | ms | 488.647 | 488.647 | 488.647 | 1 |
| records_list (recording) | latency p95 | ms | 581.71 | 581.71 | 581.71 | 1 |
| records_list (recording) | latency p99 | ms | 610.983 | 610.983 | 610.983 | 1 |
| schedule_add (after stop) | latency max | ms | 1025.871 | 1025.871 | 1025.871 | 1 |
| schedule_add (after stop) | latency p50 | ms | 291.767 | 291.767 | 291.767 | 1 |
| schedule_add (after stop) | latency p95 | ms | 800.473 | 800.473 | 800.473 | 1 |
| schedule_add (after stop) | latency p99 | ms | 1025.871 | 1025.871 | 1025.871 | 1 |
| schedule_add (before recording) | latency max | ms | 709.062 | 709.062 | 709.062 | 1 |
| schedule_add (before recording) | latency p50 | ms | 248.064 | 248.064 | 248.064 | 1 |
| schedule_add (before recording) | latency p95 | ms | 343.54 | 343.54 | 343.54 | 1 |
| schedule_add (before recording) | latency p99 | ms | 709.062 | 709.062 | 709.062 | 1 |
| schedule_add (recording) | latency max | ms | 987.602 | 987.602 | 987.602 | 1 |
| schedule_add (recording) | latency p50 | ms | 279.232 | 279.232 | 279.232 | 1 |
| schedule_add (recording) | latency p95 | ms | 361.096 | 361.096 | 361.096 | 1 |
| schedule_add (recording) | latency p99 | ms | 689.758 | 689.758 | 689.758 | 1 |
| whole_run | cgroup_peak | bytes | 888254464 | 888254464 | 888254464 | 1 |
| whole_run | cpu_ms | ms | 278200 | 278200 | 278200 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 38 | 38 | 38 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 316432384 | 316432384 | 316432384 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
