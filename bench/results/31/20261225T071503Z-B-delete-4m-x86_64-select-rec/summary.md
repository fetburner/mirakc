# B-delete-4m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:15:03+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 17.724 | 17.724 | 17.724 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 8.318 | 8.318 | 8.318 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 17 | 17 | 17 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 17.724 | 17.724 | 17.724 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.925 | 5.925 | 5.925 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.59 | 1.59 | 1.59 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.504 | 2.504 | 2.504 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.925 | 5.925 | 5.925 | 1 |
| programs_by_service (recording) | latency max | ms | 62.904 | 62.904 | 62.904 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.384 | 2.384 | 2.384 | 1 |
| programs_by_service (recording) | latency p95 | ms | 4.437 | 4.437 | 4.437 | 1 |
| programs_by_service (recording) | latency p99 | ms | 5.216 | 5.216 | 5.216 | 1 |
| record_by_id (after stop) | latency max | ms | 151.535 | 151.535 | 151.535 | 1 |
| record_by_id (after stop) | latency p50 | ms | 11.704 | 11.704 | 11.704 | 1 |
| record_by_id (after stop) | latency p95 | ms | 17.529 | 17.529 | 17.529 | 1 |
| record_by_id (after stop) | latency p99 | ms | 151.535 | 151.535 | 151.535 | 1 |
| record_by_id (before recording) | latency max | ms | 6.167 | 6.167 | 6.167 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.831 | 3.831 | 3.831 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.103 | 5.103 | 5.103 | 1 |
| record_by_id (before recording) | latency p99 | ms | 6.167 | 6.167 | 6.167 | 1 |
| record_by_id (recording) | latency max | ms | 70.132 | 70.132 | 70.132 | 1 |
| record_by_id (recording) | latency p50 | ms | 4.827 | 4.827 | 4.827 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.874 | 6.874 | 6.874 | 1 |
| record_by_id (recording) | latency p99 | ms | 15.489 | 15.489 | 15.489 | 1 |
| record_delete (recording) | latency max | ms | 320.494 | 320.494 | 320.494 | 1 |
| record_delete (recording) | latency p50 | ms | 13.099 | 13.099 | 13.099 | 1 |
| record_delete (recording) | latency p95 | ms | 107.768 | 107.768 | 107.768 | 1 |
| record_delete (recording) | latency p99 | ms | 320.494 | 320.494 | 320.494 | 1 |
| recording | cgroup_current max | bytes | 860942336 | 860942336 | 860942336 | 1 |
| recording | cgroup_current p50 | bytes | 831942656 | 831942656 | 831942656 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640370 | 640370 | 640370 | 1 |
| recording | packets p50 | packets | 639324 | 639324 | 639324 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 236.606 | 236.606 | 236.606 | 1 |
| recording | start_delay p50 | ms | 42.177 | 42.177 | 42.177 | 1 |
| recording | start_request max | ms | 285.019 | 285.019 | 285.019 | 1 |
| recording | start_request p50 | ms | 10.158 | 10.158 | 10.158 | 1 |
| recording | stop_delay max | ms | 48.218 | 48.218 | 48.218 | 1 |
| recording | stop_delay p50 | ms | -8.652 | -8.652 | -8.652 | 1 |
| recording | stop_request max | ms | 64.829 | 64.829 | 64.829 | 1 |
| recording | stop_request p50 | ms | 2.836 | 2.836 | 2.836 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 505.572 | 505.572 | 505.572 | 1 |
| records_list (after stop) | latency p50 | ms | 170.58 | 170.58 | 170.58 | 1 |
| records_list (after stop) | latency p95 | ms | 347.109 | 347.109 | 347.109 | 1 |
| records_list (after stop) | latency p99 | ms | 505.572 | 505.572 | 505.572 | 1 |
| records_list (before recording) | latency max | ms | 259.762 | 259.762 | 259.762 | 1 |
| records_list (before recording) | latency p50 | ms | 141.246 | 141.246 | 141.246 | 1 |
| records_list (before recording) | latency p95 | ms | 194.7 | 194.7 | 194.7 | 1 |
| records_list (before recording) | latency p99 | ms | 259.762 | 259.762 | 259.762 | 1 |
| records_list (recording) | latency max | ms | 317.104 | 317.104 | 317.104 | 1 |
| records_list (recording) | latency p50 | ms | 143.024 | 143.024 | 143.024 | 1 |
| records_list (recording) | latency p95 | ms | 156.323 | 156.323 | 156.323 | 1 |
| records_list (recording) | latency p99 | ms | 198.925 | 198.925 | 198.925 | 1 |
| schedule_add (after stop) | latency max | ms | 349.635 | 349.635 | 349.635 | 1 |
| schedule_add (after stop) | latency p50 | ms | 15.089 | 15.089 | 15.089 | 1 |
| schedule_add (after stop) | latency p95 | ms | 134.497 | 134.497 | 134.497 | 1 |
| schedule_add (after stop) | latency p99 | ms | 349.635 | 349.635 | 349.635 | 1 |
| schedule_add (before recording) | latency max | ms | 261.621 | 261.621 | 261.621 | 1 |
| schedule_add (before recording) | latency p50 | ms | 2.729 | 2.729 | 2.729 | 1 |
| schedule_add (before recording) | latency p95 | ms | 8.695 | 8.695 | 8.695 | 1 |
| schedule_add (before recording) | latency p99 | ms | 95.269 | 95.269 | 95.269 | 1 |
| schedule_add (recording) | latency max | ms | 407.679 | 407.679 | 407.679 | 1 |
| schedule_add (recording) | latency p50 | ms | 6.765 | 6.765 | 6.765 | 1 |
| schedule_add (recording) | latency p95 | ms | 20.691 | 20.691 | 20.691 | 1 |
| schedule_add (recording) | latency p99 | ms | 276.663 | 276.663 | 276.663 | 1 |
| whole_run | cgroup_peak | bytes | 909942784 | 909942784 | 909942784 | 1 |
| whole_run | cpu_ms | ms | 159390 | 159390 | 159390 | 1 |
| whole_run | database_file_updates | count | 1721 | 1721 | 1721 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 370864128 | 370864128 | 370864128 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
