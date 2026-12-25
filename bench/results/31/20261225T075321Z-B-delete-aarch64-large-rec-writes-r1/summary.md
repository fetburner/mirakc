# B-delete (aarch64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:53:21+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.82 | 4.82 | 4.82 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.273 | 2.273 | 2.273 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.411 | 4.411 | 4.411 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.82 | 4.82 | 4.82 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.546 | 1.546 | 1.546 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.844 | 0.844 | 0.844 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.101 | 1.101 | 1.101 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.26 | 1.26 | 1.26 | 1 |
| programs_by_service (recording) | latency max | ms | 3.047 | 3.047 | 3.047 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.015 | 1.015 | 1.015 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.375 | 1.375 | 1.375 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.666 | 1.666 | 1.666 | 1 |
| record_by_id (after stop) | latency max | ms | 10.653 | 10.653 | 10.653 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.729 | 4.729 | 4.729 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.242 | 7.242 | 7.242 | 1 |
| record_by_id (after stop) | latency p99 | ms | 10.653 | 10.653 | 10.653 | 1 |
| record_by_id (before recording) | latency max | ms | 5.288 | 5.288 | 5.288 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.719 | 1.719 | 1.719 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.549 | 3.549 | 3.549 | 1 |
| record_by_id (before recording) | latency p99 | ms | 5.003 | 5.003 | 5.003 | 1 |
| record_by_id (recording) | latency max | ms | 246.082 | 246.082 | 246.082 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.863 | 1.863 | 1.863 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.544 | 3.544 | 3.544 | 1 |
| record_by_id (recording) | latency p99 | ms | 66.524 | 66.524 | 66.524 | 1 |
| record_delete (recording) | latency max | ms | 94.577 | 94.577 | 94.577 | 1 |
| record_delete (recording) | latency p50 | ms | 10.64 | 10.64 | 10.64 | 1 |
| record_delete (recording) | latency p95 | ms | 60.039 | 60.039 | 60.039 | 1 |
| record_delete (recording) | latency p99 | ms | 94.577 | 94.577 | 94.577 | 1 |
| recording | cgroup_current max | bytes | 845627392 | 845627392 | 845627392 | 1 |
| recording | cgroup_current p50 | bytes | 844275712 | 844275712 | 844275712 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 88.233 | 88.233 | 88.233 | 1 |
| recording | start_delay p50 | ms | 16.709 | 16.709 | 16.709 | 1 |
| recording | start_request max | ms | 100.436 | 100.436 | 100.436 | 1 |
| recording | start_request p50 | ms | 6.214 | 6.214 | 6.214 | 1 |
| recording | stop_delay max | ms | 3.467 | 3.467 | 3.467 | 1 |
| recording | stop_delay p50 | ms | -6.21 | -6.21 | -6.21 | 1 |
| recording | stop_request max | ms | 9.021 | 9.021 | 9.021 | 1 |
| recording | stop_request p50 | ms | 0.555 | 0.555 | 0.555 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 56 | 56 | 56 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 169.353 | 169.353 | 169.353 | 1 |
| records_list (after stop) | latency p50 | ms | 87.79 | 87.79 | 87.79 | 1 |
| records_list (after stop) | latency p95 | ms | 140.904 | 140.904 | 140.904 | 1 |
| records_list (after stop) | latency p99 | ms | 169.353 | 169.353 | 169.353 | 1 |
| records_list (before recording) | latency max | ms | 205.744 | 205.744 | 205.744 | 1 |
| records_list (before recording) | latency p50 | ms | 79.991 | 79.991 | 79.991 | 1 |
| records_list (before recording) | latency p95 | ms | 83.611 | 83.611 | 83.611 | 1 |
| records_list (before recording) | latency p99 | ms | 149.161 | 149.161 | 149.161 | 1 |
| records_list (recording) | latency max | ms | 223.776 | 223.776 | 223.776 | 1 |
| records_list (recording) | latency p50 | ms | 80.685 | 80.685 | 80.685 | 1 |
| records_list (recording) | latency p95 | ms | 83.942 | 83.942 | 83.942 | 1 |
| records_list (recording) | latency p99 | ms | 146.166 | 146.166 | 146.166 | 1 |
| schedule_add (after stop) | latency max | ms | 44.027 | 44.027 | 44.027 | 1 |
| schedule_add (after stop) | latency p50 | ms | 11.112 | 11.112 | 11.112 | 1 |
| schedule_add (after stop) | latency p95 | ms | 26.862 | 26.862 | 26.862 | 1 |
| schedule_add (after stop) | latency p99 | ms | 44.027 | 44.027 | 44.027 | 1 |
| schedule_add (before recording) | latency max | ms | 89.095 | 89.095 | 89.095 | 1 |
| schedule_add (before recording) | latency p50 | ms | 10.048 | 10.048 | 10.048 | 1 |
| schedule_add (before recording) | latency p95 | ms | 12.517 | 12.517 | 12.517 | 1 |
| schedule_add (before recording) | latency p99 | ms | 84.407 | 84.407 | 84.407 | 1 |
| schedule_add (recording) | latency max | ms | 249.45 | 249.45 | 249.45 | 1 |
| schedule_add (recording) | latency p50 | ms | 10.26 | 10.26 | 10.26 | 1 |
| schedule_add (recording) | latency p95 | ms | 14.476 | 14.476 | 14.476 | 1 |
| schedule_add (recording) | latency p99 | ms | 99.291 | 99.291 | 99.291 | 1 |
| whole_run | cgroup_peak | bytes | 898916352 | 898916352 | 898916352 | 1 |
| whole_run | cpu_ms | ms | 123990 | 123990 | 123990 | 1 |
| whole_run | database_file_updates | count | 1438 | 1438 | 1438 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 334041088 | 334041088 | 334041088 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
