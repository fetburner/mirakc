# A (x86_64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T08:26:11+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 204.751 | 204.751 | 204.751 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.18 | 3.18 | 3.18 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.564 | 12.564 | 12.564 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 204.751 | 204.751 | 204.751 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.784 | 2.784 | 2.784 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.66 | 1.66 | 1.66 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.702 | 2.702 | 2.702 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.784 | 2.784 | 2.784 | 1 |
| programs_by_service (recording) | latency max | ms | 14.446 | 14.446 | 14.446 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.859 | 1.859 | 1.859 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.035 | 3.035 | 3.035 | 1 |
| programs_by_service (recording) | latency p99 | ms | 11.424 | 11.424 | 11.424 | 1 |
| record_by_id (after stop) | latency max | ms | 473.409 | 473.409 | 473.409 | 1 |
| record_by_id (after stop) | latency p50 | ms | 11.143 | 11.143 | 11.143 | 1 |
| record_by_id (after stop) | latency p95 | ms | 449.593 | 449.593 | 449.593 | 1 |
| record_by_id (after stop) | latency p99 | ms | 473.409 | 473.409 | 473.409 | 1 |
| record_by_id (before recording) | latency max | ms | 536.16 | 536.16 | 536.16 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.301 | 2.301 | 2.301 | 1 |
| record_by_id (before recording) | latency p95 | ms | 488.02 | 488.02 | 488.02 | 1 |
| record_by_id (before recording) | latency p99 | ms | 536.16 | 536.16 | 536.16 | 1 |
| record_by_id (recording) | latency max | ms | 1465.46 | 1465.46 | 1465.46 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.48 | 2.48 | 2.48 | 1 |
| record_by_id (recording) | latency p95 | ms | 208.323 | 208.323 | 208.323 | 1 |
| record_by_id (recording) | latency p99 | ms | 591.089 | 591.089 | 591.089 | 1 |
| record_delete (recording) | latency max | ms | 804.101 | 804.101 | 804.101 | 1 |
| record_delete (recording) | latency p50 | ms | 21.787 | 21.787 | 21.787 | 1 |
| record_delete (recording) | latency p95 | ms | 533.048 | 533.048 | 533.048 | 1 |
| record_delete (recording) | latency p99 | ms | 804.101 | 804.101 | 804.101 | 1 |
| recording | cgroup_current max | bytes | 830935040 | 830935040 | 830935040 | 1 |
| recording | cgroup_current p50 | bytes | 830009344 | 830009344 | 830009344 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644030 | 644030 | 644030 | 1 |
| recording | packets p50 | packets | 639760 | 639760 | 639760 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 465.723 | 465.723 | 465.723 | 1 |
| recording | start_delay p50 | ms | 30.547 | 30.547 | 30.547 | 1 |
| recording | start_request max | ms | 548.399 | 548.399 | 548.399 | 1 |
| recording | start_request p50 | ms | 18.063 | 18.063 | 18.063 | 1 |
| recording | stop_delay max | ms | 477.42 | 477.42 | 477.42 | 1 |
| recording | stop_delay p50 | ms | 3.211 | 3.211 | 3.211 | 1 |
| recording | stop_request max | ms | 481.957 | 481.957 | 481.957 | 1 |
| recording | stop_request p50 | ms | 19.001 | 19.001 | 19.001 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 66 | 66 | 66 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1054.021 | 1054.021 | 1054.021 | 1 |
| records_list (after stop) | latency p50 | ms | 596.236 | 596.236 | 596.236 | 1 |
| records_list (after stop) | latency p95 | ms | 1030.88 | 1030.88 | 1030.88 | 1 |
| records_list (after stop) | latency p99 | ms | 1054.021 | 1054.021 | 1054.021 | 1 |
| records_list (before recording) | latency max | ms | 739.541 | 739.541 | 739.541 | 1 |
| records_list (before recording) | latency p50 | ms | 561.944 | 561.944 | 561.944 | 1 |
| records_list (before recording) | latency p95 | ms | 637.822 | 637.822 | 637.822 | 1 |
| records_list (before recording) | latency p99 | ms | 739.541 | 739.541 | 739.541 | 1 |
| records_list (recording) | latency max | ms | 1822.735 | 1822.735 | 1822.735 | 1 |
| records_list (recording) | latency p50 | ms | 577.866 | 577.866 | 577.866 | 1 |
| records_list (recording) | latency p95 | ms | 660.633 | 660.633 | 660.633 | 1 |
| records_list (recording) | latency p99 | ms | 727.717 | 727.717 | 727.717 | 1 |
| schedule_add (after stop) | latency max | ms | 1125.148 | 1125.148 | 1125.148 | 1 |
| schedule_add (after stop) | latency p50 | ms | 359.132 | 359.132 | 359.132 | 1 |
| schedule_add (after stop) | latency p95 | ms | 608.265 | 608.265 | 608.265 | 1 |
| schedule_add (after stop) | latency p99 | ms | 1125.148 | 1125.148 | 1125.148 | 1 |
| schedule_add (before recording) | latency max | ms | 609.672 | 609.672 | 609.672 | 1 |
| schedule_add (before recording) | latency p50 | ms | 327.077 | 327.077 | 327.077 | 1 |
| schedule_add (before recording) | latency p95 | ms | 426.461 | 426.461 | 426.461 | 1 |
| schedule_add (before recording) | latency p99 | ms | 609.672 | 609.672 | 609.672 | 1 |
| schedule_add (recording) | latency max | ms | 1892.035 | 1892.035 | 1892.035 | 1 |
| schedule_add (recording) | latency p50 | ms | 364.569 | 364.569 | 364.569 | 1 |
| schedule_add (recording) | latency p95 | ms | 459.642 | 459.642 | 459.642 | 1 |
| schedule_add (recording) | latency p99 | ms | 799.649 | 799.649 | 799.649 | 1 |
| whole_run | cgroup_peak | bytes | 886550528 | 886550528 | 886550528 | 1 |
| whole_run | cpu_ms | ms | 282460 | 282460 | 282460 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 38 | 38 | 38 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 317132800 | 317132800 | 317132800 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
