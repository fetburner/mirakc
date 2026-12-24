# A-prime (aarch64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T16:17:07+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 19.043 | 19.043 | 19.043 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.237 | 6.237 | 6.237 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.075 | 13.075 | 13.075 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 19.043 | 19.043 | 19.043 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.517 | 5.517 | 5.517 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.346 | 1.346 | 1.346 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.565 | 2.565 | 2.565 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.517 | 5.517 | 5.517 | 1 |
| programs_by_service (recording) | latency max | ms | 12.949 | 12.949 | 12.949 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.633 | 1.633 | 1.633 | 1 |
| programs_by_service (recording) | latency p95 | ms | 5.271 | 5.271 | 5.271 | 1 |
| programs_by_service (recording) | latency p99 | ms | 6.102 | 6.102 | 6.102 | 1 |
| record_by_id (after stop) | latency max | ms | 764.957 | 764.957 | 764.957 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.015 | 8.015 | 8.015 | 1 |
| record_by_id (after stop) | latency p95 | ms | 18.281 | 18.281 | 18.281 | 1 |
| record_by_id (after stop) | latency p99 | ms | 764.957 | 764.957 | 764.957 | 1 |
| record_by_id (before recording) | latency max | ms | 85.377 | 85.377 | 85.377 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.721 | 2.721 | 2.721 | 1 |
| record_by_id (before recording) | latency p95 | ms | 7.363 | 7.363 | 7.363 | 1 |
| record_by_id (before recording) | latency p99 | ms | 85.377 | 85.377 | 85.377 | 1 |
| record_by_id (recording) | latency max | ms | 624.079 | 624.079 | 624.079 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.722 | 2.722 | 2.722 | 1 |
| record_by_id (recording) | latency p95 | ms | 10.105 | 10.105 | 10.105 | 1 |
| record_by_id (recording) | latency p99 | ms | 186.305 | 186.305 | 186.305 | 1 |
| record_delete (recording) | latency max | ms | 251.215 | 251.215 | 251.215 | 1 |
| record_delete (recording) | latency p50 | ms | 15.98 | 15.98 | 15.98 | 1 |
| record_delete (recording) | latency p95 | ms | 119.334 | 119.334 | 119.334 | 1 |
| record_delete (recording) | latency p99 | ms | 251.215 | 251.215 | 251.215 | 1 |
| recording | cgroup_current max | bytes | 1046765568 | 1046765568 | 1046765568 | 1 |
| recording | cgroup_current p50 | bytes | 1027862528 | 1027862528 | 1027862528 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638627 | 638627 | 638627 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 40.48 | 40.48 | 40.48 | 1 |
| recording | start_delay p50 | ms | 26.553 | 26.553 | 26.553 | 1 |
| recording | start_request max | ms | 149.452 | 149.452 | 149.452 | 1 |
| recording | start_request p50 | ms | 19.707 | 19.707 | 19.707 | 1 |
| recording | stop_delay max | ms | 8.131 | 8.131 | 8.131 | 1 |
| recording | stop_delay p50 | ms | -3.749 | -3.749 | -3.749 | 1 |
| recording | stop_request max | ms | 13.254 | 13.254 | 13.254 | 1 |
| recording | stop_request p50 | ms | 0.566 | 0.566 | 0.566 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 488.706 | 488.706 | 488.706 | 1 |
| records_list (after stop) | latency p50 | ms | 168.966 | 168.966 | 168.966 | 1 |
| records_list (after stop) | latency p95 | ms | 263.659 | 263.659 | 263.659 | 1 |
| records_list (after stop) | latency p99 | ms | 488.706 | 488.706 | 488.706 | 1 |
| records_list (before recording) | latency max | ms | 243.376 | 243.376 | 243.376 | 1 |
| records_list (before recording) | latency p50 | ms | 152.59 | 152.59 | 152.59 | 1 |
| records_list (before recording) | latency p95 | ms | 163.825 | 163.825 | 163.825 | 1 |
| records_list (before recording) | latency p99 | ms | 243.376 | 243.376 | 243.376 | 1 |
| records_list (recording) | latency max | ms | 745.923 | 745.923 | 745.923 | 1 |
| records_list (recording) | latency p50 | ms | 153.272 | 153.272 | 153.272 | 1 |
| records_list (recording) | latency p95 | ms | 161.137 | 161.137 | 161.137 | 1 |
| records_list (recording) | latency p99 | ms | 201.348 | 201.348 | 201.348 | 1 |
| schedule_add (after stop) | latency max | ms | 334.372 | 334.372 | 334.372 | 1 |
| schedule_add (after stop) | latency p50 | ms | 9.974 | 9.974 | 9.974 | 1 |
| schedule_add (after stop) | latency p95 | ms | 224.785 | 224.785 | 224.785 | 1 |
| schedule_add (after stop) | latency p99 | ms | 334.372 | 334.372 | 334.372 | 1 |
| schedule_add (before recording) | latency max | ms | 213.596 | 213.596 | 213.596 | 1 |
| schedule_add (before recording) | latency p50 | ms | 17.669 | 17.669 | 17.669 | 1 |
| schedule_add (before recording) | latency p95 | ms | 131.069 | 131.069 | 131.069 | 1 |
| schedule_add (before recording) | latency p99 | ms | 150.489 | 150.489 | 150.489 | 1 |
| schedule_add (recording) | latency max | ms | 646.605 | 646.605 | 646.605 | 1 |
| schedule_add (recording) | latency p50 | ms | 16.982 | 16.982 | 16.982 | 1 |
| schedule_add (recording) | latency p95 | ms | 130.047 | 130.047 | 130.047 | 1 |
| schedule_add (recording) | latency p99 | ms | 254.273 | 254.273 | 254.273 | 1 |
| whole_run | cgroup_peak | bytes | 1091387392 | 1091387392 | 1091387392 | 1 |
| whole_run | cpu_ms | ms | 180220 | 180220 | 180220 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 513101824 | 513101824 | 513101824 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
