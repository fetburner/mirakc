# B-wal (aarch64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:37:03+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 13.373 | 13.373 | 13.373 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.575 | 7.575 | 7.575 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.929 | 11.929 | 11.929 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 13.373 | 13.373 | 13.373 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.317 | 3.317 | 3.317 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.582 | 1.582 | 1.582 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.537 | 2.537 | 2.537 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.317 | 3.317 | 3.317 | 1 |
| programs_by_service (recording) | latency max | ms | 4.575 | 4.575 | 4.575 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.92 | 1.92 | 1.92 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.821 | 2.821 | 2.821 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.695 | 3.695 | 3.695 | 1 |
| record_by_id (after stop) | latency max | ms | 76.788 | 76.788 | 76.788 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.373 | 8.373 | 8.373 | 1 |
| record_by_id (after stop) | latency p95 | ms | 46.903 | 46.903 | 46.903 | 1 |
| record_by_id (after stop) | latency p99 | ms | 76.788 | 76.788 | 76.788 | 1 |
| record_by_id (before recording) | latency max | ms | 13.667 | 13.667 | 13.667 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.011 | 3.011 | 3.011 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.56 | 4.56 | 4.56 | 1 |
| record_by_id (before recording) | latency p99 | ms | 13.667 | 13.667 | 13.667 | 1 |
| record_by_id (recording) | latency max | ms | 119.84 | 119.84 | 119.84 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.08 | 3.08 | 3.08 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.227 | 4.227 | 4.227 | 1 |
| record_by_id (recording) | latency p99 | ms | 17.076 | 17.076 | 17.076 | 1 |
| record_delete (recording) | latency max | ms | 216.772 | 216.772 | 216.772 | 1 |
| record_delete (recording) | latency p50 | ms | 8.916 | 8.916 | 8.916 | 1 |
| record_delete (recording) | latency p95 | ms | 139.679 | 139.679 | 139.679 | 1 |
| record_delete (recording) | latency p99 | ms | 216.772 | 216.772 | 216.772 | 1 |
| recording | cgroup_current max | bytes | 840986624 | 840986624 | 840986624 | 1 |
| recording | cgroup_current p50 | bytes | 830791680 | 830791680 | 830791680 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639847 | 639847 | 639847 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 241.656 | 241.656 | 241.656 | 1 |
| recording | start_delay p50 | ms | 29.19 | 29.19 | 29.19 | 1 |
| recording | start_request max | ms | 219.692 | 219.692 | 219.692 | 1 |
| recording | start_request p50 | ms | 7.705 | 7.705 | 7.705 | 1 |
| recording | stop_delay max | ms | 7.196 | 7.196 | 7.196 | 1 |
| recording | stop_delay p50 | ms | -5.994 | -5.994 | -5.994 | 1 |
| recording | stop_request max | ms | 16.489 | 16.489 | 16.489 | 1 |
| recording | stop_request p50 | ms | 1.098 | 1.098 | 1.098 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 84 | 84 | 84 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 219.176 | 219.176 | 219.176 | 1 |
| records_list (after stop) | latency p50 | ms | 122.442 | 122.442 | 122.442 | 1 |
| records_list (after stop) | latency p95 | ms | 167.511 | 167.511 | 167.511 | 1 |
| records_list (after stop) | latency p99 | ms | 219.176 | 219.176 | 219.176 | 1 |
| records_list (before recording) | latency max | ms | 223.793 | 223.793 | 223.793 | 1 |
| records_list (before recording) | latency p50 | ms | 100.848 | 100.848 | 100.848 | 1 |
| records_list (before recording) | latency p95 | ms | 107.909 | 107.909 | 107.909 | 1 |
| records_list (before recording) | latency p99 | ms | 223.793 | 223.793 | 223.793 | 1 |
| records_list (recording) | latency max | ms | 219.745 | 219.745 | 219.745 | 1 |
| records_list (recording) | latency p50 | ms | 101.258 | 101.258 | 101.258 | 1 |
| records_list (recording) | latency p95 | ms | 106.197 | 106.197 | 106.197 | 1 |
| records_list (recording) | latency p99 | ms | 161.621 | 161.621 | 161.621 | 1 |
| schedule_add (after stop) | latency max | ms | 142.521 | 142.521 | 142.521 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.657 | 6.657 | 6.657 | 1 |
| schedule_add (after stop) | latency p95 | ms | 71.611 | 71.611 | 71.611 | 1 |
| schedule_add (after stop) | latency p99 | ms | 142.521 | 142.521 | 142.521 | 1 |
| schedule_add (before recording) | latency max | ms | 182.24 | 182.24 | 182.24 | 1 |
| schedule_add (before recording) | latency p50 | ms | 4.512 | 4.512 | 4.512 | 1 |
| schedule_add (before recording) | latency p95 | ms | 136.007 | 136.007 | 136.007 | 1 |
| schedule_add (before recording) | latency p99 | ms | 138.72 | 138.72 | 138.72 | 1 |
| schedule_add (recording) | latency max | ms | 182.415 | 182.415 | 182.415 | 1 |
| schedule_add (recording) | latency p50 | ms | 3.94 | 3.94 | 3.94 | 1 |
| schedule_add (recording) | latency p95 | ms | 140.915 | 140.915 | 140.915 | 1 |
| schedule_add (recording) | latency p99 | ms | 145.984 | 145.984 | 145.984 | 1 |
| whole_run | cgroup_peak | bytes | 868237312 | 868237312 | 868237312 | 1 |
| whole_run | cpu_ms | ms | 141140 | 141140 | 141140 | 1 |
| whole_run | database_file_updates | count | 26 | 26 | 26 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 333004800 | 333004800 | 333004800 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
