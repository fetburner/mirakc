# A (aarch64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T14:36:05+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 12.45 | 12.45 | 12.45 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.371 | 3.371 | 3.371 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.876 | 9.876 | 9.876 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 12.45 | 12.45 | 12.45 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.327 | 3.327 | 3.327 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.751 | 1.751 | 1.751 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.636 | 2.636 | 2.636 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.327 | 3.327 | 3.327 | 1 |
| programs_by_service (recording) | latency max | ms | 13.79 | 13.79 | 13.79 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.904 | 1.904 | 1.904 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.87 | 2.87 | 2.87 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.545 | 4.545 | 4.545 | 1 |
| record_by_id (after stop) | latency max | ms | 357.632 | 357.632 | 357.632 | 1 |
| record_by_id (after stop) | latency p50 | ms | 11.13 | 11.13 | 11.13 | 1 |
| record_by_id (after stop) | latency p95 | ms | 253.768 | 253.768 | 253.768 | 1 |
| record_by_id (after stop) | latency p99 | ms | 357.632 | 357.632 | 357.632 | 1 |
| record_by_id (before recording) | latency max | ms | 411.723 | 411.723 | 411.723 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.676 | 2.676 | 2.676 | 1 |
| record_by_id (before recording) | latency p95 | ms | 70.25 | 70.25 | 70.25 | 1 |
| record_by_id (before recording) | latency p99 | ms | 411.723 | 411.723 | 411.723 | 1 |
| record_by_id (recording) | latency max | ms | 309.564 | 309.564 | 309.564 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.688 | 2.688 | 2.688 | 1 |
| record_by_id (recording) | latency p95 | ms | 187.486 | 187.486 | 187.486 | 1 |
| record_by_id (recording) | latency p99 | ms | 298.202 | 298.202 | 298.202 | 1 |
| record_delete (recording) | latency max | ms | 422.635 | 422.635 | 422.635 | 1 |
| record_delete (recording) | latency p50 | ms | 13.511 | 13.511 | 13.511 | 1 |
| record_delete (recording) | latency p95 | ms | 332.913 | 332.913 | 332.913 | 1 |
| record_delete (recording) | latency p99 | ms | 422.635 | 422.635 | 422.635 | 1 |
| recording | cgroup_current max | bytes | 836968448 | 836968448 | 836968448 | 1 |
| recording | cgroup_current p50 | bytes | 795959296 | 795959296 | 795959296 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640718 | 640718 | 640718 | 1 |
| recording | packets p50 | packets | 639411.5 | 639411.5 | 639411.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 335.922 | 335.922 | 335.922 | 1 |
| recording | start_delay p50 | ms | 22.893 | 22.893 | 22.893 | 1 |
| recording | start_request max | ms | 333.913 | 333.913 | 333.913 | 1 |
| recording | start_request p50 | ms | 17.846 | 17.846 | 17.846 | 1 |
| recording | stop_delay max | ms | 5.031 | 5.031 | 5.031 | 1 |
| recording | stop_delay p50 | ms | -6.75 | -6.75 | -6.75 | 1 |
| recording | stop_request max | ms | 18.398 | 18.398 | 18.398 | 1 |
| recording | stop_request p50 | ms | 0.593 | 0.593 | 0.593 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 120 | 120 | 120 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 935.318 | 935.318 | 935.318 | 1 |
| records_list (after stop) | latency p50 | ms | 455.195 | 455.195 | 455.195 | 1 |
| records_list (after stop) | latency p95 | ms | 876.912 | 876.912 | 876.912 | 1 |
| records_list (after stop) | latency p99 | ms | 935.318 | 935.318 | 935.318 | 1 |
| records_list (before recording) | latency max | ms | 574.227 | 574.227 | 574.227 | 1 |
| records_list (before recording) | latency p50 | ms | 432.483 | 432.483 | 432.483 | 1 |
| records_list (before recording) | latency p95 | ms | 510.578 | 510.578 | 510.578 | 1 |
| records_list (before recording) | latency p99 | ms | 574.227 | 574.227 | 574.227 | 1 |
| records_list (recording) | latency max | ms | 774.351 | 774.351 | 774.351 | 1 |
| records_list (recording) | latency p50 | ms | 457.778 | 457.778 | 457.778 | 1 |
| records_list (recording) | latency p95 | ms | 554.365 | 554.365 | 554.365 | 1 |
| records_list (recording) | latency p99 | ms | 633.999 | 633.999 | 633.999 | 1 |
| whole_run | cgroup_peak | bytes | 882470912 | 882470912 | 882470912 | 1 |
| whole_run | cpu_ms | ms | 262820 | 262820 | 262820 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 304123904 | 304123904 | 304123904 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
