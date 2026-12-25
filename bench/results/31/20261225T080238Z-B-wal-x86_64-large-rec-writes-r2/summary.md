# B-wal (x86_64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:02:38+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 94.304 | 94.304 | 94.304 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.77 | 2.77 | 2.77 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.422 | 5.422 | 5.422 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 94.304 | 94.304 | 94.304 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.217 | 2.217 | 2.217 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.164 | 1.164 | 1.164 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.668 | 1.668 | 1.668 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.905 | 1.905 | 1.905 | 1 |
| programs_by_service (recording) | latency max | ms | 2.86 | 2.86 | 2.86 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.329 | 1.329 | 1.329 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.878 | 1.878 | 1.878 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.275 | 2.275 | 2.275 | 1 |
| record_by_id (after stop) | latency max | ms | 63.657 | 63.657 | 63.657 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.745 | 4.745 | 4.745 | 1 |
| record_by_id (after stop) | latency p95 | ms | 8.179 | 8.179 | 8.179 | 1 |
| record_by_id (after stop) | latency p99 | ms | 63.657 | 63.657 | 63.657 | 1 |
| record_by_id (before recording) | latency max | ms | 21.136 | 21.136 | 21.136 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.523 | 1.523 | 1.523 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.586 | 2.586 | 2.586 | 1 |
| record_by_id (before recording) | latency p99 | ms | 7.721 | 7.721 | 7.721 | 1 |
| record_by_id (recording) | latency max | ms | 39.422 | 39.422 | 39.422 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.583 | 1.583 | 1.583 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.464 | 2.464 | 2.464 | 1 |
| record_by_id (recording) | latency p99 | ms | 7.401 | 7.401 | 7.401 | 1 |
| record_delete (recording) | latency max | ms | 104.437 | 104.437 | 104.437 | 1 |
| record_delete (recording) | latency p50 | ms | 2.73 | 2.73 | 2.73 | 1 |
| record_delete (recording) | latency p95 | ms | 45.461 | 45.461 | 45.461 | 1 |
| record_delete (recording) | latency p99 | ms | 104.437 | 104.437 | 104.437 | 1 |
| recording | cgroup_current max | bytes | 848785408 | 848785408 | 848785408 | 1 |
| recording | cgroup_current p50 | bytes | 833462272 | 833462272 | 833462272 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 69.04 | 69.04 | 69.04 | 1 |
| recording | start_delay p50 | ms | 25.994 | 25.994 | 25.994 | 1 |
| recording | start_request max | ms | 109.637 | 109.637 | 109.637 | 1 |
| recording | start_request p50 | ms | 9.008 | 9.008 | 9.008 | 1 |
| recording | stop_delay max | ms | 19.032 | 19.032 | 19.032 | 1 |
| recording | stop_delay p50 | ms | -5.795 | -5.795 | -5.795 | 1 |
| recording | stop_request max | ms | 26.101 | 26.101 | 26.101 | 1 |
| recording | stop_request p50 | ms | 0.306 | 0.306 | 0.306 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 225.876 | 225.876 | 225.876 | 1 |
| records_list (after stop) | latency p50 | ms | 90.273 | 90.273 | 90.273 | 1 |
| records_list (after stop) | latency p95 | ms | 143.987 | 143.987 | 143.987 | 1 |
| records_list (after stop) | latency p99 | ms | 225.876 | 225.876 | 225.876 | 1 |
| records_list (before recording) | latency max | ms | 182.628 | 182.628 | 182.628 | 1 |
| records_list (before recording) | latency p50 | ms | 74.572 | 74.572 | 74.572 | 1 |
| records_list (before recording) | latency p95 | ms | 81.262 | 81.262 | 81.262 | 1 |
| records_list (before recording) | latency p99 | ms | 95.441 | 95.441 | 95.441 | 1 |
| records_list (recording) | latency max | ms | 121.647 | 121.647 | 121.647 | 1 |
| records_list (recording) | latency p50 | ms | 75.444 | 75.444 | 75.444 | 1 |
| records_list (recording) | latency p95 | ms | 79.975 | 79.975 | 79.975 | 1 |
| records_list (recording) | latency p99 | ms | 96.825 | 96.825 | 96.825 | 1 |
| schedule_add (after stop) | latency max | ms | 113.35 | 113.35 | 113.35 | 1 |
| schedule_add (after stop) | latency p50 | ms | 9.772 | 9.772 | 9.772 | 1 |
| schedule_add (after stop) | latency p95 | ms | 105.781 | 105.781 | 105.781 | 1 |
| schedule_add (after stop) | latency p99 | ms | 113.35 | 113.35 | 113.35 | 1 |
| schedule_add (before recording) | latency max | ms | 29.247 | 29.247 | 29.247 | 1 |
| schedule_add (before recording) | latency p50 | ms | 2.871 | 2.871 | 2.871 | 1 |
| schedule_add (before recording) | latency p95 | ms | 9.948 | 9.948 | 9.948 | 1 |
| schedule_add (before recording) | latency p99 | ms | 16.218 | 16.218 | 16.218 | 1 |
| schedule_add (recording) | latency max | ms | 114.679 | 114.679 | 114.679 | 1 |
| schedule_add (recording) | latency p50 | ms | 8.74 | 8.74 | 8.74 | 1 |
| schedule_add (recording) | latency p95 | ms | 10.238 | 10.238 | 10.238 | 1 |
| schedule_add (recording) | latency p99 | ms | 17.908 | 17.908 | 17.908 | 1 |
| whole_run | cgroup_peak | bytes | 897466368 | 897466368 | 897466368 | 1 |
| whole_run | cpu_ms | ms | 120790 | 120790 | 120790 | 1 |
| whole_run | database_file_updates | count | 26 | 26 | 26 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 331632640 | 331632640 | 331632640 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
