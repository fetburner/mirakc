# A (x86_64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:27:12+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.398 | 4.398 | 4.398 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.126 | 2.126 | 2.126 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.297 | 4.297 | 4.297 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.398 | 4.398 | 4.398 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.913 | 2.913 | 2.913 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.055 | 1.055 | 1.055 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.279 | 1.279 | 1.279 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.913 | 2.913 | 2.913 | 1 |
| programs_by_service (recording) | latency max | ms | 3.851 | 3.851 | 3.851 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.254 | 1.254 | 1.254 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.542 | 1.542 | 1.542 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.957 | 2.957 | 2.957 | 1 |
| record_by_id (after stop) | latency max | ms | 322.956 | 322.956 | 322.956 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.874 | 4.874 | 4.874 | 1 |
| record_by_id (after stop) | latency p95 | ms | 250.819 | 250.819 | 250.819 | 1 |
| record_by_id (after stop) | latency p99 | ms | 322.956 | 322.956 | 322.956 | 1 |
| record_by_id (before recording) | latency max | ms | 343.276 | 343.276 | 343.276 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.324 | 1.324 | 1.324 | 1 |
| record_by_id (before recording) | latency p95 | ms | 44.239 | 44.239 | 44.239 | 1 |
| record_by_id (before recording) | latency p99 | ms | 343.276 | 343.276 | 343.276 | 1 |
| record_by_id (recording) | latency max | ms | 446.181 | 446.181 | 446.181 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.392 | 1.392 | 1.392 | 1 |
| record_by_id (recording) | latency p95 | ms | 172.917 | 172.917 | 172.917 | 1 |
| record_by_id (recording) | latency p99 | ms | 272.811 | 272.811 | 272.811 | 1 |
| record_delete (recording) | latency max | ms | 457.055 | 457.055 | 457.055 | 1 |
| record_delete (recording) | latency p50 | ms | 17.691 | 17.691 | 17.691 | 1 |
| record_delete (recording) | latency p95 | ms | 339.136 | 339.136 | 339.136 | 1 |
| record_delete (recording) | latency p99 | ms | 457.055 | 457.055 | 457.055 | 1 |
| recording | cgroup_current max | bytes | 856690688 | 856690688 | 856690688 | 1 |
| recording | cgroup_current p50 | bytes | 832638976 | 832638976 | 832638976 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644379 | 644379 | 644379 | 1 |
| recording | packets p50 | packets | 640718.5 | 640718.5 | 640718.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 533.237 | 533.237 | 533.237 | 1 |
| recording | start_delay p50 | ms | 21.984 | 21.984 | 21.984 | 1 |
| recording | start_request max | ms | 520.81 | 520.81 | 520.81 | 1 |
| recording | start_request p50 | ms | 13.499 | 13.499 | 13.499 | 1 |
| recording | stop_delay max | ms | 312.589 | 312.589 | 312.589 | 1 |
| recording | stop_delay p50 | ms | -5.802 | -5.802 | -5.802 | 1 |
| recording | stop_request max | ms | 323.969 | 323.969 | 323.969 | 1 |
| recording | stop_request p50 | ms | 0.837 | 0.837 | 0.837 | 1 |
| recording | truncated_bytes max | bytes | 164 | 164 | 164 | 1 |
| recording | truncated_bytes p50 | bytes | 88 | 88 | 88 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 749.295 | 749.295 | 749.295 | 1 |
| records_list (after stop) | latency p50 | ms | 388.909 | 388.909 | 388.909 | 1 |
| records_list (after stop) | latency p95 | ms | 481.188 | 481.188 | 481.188 | 1 |
| records_list (after stop) | latency p99 | ms | 749.295 | 749.295 | 749.295 | 1 |
| records_list (before recording) | latency max | ms | 428.348 | 428.348 | 428.348 | 1 |
| records_list (before recording) | latency p50 | ms | 351.929 | 351.929 | 351.929 | 1 |
| records_list (before recording) | latency p95 | ms | 381.895 | 381.895 | 381.895 | 1 |
| records_list (before recording) | latency p99 | ms | 428.348 | 428.348 | 428.348 | 1 |
| records_list (recording) | latency max | ms | 856.185 | 856.185 | 856.185 | 1 |
| records_list (recording) | latency p50 | ms | 365.679 | 365.679 | 365.679 | 1 |
| records_list (recording) | latency p95 | ms | 440.662 | 440.662 | 440.662 | 1 |
| records_list (recording) | latency p99 | ms | 470.285 | 470.285 | 470.285 | 1 |
| whole_run | cgroup_peak | bytes | 975978496 | 975978496 | 975978496 | 1 |
| whole_run | cpu_ms | ms | 256020 | 256020 | 256020 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 373952512 | 373952512 | 373952512 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
