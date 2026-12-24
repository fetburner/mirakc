# A (x86_64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T14:19:53+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 14.153 | 14.153 | 14.153 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.568 | 2.568 | 2.568 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.107 | 5.107 | 5.107 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 14.153 | 14.153 | 14.153 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.22 | 4.22 | 4.22 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.427 | 1.427 | 1.427 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.112 | 2.112 | 2.112 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.22 | 4.22 | 4.22 | 1 |
| programs_by_service (recording) | latency max | ms | 10.774 | 10.774 | 10.774 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.295 | 1.295 | 1.295 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.797 | 1.797 | 1.797 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.848 | 2.848 | 2.848 | 1 |
| record_by_id (after stop) | latency max | ms | 184.667 | 184.667 | 184.667 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.183 | 5.183 | 5.183 | 1 |
| record_by_id (after stop) | latency p95 | ms | 163.535 | 163.535 | 163.535 | 1 |
| record_by_id (after stop) | latency p99 | ms | 184.667 | 184.667 | 184.667 | 1 |
| record_by_id (before recording) | latency max | ms | 6.96 | 6.96 | 6.96 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.344 | 1.344 | 1.344 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.961 | 2.961 | 2.961 | 1 |
| record_by_id (before recording) | latency p99 | ms | 6.96 | 6.96 | 6.96 | 1 |
| record_by_id (recording) | latency max | ms | 572.767 | 572.767 | 572.767 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.222 | 1.222 | 1.222 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.172 | 3.172 | 3.172 | 1 |
| record_by_id (recording) | latency p99 | ms | 25.679 | 25.679 | 25.679 | 1 |
| record_delete (recording) | latency max | ms | 383.947 | 383.947 | 383.947 | 1 |
| record_delete (recording) | latency p50 | ms | 9.821 | 9.821 | 9.821 | 1 |
| record_delete (recording) | latency p95 | ms | 302.315 | 302.315 | 302.315 | 1 |
| record_delete (recording) | latency p99 | ms | 383.947 | 383.947 | 383.947 | 1 |
| recording | cgroup_current max | bytes | 823623680 | 823623680 | 823623680 | 1 |
| recording | cgroup_current p50 | bytes | 810258432 | 810258432 | 810258432 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644727 | 644727 | 644727 | 1 |
| recording | packets p50 | packets | 640196 | 640196 | 640196 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 366.369 | 366.369 | 366.369 | 1 |
| recording | start_delay p50 | ms | 30.298 | 30.298 | 30.298 | 1 |
| recording | start_request max | ms | 353.999 | 353.999 | 353.999 | 1 |
| recording | start_request p50 | ms | 12.058 | 12.058 | 12.058 | 1 |
| recording | stop_delay max | ms | 203.725 | 203.725 | 203.725 | 1 |
| recording | stop_delay p50 | ms | 0.038 | 0.038 | 0.038 | 1 |
| recording | stop_request max | ms | 221.027 | 221.027 | 221.027 | 1 |
| recording | stop_request p50 | ms | 4.146 | 4.146 | 4.146 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 146 | 146 | 146 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 705.374 | 705.374 | 705.374 | 1 |
| records_list (after stop) | latency p50 | ms | 285.34 | 285.34 | 285.34 | 1 |
| records_list (after stop) | latency p95 | ms | 626.426 | 626.426 | 626.426 | 1 |
| records_list (after stop) | latency p99 | ms | 705.374 | 705.374 | 705.374 | 1 |
| records_list (before recording) | latency max | ms | 392.819 | 392.819 | 392.819 | 1 |
| records_list (before recording) | latency p50 | ms | 350.352 | 350.352 | 350.352 | 1 |
| records_list (before recording) | latency p95 | ms | 375.839 | 375.839 | 375.839 | 1 |
| records_list (before recording) | latency p99 | ms | 392.819 | 392.819 | 392.819 | 1 |
| records_list (recording) | latency max | ms | 435.213 | 435.213 | 435.213 | 1 |
| records_list (recording) | latency p50 | ms | 348.952 | 348.952 | 348.952 | 1 |
| records_list (recording) | latency p95 | ms | 375.453 | 375.453 | 375.453 | 1 |
| records_list (recording) | latency p99 | ms | 404.312 | 404.312 | 404.312 | 1 |
| schedule_add (after stop) | latency max | ms | 490.18 | 490.18 | 490.18 | 1 |
| schedule_add (after stop) | latency p50 | ms | 59.245 | 59.245 | 59.245 | 1 |
| schedule_add (after stop) | latency p95 | ms | 252.536 | 252.536 | 252.536 | 1 |
| schedule_add (after stop) | latency p99 | ms | 490.18 | 490.18 | 490.18 | 1 |
| schedule_add (before recording) | latency max | ms | 336.396 | 336.396 | 336.396 | 1 |
| schedule_add (before recording) | latency p50 | ms | 120.515 | 120.515 | 120.515 | 1 |
| schedule_add (before recording) | latency p95 | ms | 214.633 | 214.633 | 214.633 | 1 |
| schedule_add (before recording) | latency p99 | ms | 320.512 | 320.512 | 320.512 | 1 |
| schedule_add (recording) | latency max | ms | 734.692 | 734.692 | 734.692 | 1 |
| schedule_add (recording) | latency p50 | ms | 120.619 | 120.619 | 120.619 | 1 |
| schedule_add (recording) | latency p95 | ms | 180.476 | 180.476 | 180.476 | 1 |
| schedule_add (recording) | latency p99 | ms | 319.353 | 319.353 | 319.353 | 1 |
| whole_run | cgroup_peak | bytes | 878125056 | 878125056 | 878125056 | 1 |
| whole_run | cpu_ms | ms | 285220 | 285220 | 285220 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 299339776 | 299339776 | 299339776 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
