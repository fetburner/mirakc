# A-prime (aarch64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T16:00:13+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 130.421 | 130.421 | 130.421 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.263 | 6.263 | 6.263 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.867 | 10.867 | 10.867 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 130.421 | 130.421 | 130.421 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.329 | 5.329 | 5.329 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.281 | 1.281 | 1.281 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.267 | 3.267 | 3.267 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.329 | 5.329 | 5.329 | 1 |
| programs_by_service (recording) | latency max | ms | 6.719 | 6.719 | 6.719 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.574 | 1.574 | 1.574 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.751 | 2.751 | 2.751 | 1 |
| programs_by_service (recording) | latency p99 | ms | 5.787 | 5.787 | 5.787 | 1 |
| record_by_id (after stop) | latency max | ms | 360.053 | 360.053 | 360.053 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.506 | 8.506 | 8.506 | 1 |
| record_by_id (after stop) | latency p95 | ms | 19.227 | 19.227 | 19.227 | 1 |
| record_by_id (after stop) | latency p99 | ms | 360.053 | 360.053 | 360.053 | 1 |
| record_by_id (before recording) | latency max | ms | 175.523 | 175.523 | 175.523 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.641 | 2.641 | 2.641 | 1 |
| record_by_id (before recording) | latency p95 | ms | 8.875 | 8.875 | 8.875 | 1 |
| record_by_id (before recording) | latency p99 | ms | 175.523 | 175.523 | 175.523 | 1 |
| record_by_id (recording) | latency max | ms | 781.654 | 781.654 | 781.654 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.639 | 2.639 | 2.639 | 1 |
| record_by_id (recording) | latency p95 | ms | 8.938 | 8.938 | 8.938 | 1 |
| record_by_id (recording) | latency p99 | ms | 191.326 | 191.326 | 191.326 | 1 |
| record_delete (recording) | latency max | ms | 556.868 | 556.868 | 556.868 | 1 |
| record_delete (recording) | latency p50 | ms | 13.588 | 13.588 | 13.588 | 1 |
| record_delete (recording) | latency p95 | ms | 180.071 | 180.071 | 180.071 | 1 |
| record_delete (recording) | latency p99 | ms | 556.868 | 556.868 | 556.868 | 1 |
| recording | cgroup_current max | bytes | 1184399360 | 1184399360 | 1184399360 | 1 |
| recording | cgroup_current p50 | bytes | 1052962816 | 1052962816 | 1052962816 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642287 | 642287 | 642287 | 1 |
| recording | packets p50 | packets | 639672.5 | 639672.5 | 639672.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 576.8 | 576.8 | 576.8 | 1 |
| recording | start_delay p50 | ms | 29.487 | 29.487 | 29.487 | 1 |
| recording | start_request max | ms | 565.546 | 565.546 | 565.546 | 1 |
| recording | start_request p50 | ms | 26.971 | 26.971 | 26.971 | 1 |
| recording | stop_delay max | ms | 75.479 | 75.479 | 75.479 | 1 |
| recording | stop_delay p50 | ms | -5.26 | -5.26 | -5.26 | 1 |
| recording | stop_request max | ms | 94.45 | 94.45 | 94.45 | 1 |
| recording | stop_request p50 | ms | 0.483 | 0.483 | 0.483 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 126 | 126 | 126 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 265.784 | 265.784 | 265.784 | 1 |
| records_list (after stop) | latency p50 | ms | 169.487 | 169.487 | 169.487 | 1 |
| records_list (after stop) | latency p95 | ms | 230.795 | 230.795 | 230.795 | 1 |
| records_list (after stop) | latency p99 | ms | 265.784 | 265.784 | 265.784 | 1 |
| records_list (before recording) | latency max | ms | 282.473 | 282.473 | 282.473 | 1 |
| records_list (before recording) | latency p50 | ms | 152.153 | 152.153 | 152.153 | 1 |
| records_list (before recording) | latency p95 | ms | 167.59 | 167.59 | 167.59 | 1 |
| records_list (before recording) | latency p99 | ms | 282.473 | 282.473 | 282.473 | 1 |
| records_list (recording) | latency max | ms | 806.642 | 806.642 | 806.642 | 1 |
| records_list (recording) | latency p50 | ms | 152.863 | 152.863 | 152.863 | 1 |
| records_list (recording) | latency p95 | ms | 159.856 | 159.856 | 159.856 | 1 |
| records_list (recording) | latency p99 | ms | 294.913 | 294.913 | 294.913 | 1 |
| schedule_add (after stop) | latency max | ms | 523.891 | 523.891 | 523.891 | 1 |
| schedule_add (after stop) | latency p50 | ms | 10.179 | 10.179 | 10.179 | 1 |
| schedule_add (after stop) | latency p95 | ms | 143.215 | 143.215 | 143.215 | 1 |
| schedule_add (after stop) | latency p99 | ms | 523.891 | 523.891 | 523.891 | 1 |
| schedule_add (before recording) | latency max | ms | 186.382 | 186.382 | 186.382 | 1 |
| schedule_add (before recording) | latency p50 | ms | 16.271 | 16.271 | 16.271 | 1 |
| schedule_add (before recording) | latency p95 | ms | 27.332 | 27.332 | 27.332 | 1 |
| schedule_add (before recording) | latency p99 | ms | 146.534 | 146.534 | 146.534 | 1 |
| schedule_add (recording) | latency max | ms | 781.283 | 781.283 | 781.283 | 1 |
| schedule_add (recording) | latency p50 | ms | 16.609 | 16.609 | 16.609 | 1 |
| schedule_add (recording) | latency p95 | ms | 36.375 | 36.375 | 36.375 | 1 |
| schedule_add (recording) | latency p99 | ms | 256.709 | 256.709 | 256.709 | 1 |
| whole_run | cgroup_peak | bytes | 1217146880 | 1217146880 | 1217146880 | 1 |
| whole_run | cpu_ms | ms | 182080 | 182080 | 182080 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 652619776 | 652619776 | 652619776 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
