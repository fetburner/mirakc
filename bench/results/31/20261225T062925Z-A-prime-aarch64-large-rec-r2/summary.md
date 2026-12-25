# A-prime (aarch64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T06:29:25+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.092 | 4.092 | 4.092 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.114 | 2.114 | 2.114 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.063 | 4.063 | 4.063 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.092 | 4.092 | 4.092 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.574 | 1.574 | 1.574 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.836 | 0.836 | 0.836 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.098 | 1.098 | 1.098 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.574 | 1.574 | 1.574 | 1 |
| programs_by_service (recording) | latency max | ms | 10.322 | 10.322 | 10.322 | 1 |
| programs_by_service (recording) | latency p50 | ms | 0.965 | 0.965 | 0.965 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.148 | 1.148 | 1.148 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.295 | 1.295 | 1.295 | 1 |
| record_by_id (after stop) | latency max | ms | 12.221 | 12.221 | 12.221 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.428 | 4.428 | 4.428 | 1 |
| record_by_id (after stop) | latency p95 | ms | 9.567 | 9.567 | 9.567 | 1 |
| record_by_id (after stop) | latency p99 | ms | 12.221 | 12.221 | 12.221 | 1 |
| record_by_id (before recording) | latency max | ms | 269.689 | 269.689 | 269.689 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.151 | 1.151 | 1.151 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.42 | 2.42 | 2.42 | 1 |
| record_by_id (before recording) | latency p99 | ms | 269.689 | 269.689 | 269.689 | 1 |
| record_by_id (recording) | latency max | ms | 282.541 | 282.541 | 282.541 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.202 | 1.202 | 1.202 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.863 | 3.863 | 3.863 | 1 |
| record_by_id (recording) | latency p99 | ms | 133.368 | 133.368 | 133.368 | 1 |
| record_delete (recording) | latency max | ms | 348.029 | 348.029 | 348.029 | 1 |
| record_delete (recording) | latency p50 | ms | 2.134 | 2.134 | 2.134 | 1 |
| record_delete (recording) | latency p95 | ms | 92.768 | 92.768 | 92.768 | 1 |
| record_delete (recording) | latency p99 | ms | 348.029 | 348.029 | 348.029 | 1 |
| recording | cgroup_current max | bytes | 964780032 | 964780032 | 964780032 | 1 |
| recording | cgroup_current p50 | bytes | 927940608 | 927940608 | 927940608 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644204 | 644204 | 644204 | 1 |
| recording | packets p50 | packets | 639673 | 639673 | 639673 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 119.666 | 119.666 | 119.666 | 1 |
| recording | start_delay p50 | ms | 21.101 | 21.101 | 21.101 | 1 |
| recording | start_request max | ms | 113.977 | 113.977 | 113.977 | 1 |
| recording | start_request p50 | ms | 18.64 | 18.64 | 18.64 | 1 |
| recording | stop_delay max | ms | 219.299 | 219.299 | 219.299 | 1 |
| recording | stop_delay p50 | ms | -3.849 | -3.849 | -3.849 | 1 |
| recording | stop_request max | ms | 223.884 | 223.884 | 223.884 | 1 |
| recording | stop_request p50 | ms | 3.116 | 3.116 | 3.116 | 1 |
| recording | truncated_bytes max | bytes | 176 | 176 | 176 | 1 |
| recording | truncated_bytes p50 | bytes | 44 | 44 | 44 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 214.198 | 214.198 | 214.198 | 1 |
| records_list (after stop) | latency p50 | ms | 121.941 | 121.941 | 121.941 | 1 |
| records_list (after stop) | latency p95 | ms | 196.651 | 196.651 | 196.651 | 1 |
| records_list (after stop) | latency p99 | ms | 214.198 | 214.198 | 214.198 | 1 |
| records_list (before recording) | latency max | ms | 226.824 | 226.824 | 226.824 | 1 |
| records_list (before recording) | latency p50 | ms | 116.419 | 116.419 | 116.419 | 1 |
| records_list (before recording) | latency p95 | ms | 119.513 | 119.513 | 119.513 | 1 |
| records_list (before recording) | latency p99 | ms | 226.824 | 226.824 | 226.824 | 1 |
| records_list (recording) | latency max | ms | 311.526 | 311.526 | 311.526 | 1 |
| records_list (recording) | latency p50 | ms | 115.019 | 115.019 | 115.019 | 1 |
| records_list (recording) | latency p95 | ms | 117.238 | 117.238 | 117.238 | 1 |
| records_list (recording) | latency p99 | ms | 154.283 | 154.283 | 154.283 | 1 |
| whole_run | cgroup_peak | bytes | 1005391872 | 1005391872 | 1005391872 | 1 |
| whole_run | cpu_ms | ms | 153820 | 153820 | 153820 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 429043712 | 429043712 | 429043712 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
