# A (aarch64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:02:02+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.04 | 10.04 | 10.04 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.624 | 3.624 | 3.624 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.807 | 9.807 | 9.807 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.04 | 10.04 | 10.04 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.3 | 3.3 | 3.3 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.948 | 1.948 | 1.948 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.032 | 3.032 | 3.032 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.3 | 3.3 | 3.3 | 1 |
| programs_by_service (recording) | latency max | ms | 6.66 | 6.66 | 6.66 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.95 | 1.95 | 1.95 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.667 | 2.667 | 2.667 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.414 | 4.414 | 4.414 | 1 |
| record_by_id (after stop) | latency max | ms | 393.031 | 393.031 | 393.031 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.614 | 8.614 | 8.614 | 1 |
| record_by_id (after stop) | latency p95 | ms | 374.361 | 374.361 | 374.361 | 1 |
| record_by_id (after stop) | latency p99 | ms | 393.031 | 393.031 | 393.031 | 1 |
| record_by_id (before recording) | latency max | ms | 358.451 | 358.451 | 358.451 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.692 | 2.692 | 2.692 | 1 |
| record_by_id (before recording) | latency p95 | ms | 254.957 | 254.957 | 254.957 | 1 |
| record_by_id (before recording) | latency p99 | ms | 358.451 | 358.451 | 358.451 | 1 |
| record_by_id (recording) | latency max | ms | 1250.316 | 1250.316 | 1250.316 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.543 | 2.543 | 2.543 | 1 |
| record_by_id (recording) | latency p95 | ms | 293.158 | 293.158 | 293.158 | 1 |
| record_by_id (recording) | latency p99 | ms | 453.525 | 453.525 | 453.525 | 1 |
| record_delete (recording) | latency max | ms | 1377.188 | 1377.188 | 1377.188 | 1 |
| record_delete (recording) | latency p50 | ms | 14.678 | 14.678 | 14.678 | 1 |
| record_delete (recording) | latency p95 | ms | 452.894 | 452.894 | 452.894 | 1 |
| record_delete (recording) | latency p99 | ms | 1377.188 | 1377.188 | 1377.188 | 1 |
| recording | cgroup_current max | bytes | 872108032 | 872108032 | 872108032 | 1 |
| recording | cgroup_current p50 | bytes | 810582016 | 810582016 | 810582016 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 646122 | 646122 | 646122 | 1 |
| recording | packets p50 | packets | 641939 | 641939 | 641939 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 1397.671 | 1397.671 | 1397.671 | 1 |
| recording | start_delay p50 | ms | 27.679 | 27.679 | 27.679 | 1 |
| recording | start_request max | ms | 1386.77 | 1386.77 | 1386.77 | 1 |
| recording | start_request p50 | ms | 53.649 | 53.649 | 53.649 | 1 |
| recording | stop_delay max | ms | 418.057 | 418.057 | 418.057 | 1 |
| recording | stop_delay p50 | ms | -2.532 | -2.532 | -2.532 | 1 |
| recording | stop_request max | ms | 426.981 | 426.981 | 426.981 | 1 |
| recording | stop_request p50 | ms | 8.186 | 8.186 | 8.186 | 1 |
| recording | truncated_bytes max | bytes | 180 | 180 | 180 | 1 |
| recording | truncated_bytes p50 | bytes | 82 | 82 | 82 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 932.259 | 932.259 | 932.259 | 1 |
| records_list (after stop) | latency p50 | ms | 492.523 | 492.523 | 492.523 | 1 |
| records_list (after stop) | latency p95 | ms | 926.98 | 926.98 | 926.98 | 1 |
| records_list (after stop) | latency p99 | ms | 932.259 | 932.259 | 932.259 | 1 |
| records_list (before recording) | latency max | ms | 558.37 | 558.37 | 558.37 | 1 |
| records_list (before recording) | latency p50 | ms | 464.86 | 464.86 | 464.86 | 1 |
| records_list (before recording) | latency p95 | ms | 536.459 | 536.459 | 536.459 | 1 |
| records_list (before recording) | latency p99 | ms | 558.37 | 558.37 | 558.37 | 1 |
| records_list (recording) | latency max | ms | 827.001 | 827.001 | 827.001 | 1 |
| records_list (recording) | latency p50 | ms | 489.357 | 489.357 | 489.357 | 1 |
| records_list (recording) | latency p95 | ms | 584.265 | 584.265 | 584.265 | 1 |
| records_list (recording) | latency p99 | ms | 629.603 | 629.603 | 629.603 | 1 |
| whole_run | cgroup_peak | bytes | 883236864 | 883236864 | 883236864 | 1 |
| whole_run | cpu_ms | ms | 269180 | 269180 | 269180 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 304640000 | 304640000 | 304640000 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
