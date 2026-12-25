# B-delete (x86_64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:06:20+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 6.328 | 6.328 | 6.328 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.873 | 2.873 | 2.873 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 6.025 | 6.025 | 6.025 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 6.328 | 6.328 | 6.328 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.18 | 2.18 | 2.18 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.23 | 1.23 | 1.23 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.943 | 1.943 | 1.943 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.18 | 2.18 | 2.18 | 1 |
| programs_by_service (recording) | latency max | ms | 139.717 | 139.717 | 139.717 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.466 | 1.466 | 1.466 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.006 | 2.006 | 2.006 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.572 | 2.572 | 2.572 | 1 |
| record_by_id (after stop) | latency max | ms | 211.642 | 211.642 | 211.642 | 1 |
| record_by_id (after stop) | latency p50 | ms | 9.05 | 9.05 | 9.05 | 1 |
| record_by_id (after stop) | latency p95 | ms | 161.557 | 161.557 | 161.557 | 1 |
| record_by_id (after stop) | latency p99 | ms | 211.642 | 211.642 | 211.642 | 1 |
| record_by_id (before recording) | latency max | ms | 58.201 | 58.201 | 58.201 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.723 | 2.723 | 2.723 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.116 | 5.116 | 5.116 | 1 |
| record_by_id (before recording) | latency p99 | ms | 58.201 | 58.201 | 58.201 | 1 |
| record_by_id (recording) | latency max | ms | 476.988 | 476.988 | 476.988 | 1 |
| record_by_id (recording) | latency p50 | ms | 5.099 | 5.099 | 5.099 | 1 |
| record_by_id (recording) | latency p95 | ms | 9.105 | 9.105 | 9.105 | 1 |
| record_by_id (recording) | latency p99 | ms | 94.853 | 94.853 | 94.853 | 1 |
| record_delete (recording) | latency max | ms | 267.827 | 267.827 | 267.827 | 1 |
| record_delete (recording) | latency p50 | ms | 12.572 | 12.572 | 12.572 | 1 |
| record_delete (recording) | latency p95 | ms | 140.76 | 140.76 | 140.76 | 1 |
| record_delete (recording) | latency p99 | ms | 267.827 | 267.827 | 267.827 | 1 |
| recording | cgroup_current max | bytes | 836386816 | 836386816 | 836386816 | 1 |
| recording | cgroup_current p50 | bytes | 813113344 | 813113344 | 813113344 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644553 | 644553 | 644553 | 1 |
| recording | packets p50 | packets | 638365.5 | 638365.5 | 638365.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 497.226 | 497.226 | 497.226 | 1 |
| recording | start_delay p50 | ms | 30.678 | 30.678 | 30.678 | 1 |
| recording | start_request max | ms | 477.912 | 477.912 | 477.912 | 1 |
| recording | start_request p50 | ms | 9.785 | 9.785 | 9.785 | 1 |
| recording | stop_delay max | ms | 0.995 | 0.995 | 0.995 | 1 |
| recording | stop_delay p50 | ms | -5.432 | -5.432 | -5.432 | 1 |
| recording | stop_request max | ms | 5.115 | 5.115 | 5.115 | 1 |
| recording | stop_request p50 | ms | 0.413 | 0.413 | 0.413 | 1 |
| recording | truncated_bytes max | bytes | 176 | 176 | 176 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 295.257 | 295.257 | 295.257 | 1 |
| records_list (after stop) | latency p50 | ms | 105.156 | 105.156 | 105.156 | 1 |
| records_list (after stop) | latency p95 | ms | 276.583 | 276.583 | 276.583 | 1 |
| records_list (after stop) | latency p99 | ms | 295.257 | 295.257 | 295.257 | 1 |
| records_list (before recording) | latency max | ms | 127.931 | 127.931 | 127.931 | 1 |
| records_list (before recording) | latency p50 | ms | 89.541 | 89.541 | 89.541 | 1 |
| records_list (before recording) | latency p95 | ms | 94.363 | 94.363 | 94.363 | 1 |
| records_list (before recording) | latency p99 | ms | 123.74 | 123.74 | 123.74 | 1 |
| records_list (recording) | latency max | ms | 394.637 | 394.637 | 394.637 | 1 |
| records_list (recording) | latency p50 | ms | 87.083 | 87.083 | 87.083 | 1 |
| records_list (recording) | latency p95 | ms | 94.475 | 94.475 | 94.475 | 1 |
| records_list (recording) | latency p99 | ms | 180.111 | 180.111 | 180.111 | 1 |
| schedule_add (after stop) | latency max | ms | 320.606 | 320.606 | 320.606 | 1 |
| schedule_add (after stop) | latency p50 | ms | 13.07 | 13.07 | 13.07 | 1 |
| schedule_add (after stop) | latency p95 | ms | 211.35 | 211.35 | 211.35 | 1 |
| schedule_add (after stop) | latency p99 | ms | 320.606 | 320.606 | 320.606 | 1 |
| schedule_add (before recording) | latency max | ms | 158.274 | 158.274 | 158.274 | 1 |
| schedule_add (before recording) | latency p50 | ms | 11.964 | 11.964 | 11.964 | 1 |
| schedule_add (before recording) | latency p95 | ms | 14.833 | 14.833 | 14.833 | 1 |
| schedule_add (before recording) | latency p99 | ms | 158.274 | 158.274 | 158.274 | 1 |
| schedule_add (recording) | latency max | ms | 361.021 | 361.021 | 361.021 | 1 |
| schedule_add (recording) | latency p50 | ms | 12.261 | 12.261 | 12.261 | 1 |
| schedule_add (recording) | latency p95 | ms | 18.883 | 18.883 | 18.883 | 1 |
| schedule_add (recording) | latency p99 | ms | 173.005 | 173.005 | 173.005 | 1 |
| whole_run | cgroup_peak | bytes | 871931904 | 871931904 | 871931904 | 1 |
| whole_run | cpu_ms | ms | 128700 | 128700 | 128700 | 1 |
| whole_run | database_file_updates | count | 1308 | 1308 | 1308 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 329007104 | 329007104 | 329007104 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
