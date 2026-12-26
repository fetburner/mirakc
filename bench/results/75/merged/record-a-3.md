# fix (x86_64)

- binary: mirakc 4.0.0-dev.0 ace11693998b80abea3b64f2847d46e6c13030bc
- started at: 2026-12-26T12:07:22+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.906 | 11.906 | 11.906 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.445 | 3.445 | 3.445 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.229 | 10.229 | 10.229 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.906 | 11.906 | 11.906 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.9 | 2.9 | 2.9 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.526 | 1.526 | 1.526 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.209 | 2.209 | 2.209 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.763 | 2.763 | 2.763 | 1 |
| programs_by_service (recording) | latency max | ms | 4.161 | 4.161 | 4.161 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.121 | 2.121 | 2.121 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.905 | 2.905 | 2.905 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.269 | 3.269 | 3.269 | 1 |
| record_by_id (after stop) | latency max | ms | 8.677 | 8.677 | 8.677 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.238 | 3.238 | 3.238 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.136 | 7.136 | 7.136 | 1 |
| record_by_id (after stop) | latency p99 | ms | 8.677 | 8.677 | 8.677 | 1 |
| record_by_id (before recording) | latency max | ms | 1.426 | 1.426 | 1.426 | 1 |
| record_by_id (before recording) | latency p50 | ms | 0.737 | 0.737 | 0.737 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.109 | 1.109 | 1.109 | 1 |
| record_by_id (before recording) | latency p99 | ms | 1.421 | 1.421 | 1.421 | 1 |
| record_by_id (recording) | latency max | ms | 8.831 | 8.831 | 8.831 | 1 |
| record_by_id (recording) | latency p50 | ms | 0.852 | 0.852 | 0.852 | 1 |
| record_by_id (recording) | latency p95 | ms | 1.471 | 1.471 | 1.471 | 1 |
| record_by_id (recording) | latency p99 | ms | 1.974 | 1.974 | 1.974 | 1 |
| record_delete (recording) | latency max | ms | 23.834 | 23.834 | 23.834 | 1 |
| record_delete (recording) | latency p50 | ms | 1.894 | 1.894 | 1.894 | 1 |
| record_delete (recording) | latency p95 | ms | 23.329 | 23.329 | 23.329 | 1 |
| record_delete (recording) | latency p99 | ms | 23.834 | 23.834 | 23.834 | 1 |
| recording | cgroup_current max | bytes | 517193728 | 517193728 | 517193728 | 1 |
| recording | cgroup_current p50 | bytes | 514801664 | 514801664 | 514801664 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 425635 | 425635 | 425635 | 1 |
| recording | packets p50 | packets | 425461 | 425461 | 425461 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 61.297 | 61.297 | 61.297 | 1 |
| recording | start_delay p50 | ms | 31.408 | 31.408 | 31.408 | 1 |
| recording | start_request max | ms | 26.011 | 26.011 | 26.011 | 1 |
| recording | start_request p50 | ms | 8.859 | 8.859 | 8.859 | 1 |
| recording | stop_delay max | ms | -0.148 | -0.148 | -0.148 | 1 |
| recording | stop_delay p50 | ms | -5.047 | -5.047 | -5.047 | 1 |
| recording | stop_request max | ms | 5.75 | 5.75 | 5.75 | 1 |
| recording | stop_request p50 | ms | 0.928 | 0.928 | 0.928 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 11.009 | 11.009 | 11.009 | 1 |
| records_list (after stop) | latency p50 | ms | 3.558 | 3.558 | 3.558 | 1 |
| records_list (after stop) | latency p95 | ms | 8.481 | 8.481 | 8.481 | 1 |
| records_list (after stop) | latency p99 | ms | 11.009 | 11.009 | 11.009 | 1 |
| records_list (before recording) | latency max | ms | 5.668 | 5.668 | 5.668 | 1 |
| records_list (before recording) | latency p50 | ms | 2.779 | 2.779 | 2.779 | 1 |
| records_list (before recording) | latency p95 | ms | 3.683 | 3.683 | 3.683 | 1 |
| records_list (before recording) | latency p99 | ms | 4.345 | 4.345 | 4.345 | 1 |
| records_list (recording) | latency max | ms | 13.208 | 13.208 | 13.208 | 1 |
| records_list (recording) | latency p50 | ms | 3.065 | 3.065 | 3.065 | 1 |
| records_list (recording) | latency p95 | ms | 3.559 | 3.559 | 3.559 | 1 |
| records_list (recording) | latency p99 | ms | 4.229 | 4.229 | 4.229 | 1 |
| whole_run | cgroup_peak | bytes | 541126656 | 541126656 | 541126656 | 1 |
| whole_run | cpu_ms | ms | 21670 | 21670 | 21670 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 16 | 16 | 16 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 194351104 | 194351104 | 194351104 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
