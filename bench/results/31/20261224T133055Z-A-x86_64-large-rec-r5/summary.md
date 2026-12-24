# A (x86_64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T13:30:55+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 18.837 | 18.837 | 18.837 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.061 | 7.061 | 7.061 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.663 | 13.663 | 13.663 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 18.837 | 18.837 | 18.837 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.515 | 3.515 | 3.515 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.876 | 1.876 | 1.876 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.775 | 2.775 | 2.775 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.515 | 3.515 | 3.515 | 1 |
| programs_by_service (recording) | latency max | ms | 10.497 | 10.497 | 10.497 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.981 | 1.981 | 1.981 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.285 | 3.285 | 3.285 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.48 | 4.48 | 4.48 | 1 |
| record_by_id (after stop) | latency max | ms | 430.507 | 430.507 | 430.507 | 1 |
| record_by_id (after stop) | latency p50 | ms | 11.167 | 11.167 | 11.167 | 1 |
| record_by_id (after stop) | latency p95 | ms | 388.345 | 388.345 | 388.345 | 1 |
| record_by_id (after stop) | latency p99 | ms | 430.507 | 430.507 | 430.507 | 1 |
| record_by_id (before recording) | latency max | ms | 39.378 | 39.378 | 39.378 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.594 | 3.594 | 3.594 | 1 |
| record_by_id (before recording) | latency p95 | ms | 9.772 | 9.772 | 9.772 | 1 |
| record_by_id (before recording) | latency p99 | ms | 39.378 | 39.378 | 39.378 | 1 |
| record_by_id (recording) | latency max | ms | 112.86 | 112.86 | 112.86 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.615 | 3.615 | 3.615 | 1 |
| record_by_id (recording) | latency p95 | ms | 9.421 | 9.421 | 9.421 | 1 |
| record_by_id (recording) | latency p99 | ms | 42.153 | 42.153 | 42.153 | 1 |
| record_delete (recording) | latency max | ms | 586.71 | 586.71 | 586.71 | 1 |
| record_delete (recording) | latency p50 | ms | 24.848 | 24.848 | 24.848 | 1 |
| record_delete (recording) | latency p95 | ms | 487.876 | 487.876 | 487.876 | 1 |
| record_delete (recording) | latency p99 | ms | 586.71 | 586.71 | 586.71 | 1 |
| recording | cgroup_current max | bytes | 839360512 | 839360512 | 839360512 | 1 |
| recording | cgroup_current p50 | bytes | 827699200 | 827699200 | 827699200 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 643682 | 643682 | 643682 | 1 |
| recording | packets p50 | packets | 640370 | 640370 | 640370 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 518.56 | 518.56 | 518.56 | 1 |
| recording | start_delay p50 | ms | 39.666 | 39.666 | 39.666 | 1 |
| recording | start_request max | ms | 495.699 | 495.699 | 495.699 | 1 |
| recording | start_request p50 | ms | 16.575 | 16.575 | 16.575 | 1 |
| recording | stop_delay max | ms | 481.743 | 481.743 | 481.743 | 1 |
| recording | stop_delay p50 | ms | -2.763 | -2.763 | -2.763 | 1 |
| recording | stop_request max | ms | 491.299 | 491.299 | 491.299 | 1 |
| recording | stop_request p50 | ms | 1.408 | 1.408 | 1.408 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 90 | 90 | 90 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1228.955 | 1228.955 | 1228.955 | 1 |
| records_list (after stop) | latency p50 | ms | 690.172 | 690.172 | 690.172 | 1 |
| records_list (after stop) | latency p95 | ms | 1125.248 | 1125.248 | 1125.248 | 1 |
| records_list (after stop) | latency p99 | ms | 1228.955 | 1228.955 | 1228.955 | 1 |
| records_list (before recording) | latency max | ms | 737.978 | 737.978 | 737.978 | 1 |
| records_list (before recording) | latency p50 | ms | 592.416 | 592.416 | 592.416 | 1 |
| records_list (before recording) | latency p95 | ms | 734.262 | 734.262 | 734.262 | 1 |
| records_list (before recording) | latency p99 | ms | 737.978 | 737.978 | 737.978 | 1 |
| records_list (recording) | latency max | ms | 788.391 | 788.391 | 788.391 | 1 |
| records_list (recording) | latency p50 | ms | 622.592 | 622.592 | 622.592 | 1 |
| records_list (recording) | latency p95 | ms | 753.594 | 753.594 | 753.594 | 1 |
| records_list (recording) | latency p99 | ms | 778.855 | 778.855 | 778.855 | 1 |
| whole_run | cgroup_peak | bytes | 902504448 | 902504448 | 902504448 | 1 |
| whole_run | cpu_ms | ms | 309220 | 309220 | 309220 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 38 | 38 | 38 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 321019904 | 321019904 | 321019904 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
