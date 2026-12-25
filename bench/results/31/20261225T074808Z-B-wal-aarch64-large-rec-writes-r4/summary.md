# B-wal (aarch64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:48:08+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 132.511 | 132.511 | 132.511 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.639 | 6.639 | 6.639 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 14.4 | 14.4 | 14.4 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 132.511 | 132.511 | 132.511 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.766 | 2.766 | 2.766 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.431 | 1.431 | 1.431 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.327 | 2.327 | 2.327 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.766 | 2.766 | 2.766 | 1 |
| programs_by_service (recording) | latency max | ms | 6.835 | 6.835 | 6.835 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.707 | 1.707 | 1.707 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.591 | 2.591 | 2.591 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.08 | 3.08 | 3.08 | 1 |
| record_by_id (after stop) | latency max | ms | 180.478 | 180.478 | 180.478 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.822 | 6.822 | 6.822 | 1 |
| record_by_id (after stop) | latency p95 | ms | 33.555 | 33.555 | 33.555 | 1 |
| record_by_id (after stop) | latency p99 | ms | 180.478 | 180.478 | 180.478 | 1 |
| record_by_id (before recording) | latency max | ms | 5.221 | 5.221 | 5.221 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.869 | 2.869 | 2.869 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.6 | 4.6 | 4.6 | 1 |
| record_by_id (before recording) | latency p99 | ms | 5.221 | 5.221 | 5.221 | 1 |
| record_by_id (recording) | latency max | ms | 576.125 | 576.125 | 576.125 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.916 | 2.916 | 2.916 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.036 | 4.036 | 4.036 | 1 |
| record_by_id (recording) | latency p99 | ms | 12.92 | 12.92 | 12.92 | 1 |
| record_delete (recording) | latency max | ms | 124.028 | 124.028 | 124.028 | 1 |
| record_delete (recording) | latency p50 | ms | 11.355 | 11.355 | 11.355 | 1 |
| record_delete (recording) | latency p95 | ms | 72.95 | 72.95 | 72.95 | 1 |
| record_delete (recording) | latency p99 | ms | 124.028 | 124.028 | 124.028 | 1 |
| recording | cgroup_current max | bytes | 844316672 | 844316672 | 844316672 | 1 |
| recording | cgroup_current p50 | bytes | 826867712 | 826867712 | 826867712 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640893 | 640893 | 640893 | 1 |
| recording | packets p50 | packets | 639237 | 639237 | 639237 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 111.818 | 111.818 | 111.818 | 1 |
| recording | start_delay p50 | ms | 24.229 | 24.229 | 24.229 | 1 |
| recording | start_request max | ms | 137.786 | 137.786 | 137.786 | 1 |
| recording | start_request p50 | ms | 7.855 | 7.855 | 7.855 | 1 |
| recording | stop_delay max | ms | 48.899 | 48.899 | 48.899 | 1 |
| recording | stop_delay p50 | ms | -4.048 | -4.048 | -4.048 | 1 |
| recording | stop_request max | ms | 68.093 | 68.093 | 68.093 | 1 |
| recording | stop_request p50 | ms | 1.466 | 1.466 | 1.466 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 689.918 | 689.918 | 689.918 | 1 |
| records_list (after stop) | latency p50 | ms | 109.131 | 109.131 | 109.131 | 1 |
| records_list (after stop) | latency p95 | ms | 139.644 | 139.644 | 139.644 | 1 |
| records_list (after stop) | latency p99 | ms | 689.918 | 689.918 | 689.918 | 1 |
| records_list (before recording) | latency max | ms | 209.202 | 209.202 | 209.202 | 1 |
| records_list (before recording) | latency p50 | ms | 94.326 | 94.326 | 94.326 | 1 |
| records_list (before recording) | latency p95 | ms | 98.916 | 98.916 | 98.916 | 1 |
| records_list (before recording) | latency p99 | ms | 209.202 | 209.202 | 209.202 | 1 |
| records_list (recording) | latency max | ms | 532.488 | 532.488 | 532.488 | 1 |
| records_list (recording) | latency p50 | ms | 94.17 | 94.17 | 94.17 | 1 |
| records_list (recording) | latency p95 | ms | 98.435 | 98.435 | 98.435 | 1 |
| records_list (recording) | latency p99 | ms | 164.876 | 164.876 | 164.876 | 1 |
| schedule_add (after stop) | latency max | ms | 623.533 | 623.533 | 623.533 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.656 | 6.656 | 6.656 | 1 |
| schedule_add (after stop) | latency p95 | ms | 133.174 | 133.174 | 133.174 | 1 |
| schedule_add (after stop) | latency p99 | ms | 623.533 | 623.533 | 623.533 | 1 |
| schedule_add (before recording) | latency max | ms | 125.266 | 125.266 | 125.266 | 1 |
| schedule_add (before recording) | latency p50 | ms | 13.764 | 13.764 | 13.764 | 1 |
| schedule_add (before recording) | latency p95 | ms | 121.524 | 121.524 | 121.524 | 1 |
| schedule_add (before recording) | latency p99 | ms | 125.266 | 125.266 | 125.266 | 1 |
| schedule_add (recording) | latency max | ms | 587.65 | 587.65 | 587.65 | 1 |
| schedule_add (recording) | latency p50 | ms | 14.19 | 14.19 | 14.19 | 1 |
| schedule_add (recording) | latency p95 | ms | 125.605 | 125.605 | 125.605 | 1 |
| schedule_add (recording) | latency p99 | ms | 131.52 | 131.52 | 131.52 | 1 |
| whole_run | cgroup_peak | bytes | 908394496 | 908394496 | 908394496 | 1 |
| whole_run | cpu_ms | ms | 130830 | 130830 | 130830 | 1 |
| whole_run | database_file_updates | count | 25 | 25 | 25 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 322297856 | 322297856 | 322297856 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
