# A-prime (x86_64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T06:33:10+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 6.837 | 6.837 | 6.837 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.023 | 2.023 | 2.023 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.2 | 4.2 | 4.2 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 6.837 | 6.837 | 6.837 | 1 |
| programs_by_service (before recording) | latency max | ms | 6.271 | 6.271 | 6.271 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.802 | 0.802 | 0.802 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.044 | 1.044 | 1.044 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 6.271 | 6.271 | 6.271 | 1 |
| programs_by_service (recording) | latency max | ms | 150.686 | 150.686 | 150.686 | 1 |
| programs_by_service (recording) | latency p50 | ms | 0.984 | 0.984 | 0.984 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.242 | 1.242 | 1.242 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.272 | 2.272 | 2.272 | 1 |
| record_by_id (after stop) | latency max | ms | 297.941 | 297.941 | 297.941 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.925 | 4.925 | 4.925 | 1 |
| record_by_id (after stop) | latency p95 | ms | 257.987 | 257.987 | 257.987 | 1 |
| record_by_id (after stop) | latency p99 | ms | 297.941 | 297.941 | 297.941 | 1 |
| record_by_id (before recording) | latency max | ms | 401.773 | 401.773 | 401.773 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.162 | 1.162 | 1.162 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.479 | 2.479 | 2.479 | 1 |
| record_by_id (before recording) | latency p99 | ms | 401.773 | 401.773 | 401.773 | 1 |
| record_by_id (recording) | latency max | ms | 503.336 | 503.336 | 503.336 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.356 | 1.356 | 1.356 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.915 | 2.915 | 2.915 | 1 |
| record_by_id (recording) | latency p99 | ms | 199.501 | 199.501 | 199.501 | 1 |
| record_delete (recording) | latency max | ms | 296.515 | 296.515 | 296.515 | 1 |
| record_delete (recording) | latency p50 | ms | 15.377 | 15.377 | 15.377 | 1 |
| record_delete (recording) | latency p95 | ms | 172.285 | 172.285 | 172.285 | 1 |
| record_delete (recording) | latency p99 | ms | 296.515 | 296.515 | 296.515 | 1 |
| recording | cgroup_current max | bytes | 1084334080 | 1084334080 | 1084334080 | 1 |
| recording | cgroup_current p50 | bytes | 1030979584 | 1030979584 | 1030979584 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641590 | 641590 | 641590 | 1 |
| recording | packets p50 | packets | 639411 | 639411 | 639411 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 161.096 | 161.096 | 161.096 | 1 |
| recording | start_delay p50 | ms | 27.208 | 27.208 | 27.208 | 1 |
| recording | start_request max | ms | 248.902 | 248.902 | 248.902 | 1 |
| recording | start_request p50 | ms | 25.081 | 25.081 | 25.081 | 1 |
| recording | stop_delay max | ms | 107.37 | 107.37 | 107.37 | 1 |
| recording | stop_delay p50 | ms | -7.239 | -7.239 | -7.239 | 1 |
| recording | stop_request max | ms | 114.485 | 114.485 | 114.485 | 1 |
| recording | stop_request p50 | ms | 0.302 | 0.302 | 0.302 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 100 | 100 | 100 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 332.099 | 332.099 | 332.099 | 1 |
| records_list (after stop) | latency p50 | ms | 167.624 | 167.624 | 167.624 | 1 |
| records_list (after stop) | latency p95 | ms | 292.29 | 292.29 | 292.29 | 1 |
| records_list (after stop) | latency p99 | ms | 332.099 | 332.099 | 332.099 | 1 |
| records_list (before recording) | latency max | ms | 230.941 | 230.941 | 230.941 | 1 |
| records_list (before recording) | latency p50 | ms | 151.156 | 151.156 | 151.156 | 1 |
| records_list (before recording) | latency p95 | ms | 169.756 | 169.756 | 169.756 | 1 |
| records_list (before recording) | latency p99 | ms | 230.941 | 230.941 | 230.941 | 1 |
| records_list (recording) | latency max | ms | 394.887 | 394.887 | 394.887 | 1 |
| records_list (recording) | latency p50 | ms | 152.638 | 152.638 | 152.638 | 1 |
| records_list (recording) | latency p95 | ms | 167.987 | 167.987 | 167.987 | 1 |
| records_list (recording) | latency p99 | ms | 230.897 | 230.897 | 230.897 | 1 |
| whole_run | cgroup_peak | bytes | 1121779712 | 1121779712 | 1121779712 | 1 |
| whole_run | cpu_ms | ms | 172530 | 172530 | 172530 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 536752128 | 536752128 | 536752128 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
