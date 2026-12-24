# A (aarch64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:04:35+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.434 | 10.434 | 10.434 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.489 | 6.489 | 6.489 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.984 | 9.984 | 9.984 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.434 | 10.434 | 10.434 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.5 | 3.5 | 3.5 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.828 | 1.828 | 1.828 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.512 | 2.512 | 2.512 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.5 | 3.5 | 3.5 | 1 |
| programs_by_service (recording) | latency max | ms | 9.759 | 9.759 | 9.759 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.118 | 2.118 | 2.118 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.757 | 2.757 | 2.757 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.665 | 3.665 | 3.665 | 1 |
| record_by_id (after stop) | latency max | ms | 579.804 | 579.804 | 579.804 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.602 | 8.602 | 8.602 | 1 |
| record_by_id (after stop) | latency p95 | ms | 384.81 | 384.81 | 384.81 | 1 |
| record_by_id (after stop) | latency p99 | ms | 579.804 | 579.804 | 579.804 | 1 |
| record_by_id (before recording) | latency max | ms | 293.422 | 293.422 | 293.422 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.672 | 2.672 | 2.672 | 1 |
| record_by_id (before recording) | latency p95 | ms | 244.352 | 244.352 | 244.352 | 1 |
| record_by_id (before recording) | latency p99 | ms | 293.422 | 293.422 | 293.422 | 1 |
| record_by_id (recording) | latency max | ms | 536.797 | 536.797 | 536.797 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.702 | 2.702 | 2.702 | 1 |
| record_by_id (recording) | latency p95 | ms | 337.901 | 337.901 | 337.901 | 1 |
| record_by_id (recording) | latency p99 | ms | 484.875 | 484.875 | 484.875 | 1 |
| record_delete (recording) | latency max | ms | 447.205 | 447.205 | 447.205 | 1 |
| record_delete (recording) | latency p50 | ms | 16.961 | 16.961 | 16.961 | 1 |
| record_delete (recording) | latency p95 | ms | 412.724 | 412.724 | 412.724 | 1 |
| record_delete (recording) | latency p99 | ms | 447.205 | 447.205 | 447.205 | 1 |
| recording | cgroup_current max | bytes | 849416192 | 849416192 | 849416192 | 1 |
| recording | cgroup_current p50 | bytes | 843075584 | 843075584 | 843075584 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 647342 | 647342 | 647342 | 1 |
| recording | packets p50 | packets | 642113 | 642113 | 642113 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 456.403 | 456.403 | 456.403 | 1 |
| recording | start_delay p50 | ms | 32.063 | 32.063 | 32.063 | 1 |
| recording | start_request max | ms | 443.516 | 443.516 | 443.516 | 1 |
| recording | start_request p50 | ms | 134.321 | 134.321 | 134.321 | 1 |
| recording | stop_delay max | ms | 413.922 | 413.922 | 413.922 | 1 |
| recording | stop_delay p50 | ms | -2.925 | -2.925 | -2.925 | 1 |
| recording | stop_request max | ms | 419.85 | 419.85 | 419.85 | 1 |
| recording | stop_request p50 | ms | 8.883 | 8.883 | 8.883 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 52 | 52 | 52 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 924.225 | 924.225 | 924.225 | 1 |
| records_list (after stop) | latency p50 | ms | 491.768 | 491.768 | 491.768 | 1 |
| records_list (after stop) | latency p95 | ms | 911.281 | 911.281 | 911.281 | 1 |
| records_list (after stop) | latency p99 | ms | 924.225 | 924.225 | 924.225 | 1 |
| records_list (before recording) | latency max | ms | 588.239 | 588.239 | 588.239 | 1 |
| records_list (before recording) | latency p50 | ms | 449.155 | 449.155 | 449.155 | 1 |
| records_list (before recording) | latency p95 | ms | 548.343 | 548.343 | 548.343 | 1 |
| records_list (before recording) | latency p99 | ms | 588.239 | 588.239 | 588.239 | 1 |
| records_list (recording) | latency max | ms | 810.78 | 810.78 | 810.78 | 1 |
| records_list (recording) | latency p50 | ms | 493.626 | 493.626 | 493.626 | 1 |
| records_list (recording) | latency p95 | ms | 607.773 | 607.773 | 607.773 | 1 |
| records_list (recording) | latency p99 | ms | 647.24 | 647.24 | 647.24 | 1 |
| whole_run | cgroup_peak | bytes | 895778816 | 895778816 | 895778816 | 1 |
| whole_run | cpu_ms | ms | 272550 | 272550 | 272550 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 313044992 | 313044992 | 313044992 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
