# A-prime (aarch64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T06:40:43+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.249 | 10.249 | 10.249 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.374 | 6.374 | 6.374 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.99 | 9.99 | 9.99 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.249 | 10.249 | 10.249 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.938 | 1.938 | 1.938 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.275 | 1.275 | 1.275 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.738 | 1.738 | 1.738 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.938 | 1.938 | 1.938 | 1 |
| programs_by_service (recording) | latency max | ms | 12.247 | 12.247 | 12.247 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.63 | 1.63 | 1.63 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.266 | 2.266 | 2.266 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.669 | 2.669 | 2.669 | 1 |
| record_by_id (after stop) | latency max | ms | 281.621 | 281.621 | 281.621 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.391 | 7.391 | 7.391 | 1 |
| record_by_id (after stop) | latency p95 | ms | 12.073 | 12.073 | 12.073 | 1 |
| record_by_id (after stop) | latency p99 | ms | 281.621 | 281.621 | 281.621 | 1 |
| record_by_id (before recording) | latency max | ms | 405.673 | 405.673 | 405.673 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.634 | 2.634 | 2.634 | 1 |
| record_by_id (before recording) | latency p95 | ms | 47.603 | 47.603 | 47.603 | 1 |
| record_by_id (before recording) | latency p99 | ms | 405.673 | 405.673 | 405.673 | 1 |
| record_by_id (recording) | latency max | ms | 459.961 | 459.961 | 459.961 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.518 | 2.518 | 2.518 | 1 |
| record_by_id (recording) | latency p95 | ms | 19.945 | 19.945 | 19.945 | 1 |
| record_by_id (recording) | latency p99 | ms | 368.591 | 368.591 | 368.591 | 1 |
| record_delete (recording) | latency max | ms | 460.646 | 460.646 | 460.646 | 1 |
| record_delete (recording) | latency p50 | ms | 15.809 | 15.809 | 15.809 | 1 |
| record_delete (recording) | latency p95 | ms | 174.147 | 174.147 | 174.147 | 1 |
| record_delete (recording) | latency p99 | ms | 460.646 | 460.646 | 460.646 | 1 |
| recording | cgroup_current max | bytes | 1007681536 | 1007681536 | 1007681536 | 1 |
| recording | cgroup_current p50 | bytes | 979529728 | 979529728 | 979529728 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 646122 | 646122 | 646122 | 1 |
| recording | packets p50 | packets | 639760 | 639760 | 639760 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 150.008 | 150.008 | 150.008 | 1 |
| recording | start_delay p50 | ms | 34.183 | 34.183 | 34.183 | 1 |
| recording | start_request max | ms | 167.363 | 167.363 | 167.363 | 1 |
| recording | start_request p50 | ms | 33.786 | 33.786 | 33.786 | 1 |
| recording | stop_delay max | ms | 397.29 | 397.29 | 397.29 | 1 |
| recording | stop_delay p50 | ms | -6.274 | -6.274 | -6.274 | 1 |
| recording | stop_request max | ms | 414.514 | 414.514 | 414.514 | 1 |
| recording | stop_request p50 | ms | 0.53 | 0.53 | 0.53 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 56 | 56 | 56 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 288.505 | 288.505 | 288.505 | 1 |
| records_list (after stop) | latency p50 | ms | 170.175 | 170.175 | 170.175 | 1 |
| records_list (after stop) | latency p95 | ms | 261.251 | 261.251 | 261.251 | 1 |
| records_list (after stop) | latency p99 | ms | 288.505 | 288.505 | 288.505 | 1 |
| records_list (before recording) | latency max | ms | 236.134 | 236.134 | 236.134 | 1 |
| records_list (before recording) | latency p50 | ms | 152.869 | 152.869 | 152.869 | 1 |
| records_list (before recording) | latency p95 | ms | 172.685 | 172.685 | 172.685 | 1 |
| records_list (before recording) | latency p99 | ms | 236.134 | 236.134 | 236.134 | 1 |
| records_list (recording) | latency max | ms | 584.134 | 584.134 | 584.134 | 1 |
| records_list (recording) | latency p50 | ms | 153.273 | 153.273 | 153.273 | 1 |
| records_list (recording) | latency p95 | ms | 159.105 | 159.105 | 159.105 | 1 |
| records_list (recording) | latency p99 | ms | 274.966 | 274.966 | 274.966 | 1 |
| whole_run | cgroup_peak | bytes | 1044819968 | 1044819968 | 1044819968 | 1 |
| whole_run | cpu_ms | ms | 173090 | 173090 | 173090 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 461000704 | 461000704 | 461000704 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
