# A (aarch64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T14:35:12+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.702 | 10.702 | 10.702 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.292 | 6.292 | 6.292 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.328 | 10.328 | 10.328 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.702 | 10.702 | 10.702 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.016 | 4.016 | 4.016 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.916 | 1.916 | 1.916 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.129 | 3.129 | 3.129 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.016 | 4.016 | 4.016 | 1 |
| programs_by_service (recording) | latency max | ms | 12.335 | 12.335 | 12.335 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.052 | 2.052 | 2.052 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.876 | 2.876 | 2.876 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.957 | 3.957 | 3.957 | 1 |
| record_by_id (after stop) | latency max | ms | 360.159 | 360.159 | 360.159 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.201 | 8.201 | 8.201 | 1 |
| record_by_id (after stop) | latency p95 | ms | 349.68 | 349.68 | 349.68 | 1 |
| record_by_id (after stop) | latency p99 | ms | 360.159 | 360.159 | 360.159 | 1 |
| record_by_id (before recording) | latency max | ms | 137.886 | 137.886 | 137.886 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.693 | 2.693 | 2.693 | 1 |
| record_by_id (before recording) | latency p95 | ms | 63.06 | 63.06 | 63.06 | 1 |
| record_by_id (before recording) | latency p99 | ms | 137.886 | 137.886 | 137.886 | 1 |
| record_by_id (recording) | latency max | ms | 556.092 | 556.092 | 556.092 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.554 | 2.554 | 2.554 | 1 |
| record_by_id (recording) | latency p95 | ms | 87.823 | 87.823 | 87.823 | 1 |
| record_by_id (recording) | latency p99 | ms | 147.908 | 147.908 | 147.908 | 1 |
| record_delete (recording) | latency max | ms | 612.146 | 612.146 | 612.146 | 1 |
| record_delete (recording) | latency p50 | ms | 16.279 | 16.279 | 16.279 | 1 |
| record_delete (recording) | latency p95 | ms | 402.316 | 402.316 | 402.316 | 1 |
| record_delete (recording) | latency p99 | ms | 612.146 | 612.146 | 612.146 | 1 |
| recording | cgroup_current max | bytes | 849899520 | 849899520 | 849899520 | 1 |
| recording | cgroup_current p50 | bytes | 840019968 | 840019968 | 840019968 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 646993 | 646993 | 646993 | 1 |
| recording | packets p50 | packets | 642113 | 642113 | 642113 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 478.85 | 478.85 | 478.85 | 1 |
| recording | start_delay p50 | ms | 30.94 | 30.94 | 30.94 | 1 |
| recording | start_request max | ms | 470.874 | 470.874 | 470.874 | 1 |
| recording | start_request p50 | ms | 39.18 | 39.18 | 39.18 | 1 |
| recording | stop_delay max | ms | 590.077 | 590.077 | 590.077 | 1 |
| recording | stop_delay p50 | ms | -1.125 | -1.125 | -1.125 | 1 |
| recording | stop_request max | ms | 593.321 | 593.321 | 593.321 | 1 |
| recording | stop_request p50 | ms | 5.473 | 5.473 | 5.473 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 68 | 68 | 68 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 880.068 | 880.068 | 880.068 | 1 |
| records_list (after stop) | latency p50 | ms | 475.01 | 475.01 | 475.01 | 1 |
| records_list (after stop) | latency p95 | ms | 810.989 | 810.989 | 810.989 | 1 |
| records_list (after stop) | latency p99 | ms | 880.068 | 880.068 | 880.068 | 1 |
| records_list (before recording) | latency max | ms | 555.989 | 555.989 | 555.989 | 1 |
| records_list (before recording) | latency p50 | ms | 456.882 | 456.882 | 456.882 | 1 |
| records_list (before recording) | latency p95 | ms | 490.407 | 490.407 | 490.407 | 1 |
| records_list (before recording) | latency p99 | ms | 555.989 | 555.989 | 555.989 | 1 |
| records_list (recording) | latency max | ms | 628.142 | 628.142 | 628.142 | 1 |
| records_list (recording) | latency p50 | ms | 470.266 | 470.266 | 470.266 | 1 |
| records_list (recording) | latency p95 | ms | 545.329 | 545.329 | 545.329 | 1 |
| records_list (recording) | latency p99 | ms | 580.525 | 580.525 | 580.525 | 1 |
| whole_run | cgroup_peak | bytes | 915898368 | 915898368 | 915898368 | 1 |
| whole_run | cpu_ms | ms | 274530 | 274530 | 274530 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 315432960 | 315432960 | 315432960 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
