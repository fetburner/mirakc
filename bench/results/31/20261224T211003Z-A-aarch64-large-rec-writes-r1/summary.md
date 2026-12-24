# A (aarch64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T21:10:03+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 9.851 | 9.851 | 9.851 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.213 | 6.213 | 6.213 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.702 | 7.702 | 7.702 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 9.851 | 9.851 | 9.851 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.605 | 3.605 | 3.605 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.616 | 1.616 | 1.616 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.817 | 2.817 | 2.817 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.605 | 3.605 | 3.605 | 1 |
| programs_by_service (recording) | latency max | ms | 95.539 | 95.539 | 95.539 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.868 | 1.868 | 1.868 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.443 | 2.443 | 2.443 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.874 | 2.874 | 2.874 | 1 |
| record_by_id (after stop) | latency max | ms | 393.108 | 393.108 | 393.108 | 1 |
| record_by_id (after stop) | latency p50 | ms | 11.558 | 11.558 | 11.558 | 1 |
| record_by_id (after stop) | latency p95 | ms | 383.035 | 383.035 | 383.035 | 1 |
| record_by_id (after stop) | latency p99 | ms | 393.108 | 393.108 | 393.108 | 1 |
| record_by_id (before recording) | latency max | ms | 259.721 | 259.721 | 259.721 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.464 | 2.464 | 2.464 | 1 |
| record_by_id (before recording) | latency p95 | ms | 171.798 | 171.798 | 171.798 | 1 |
| record_by_id (before recording) | latency p99 | ms | 259.721 | 259.721 | 259.721 | 1 |
| record_by_id (recording) | latency max | ms | 428.586 | 428.586 | 428.586 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.557 | 2.557 | 2.557 | 1 |
| record_by_id (recording) | latency p95 | ms | 254.969 | 254.969 | 254.969 | 1 |
| record_by_id (recording) | latency p99 | ms | 304.92 | 304.92 | 304.92 | 1 |
| record_delete (recording) | latency max | ms | 427.916 | 427.916 | 427.916 | 1 |
| record_delete (recording) | latency p50 | ms | 13.724 | 13.724 | 13.724 | 1 |
| record_delete (recording) | latency p95 | ms | 363.172 | 363.172 | 363.172 | 1 |
| record_delete (recording) | latency p99 | ms | 427.916 | 427.916 | 427.916 | 1 |
| recording | cgroup_current max | bytes | 843100160 | 843100160 | 843100160 | 1 |
| recording | cgroup_current p50 | bytes | 829673472 | 829673472 | 829673472 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 646122 | 646122 | 646122 | 1 |
| recording | packets p50 | packets | 639847 | 639847 | 639847 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 439.215 | 439.215 | 439.215 | 1 |
| recording | start_delay p50 | ms | 25.963 | 25.963 | 25.963 | 1 |
| recording | start_request max | ms | 427.962 | 427.962 | 427.962 | 1 |
| recording | start_request p50 | ms | 20.776 | 20.776 | 20.776 | 1 |
| recording | stop_delay max | ms | 203.96 | 203.96 | 203.96 | 1 |
| recording | stop_delay p50 | ms | -3.964 | -3.964 | -3.964 | 1 |
| recording | stop_request max | ms | 221.501 | 221.501 | 221.501 | 1 |
| recording | stop_request p50 | ms | 7.59 | 7.59 | 7.59 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 120 | 120 | 120 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 977.039 | 977.039 | 977.039 | 1 |
| records_list (after stop) | latency p50 | ms | 471.217 | 471.217 | 471.217 | 1 |
| records_list (after stop) | latency p95 | ms | 880.238 | 880.238 | 880.238 | 1 |
| records_list (after stop) | latency p99 | ms | 977.039 | 977.039 | 977.039 | 1 |
| records_list (before recording) | latency max | ms | 697.766 | 697.766 | 697.766 | 1 |
| records_list (before recording) | latency p50 | ms | 437.266 | 437.266 | 437.266 | 1 |
| records_list (before recording) | latency p95 | ms | 507.923 | 507.923 | 507.923 | 1 |
| records_list (before recording) | latency p99 | ms | 697.766 | 697.766 | 697.766 | 1 |
| records_list (recording) | latency max | ms | 827.099 | 827.099 | 827.099 | 1 |
| records_list (recording) | latency p50 | ms | 460.711 | 460.711 | 460.711 | 1 |
| records_list (recording) | latency p95 | ms | 547.539 | 547.539 | 547.539 | 1 |
| records_list (recording) | latency p99 | ms | 590.64 | 590.64 | 590.64 | 1 |
| schedule_add (after stop) | latency max | ms | 845.55 | 845.55 | 845.55 | 1 |
| schedule_add (after stop) | latency p50 | ms | 274.482 | 274.482 | 274.482 | 1 |
| schedule_add (after stop) | latency p95 | ms | 585.1 | 585.1 | 585.1 | 1 |
| schedule_add (after stop) | latency p99 | ms | 845.55 | 845.55 | 845.55 | 1 |
| schedule_add (before recording) | latency max | ms | 623.208 | 623.208 | 623.208 | 1 |
| schedule_add (before recording) | latency p50 | ms | 205.353 | 205.353 | 205.353 | 1 |
| schedule_add (before recording) | latency p95 | ms | 259.009 | 259.009 | 259.009 | 1 |
| schedule_add (before recording) | latency p99 | ms | 623.208 | 623.208 | 623.208 | 1 |
| schedule_add (recording) | latency max | ms | 756.445 | 756.445 | 756.445 | 1 |
| schedule_add (recording) | latency p50 | ms | 253.91 | 253.91 | 253.91 | 1 |
| schedule_add (recording) | latency p95 | ms | 333.856 | 333.856 | 333.856 | 1 |
| schedule_add (recording) | latency p99 | ms | 672.725 | 672.725 | 672.725 | 1 |
| whole_run | cgroup_peak | bytes | 899735552 | 899735552 | 899735552 | 1 |
| whole_run | cpu_ms | ms | 268030 | 268030 | 268030 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 329093120 | 329093120 | 329093120 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
