# B-delete (aarch64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:04:35+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.794 | 4.794 | 4.794 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.28 | 2.28 | 2.28 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.301 | 4.301 | 4.301 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.794 | 4.794 | 4.794 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.756 | 2.756 | 2.756 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.871 | 0.871 | 0.871 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.17 | 1.17 | 1.17 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.598 | 1.598 | 1.598 | 1 |
| programs_by_service (recording) | latency max | ms | 2.877 | 2.877 | 2.877 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.064 | 1.064 | 1.064 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.382 | 1.382 | 1.382 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.738 | 1.738 | 1.738 | 1 |
| record_by_id (after stop) | latency max | ms | 9.336 | 9.336 | 9.336 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.931 | 4.931 | 4.931 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.202 | 7.202 | 7.202 | 1 |
| record_by_id (after stop) | latency p99 | ms | 9.336 | 9.336 | 9.336 | 1 |
| record_by_id (before recording) | latency max | ms | 8.433 | 8.433 | 8.433 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.757 | 1.757 | 1.757 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.305 | 3.305 | 3.305 | 1 |
| record_by_id (before recording) | latency p99 | ms | 4.425 | 4.425 | 4.425 | 1 |
| record_by_id (recording) | latency max | ms | 226.13 | 226.13 | 226.13 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.876 | 1.876 | 1.876 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.529 | 3.529 | 3.529 | 1 |
| record_by_id (recording) | latency p99 | ms | 59.953 | 59.953 | 59.953 | 1 |
| record_delete (recording) | latency max | ms | 159.028 | 159.028 | 159.028 | 1 |
| record_delete (recording) | latency p50 | ms | 5.045 | 5.045 | 5.045 | 1 |
| record_delete (recording) | latency p95 | ms | 62.388 | 62.388 | 62.388 | 1 |
| record_delete (recording) | latency p99 | ms | 159.028 | 159.028 | 159.028 | 1 |
| recording | cgroup_current max | bytes | 849133568 | 849133568 | 849133568 | 1 |
| recording | cgroup_current p50 | bytes | 829337600 | 829337600 | 829337600 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 52.908 | 52.908 | 52.908 | 1 |
| recording | start_delay p50 | ms | 16.525 | 16.525 | 16.525 | 1 |
| recording | start_request max | ms | 92.382 | 92.382 | 92.382 | 1 |
| recording | start_request p50 | ms | 6.562 | 6.562 | 6.562 | 1 |
| recording | stop_delay max | ms | 41.608 | 41.608 | 41.608 | 1 |
| recording | stop_delay p50 | ms | -5.316 | -5.316 | -5.316 | 1 |
| recording | stop_request max | ms | 46.529 | 46.529 | 46.529 | 1 |
| recording | stop_request p50 | ms | 0.988 | 0.988 | 0.988 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 197.846 | 197.846 | 197.846 | 1 |
| records_list (after stop) | latency p50 | ms | 87.588 | 87.588 | 87.588 | 1 |
| records_list (after stop) | latency p95 | ms | 166.44 | 166.44 | 166.44 | 1 |
| records_list (after stop) | latency p99 | ms | 197.846 | 197.846 | 197.846 | 1 |
| records_list (before recording) | latency max | ms | 242.893 | 242.893 | 242.893 | 1 |
| records_list (before recording) | latency p50 | ms | 83.068 | 83.068 | 83.068 | 1 |
| records_list (before recording) | latency p95 | ms | 85.833 | 85.833 | 85.833 | 1 |
| records_list (before recording) | latency p99 | ms | 145.606 | 145.606 | 145.606 | 1 |
| records_list (recording) | latency max | ms | 242.624 | 242.624 | 242.624 | 1 |
| records_list (recording) | latency p50 | ms | 82.082 | 82.082 | 82.082 | 1 |
| records_list (recording) | latency p95 | ms | 85.154 | 85.154 | 85.154 | 1 |
| records_list (recording) | latency p99 | ms | 151.866 | 151.866 | 151.866 | 1 |
| schedule_add (after stop) | latency max | ms | 140.904 | 140.904 | 140.904 | 1 |
| schedule_add (after stop) | latency p50 | ms | 12.555 | 12.555 | 12.555 | 1 |
| schedule_add (after stop) | latency p95 | ms | 48.18 | 48.18 | 48.18 | 1 |
| schedule_add (after stop) | latency p99 | ms | 140.904 | 140.904 | 140.904 | 1 |
| schedule_add (before recording) | latency max | ms | 161.759 | 161.759 | 161.759 | 1 |
| schedule_add (before recording) | latency p50 | ms | 9.837 | 9.837 | 9.837 | 1 |
| schedule_add (before recording) | latency p95 | ms | 13.075 | 13.075 | 13.075 | 1 |
| schedule_add (before recording) | latency p99 | ms | 113.698 | 113.698 | 113.698 | 1 |
| schedule_add (recording) | latency max | ms | 272.834 | 272.834 | 272.834 | 1 |
| schedule_add (recording) | latency p50 | ms | 10.267 | 10.267 | 10.267 | 1 |
| schedule_add (recording) | latency p95 | ms | 13.589 | 13.589 | 13.589 | 1 |
| schedule_add (recording) | latency p99 | ms | 74.115 | 74.115 | 74.115 | 1 |
| whole_run | cgroup_peak | bytes | 898072576 | 898072576 | 898072576 | 1 |
| whole_run | cpu_ms | ms | 125010 | 125010 | 125010 | 1 |
| whole_run | database_file_updates | count | 1422 | 1422 | 1422 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 333008896 | 333008896 | 333008896 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
