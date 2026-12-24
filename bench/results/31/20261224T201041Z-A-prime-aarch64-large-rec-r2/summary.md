# A-prime (aarch64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:10:41+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 133.973 | 133.973 | 133.973 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.292 | 6.292 | 6.292 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.158 | 10.158 | 10.158 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 133.973 | 133.973 | 133.973 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.443 | 2.443 | 2.443 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.387 | 1.387 | 1.387 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.926 | 1.926 | 1.926 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.443 | 2.443 | 2.443 | 1 |
| programs_by_service (recording) | latency max | ms | 14.621 | 14.621 | 14.621 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.702 | 1.702 | 1.702 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.348 | 2.348 | 2.348 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.811 | 2.811 | 2.811 | 1 |
| record_by_id (after stop) | latency max | ms | 143.13 | 143.13 | 143.13 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.259 | 8.259 | 8.259 | 1 |
| record_by_id (after stop) | latency p95 | ms | 67.345 | 67.345 | 67.345 | 1 |
| record_by_id (after stop) | latency p99 | ms | 143.13 | 143.13 | 143.13 | 1 |
| record_by_id (before recording) | latency max | ms | 239.207 | 239.207 | 239.207 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.572 | 2.572 | 2.572 | 1 |
| record_by_id (before recording) | latency p95 | ms | 71.122 | 71.122 | 71.122 | 1 |
| record_by_id (before recording) | latency p99 | ms | 239.207 | 239.207 | 239.207 | 1 |
| record_by_id (recording) | latency max | ms | 901.66 | 901.66 | 901.66 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.628 | 2.628 | 2.628 | 1 |
| record_by_id (recording) | latency p95 | ms | 49.724 | 49.724 | 49.724 | 1 |
| record_by_id (recording) | latency p99 | ms | 304.843 | 304.843 | 304.843 | 1 |
| record_delete (recording) | latency max | ms | 333.959 | 333.959 | 333.959 | 1 |
| record_delete (recording) | latency p50 | ms | 16.467 | 16.467 | 16.467 | 1 |
| record_delete (recording) | latency p95 | ms | 132.301 | 132.301 | 132.301 | 1 |
| record_delete (recording) | latency p99 | ms | 333.959 | 333.959 | 333.959 | 1 |
| recording | cgroup_current max | bytes | 1073471488 | 1073471488 | 1073471488 | 1 |
| recording | cgroup_current p50 | bytes | 1067364352 | 1067364352 | 1067364352 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 648213 | 648213 | 648213 | 1 |
| recording | packets p50 | packets | 639673 | 639673 | 639673 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 429.986 | 429.986 | 429.986 | 1 |
| recording | start_delay p50 | ms | 36.866 | 36.866 | 36.866 | 1 |
| recording | start_request max | ms | 425.858 | 425.858 | 425.858 | 1 |
| recording | start_request p50 | ms | 33.162 | 33.162 | 33.162 | 1 |
| recording | stop_delay max | ms | 112.154 | 112.154 | 112.154 | 1 |
| recording | stop_delay p50 | ms | -1.361 | -1.361 | -1.361 | 1 |
| recording | stop_request max | ms | 114.632 | 114.632 | 114.632 | 1 |
| recording | stop_request p50 | ms | 0.598 | 0.598 | 0.598 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 66 | 66 | 66 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 296.664 | 296.664 | 296.664 | 1 |
| records_list (after stop) | latency p50 | ms | 173.146 | 173.146 | 173.146 | 1 |
| records_list (after stop) | latency p95 | ms | 280.883 | 280.883 | 280.883 | 1 |
| records_list (after stop) | latency p99 | ms | 296.664 | 296.664 | 296.664 | 1 |
| records_list (before recording) | latency max | ms | 412.716 | 412.716 | 412.716 | 1 |
| records_list (before recording) | latency p50 | ms | 154.617 | 154.617 | 154.617 | 1 |
| records_list (before recording) | latency p95 | ms | 164.371 | 164.371 | 164.371 | 1 |
| records_list (before recording) | latency p99 | ms | 412.716 | 412.716 | 412.716 | 1 |
| records_list (recording) | latency max | ms | 510.169 | 510.169 | 510.169 | 1 |
| records_list (recording) | latency p50 | ms | 155.159 | 155.159 | 155.159 | 1 |
| records_list (recording) | latency p95 | ms | 163.404 | 163.404 | 163.404 | 1 |
| records_list (recording) | latency p99 | ms | 368.73 | 368.73 | 368.73 | 1 |
| whole_run | cgroup_peak | bytes | 1138376704 | 1138376704 | 1138376704 | 1 |
| whole_run | cpu_ms | ms | 176490 | 176490 | 176490 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 543055872 | 543055872 | 543055872 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
