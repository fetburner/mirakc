# A-prime (aarch64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T06:38:31+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.068 | 10.068 | 10.068 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.243 | 6.243 | 6.243 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.645 | 9.645 | 9.645 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.068 | 10.068 | 10.068 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.995 | 2.995 | 2.995 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.451 | 1.451 | 1.451 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.871 | 1.871 | 1.871 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.995 | 2.995 | 2.995 | 1 |
| programs_by_service (recording) | latency max | ms | 9.178 | 9.178 | 9.178 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.624 | 1.624 | 1.624 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.228 | 2.228 | 2.228 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.811 | 2.811 | 2.811 | 1 |
| record_by_id (after stop) | latency max | ms | 15.221 | 15.221 | 15.221 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.233 | 7.233 | 7.233 | 1 |
| record_by_id (after stop) | latency p95 | ms | 11.543 | 11.543 | 11.543 | 1 |
| record_by_id (after stop) | latency p99 | ms | 15.221 | 15.221 | 15.221 | 1 |
| record_by_id (before recording) | latency max | ms | 44.829 | 44.829 | 44.829 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.465 | 2.465 | 2.465 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.177 | 3.177 | 3.177 | 1 |
| record_by_id (before recording) | latency p99 | ms | 44.829 | 44.829 | 44.829 | 1 |
| record_by_id (recording) | latency max | ms | 815.973 | 815.973 | 815.973 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.462 | 2.462 | 2.462 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.495 | 4.495 | 4.495 | 1 |
| record_by_id (recording) | latency p99 | ms | 113.002 | 113.002 | 113.002 | 1 |
| record_delete (recording) | latency max | ms | 293.45 | 293.45 | 293.45 | 1 |
| record_delete (recording) | latency p50 | ms | 15.767 | 15.767 | 15.767 | 1 |
| record_delete (recording) | latency p95 | ms | 121.294 | 121.294 | 121.294 | 1 |
| record_delete (recording) | latency p99 | ms | 293.45 | 293.45 | 293.45 | 1 |
| recording | cgroup_current max | bytes | 1105805312 | 1105805312 | 1105805312 | 1 |
| recording | cgroup_current p50 | bytes | 1033793536 | 1033793536 | 1033793536 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641241 | 641241 | 641241 | 1 |
| recording | packets p50 | packets | 639237 | 639237 | 639237 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 50.947 | 50.947 | 50.947 | 1 |
| recording | start_delay p50 | ms | 28.948 | 28.948 | 28.948 | 1 |
| recording | start_request max | ms | 133.864 | 133.864 | 133.864 | 1 |
| recording | start_request p50 | ms | 18.174 | 18.174 | 18.174 | 1 |
| recording | stop_delay max | ms | 119.872 | 119.872 | 119.872 | 1 |
| recording | stop_delay p50 | ms | -5.999 | -5.999 | -5.999 | 1 |
| recording | stop_request max | ms | 125.056 | 125.056 | 125.056 | 1 |
| recording | stop_request p50 | ms | 2.247 | 2.247 | 2.247 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 227.096 | 227.096 | 227.096 | 1 |
| records_list (after stop) | latency p50 | ms | 167.239 | 167.239 | 167.239 | 1 |
| records_list (after stop) | latency p95 | ms | 201.154 | 201.154 | 201.154 | 1 |
| records_list (after stop) | latency p99 | ms | 227.096 | 227.096 | 227.096 | 1 |
| records_list (before recording) | latency max | ms | 177.558 | 177.558 | 177.558 | 1 |
| records_list (before recording) | latency p50 | ms | 153.546 | 153.546 | 153.546 | 1 |
| records_list (before recording) | latency p95 | ms | 160.519 | 160.519 | 160.519 | 1 |
| records_list (before recording) | latency p99 | ms | 177.558 | 177.558 | 177.558 | 1 |
| records_list (recording) | latency max | ms | 210.961 | 210.961 | 210.961 | 1 |
| records_list (recording) | latency p50 | ms | 151.557 | 151.557 | 151.557 | 1 |
| records_list (recording) | latency p95 | ms | 157.183 | 157.183 | 157.183 | 1 |
| records_list (recording) | latency p99 | ms | 191.004 | 191.004 | 191.004 | 1 |
| whole_run | cgroup_peak | bytes | 1135890432 | 1135890432 | 1135890432 | 1 |
| whole_run | cpu_ms | ms | 175170 | 175170 | 175170 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 540545024 | 540545024 | 540545024 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
