# pr (x86_64)

- binary: mirakc 4.0.0-dev.0 9c32bcd3cf4e30cd4c263c468a72fdd64803646c
- started at: 2026-12-26T12:16:02+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 12.469 | 12.469 | 12.469 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.477 | 3.477 | 3.477 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.295 | 9.295 | 9.295 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 12.469 | 12.469 | 12.469 | 1 |
| programs_by_service (before recording) | latency max | ms | 18.052 | 18.052 | 18.052 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.449 | 1.449 | 1.449 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.917 | 1.917 | 1.917 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 12.702 | 12.702 | 12.702 | 1 |
| programs_by_service (recording) | latency max | ms | 45.136 | 45.136 | 45.136 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.43 | 1.43 | 1.43 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.66 | 2.66 | 2.66 | 1 |
| programs_by_service (recording) | latency p99 | ms | 14.183 | 14.183 | 14.183 | 1 |
| record_by_id (after stop) | latency max | ms | 22.272 | 22.272 | 22.272 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.204 | 3.204 | 3.204 | 1 |
| record_by_id (after stop) | latency p95 | ms | 6.787 | 6.787 | 6.787 | 1 |
| record_by_id (after stop) | latency p99 | ms | 22.272 | 22.272 | 22.272 | 1 |
| record_by_id (before recording) | latency max | ms | 1.645 | 1.645 | 1.645 | 1 |
| record_by_id (before recording) | latency p50 | ms | 0.851 | 0.851 | 0.851 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.253 | 1.253 | 1.253 | 1 |
| record_by_id (before recording) | latency p99 | ms | 1.543 | 1.543 | 1.543 | 1 |
| record_by_id (recording) | latency max | ms | 6.321 | 6.321 | 6.321 | 1 |
| record_by_id (recording) | latency p50 | ms | 0.818 | 0.818 | 0.818 | 1 |
| record_by_id (recording) | latency p95 | ms | 1.203 | 1.203 | 1.203 | 1 |
| record_by_id (recording) | latency p99 | ms | 1.487 | 1.487 | 1.487 | 1 |
| record_delete (recording) | latency max | ms | 24.294 | 24.294 | 24.294 | 1 |
| record_delete (recording) | latency p50 | ms | 2.266 | 2.266 | 2.266 | 1 |
| record_delete (recording) | latency p95 | ms | 24.223 | 24.223 | 24.223 | 1 |
| record_delete (recording) | latency p99 | ms | 24.294 | 24.294 | 24.294 | 1 |
| recording | cgroup_current max | bytes | 583684096 | 583684096 | 583684096 | 1 |
| recording | cgroup_current p50 | bytes | 582180864 | 582180864 | 582180864 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 425635 | 425635 | 425635 | 1 |
| recording | packets p50 | packets | 425373.5 | 425373.5 | 425373.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 67.159 | 67.159 | 67.159 | 1 |
| recording | start_delay p50 | ms | 36.648 | 36.648 | 36.648 | 1 |
| recording | start_request max | ms | 36.767 | 36.767 | 36.767 | 1 |
| recording | start_request p50 | ms | 10.983 | 10.983 | 10.983 | 1 |
| recording | stop_delay max | ms | 0.103 | 0.103 | 0.103 | 1 |
| recording | stop_delay p50 | ms | -7.596 | -7.596 | -7.596 | 1 |
| recording | stop_request max | ms | 1.851 | 1.851 | 1.851 | 1 |
| recording | stop_request p50 | ms | 0.535 | 0.535 | 0.535 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 114 | 114 | 114 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 7.454 | 7.454 | 7.454 | 1 |
| records_list (after stop) | latency p50 | ms | 3.507 | 3.507 | 3.507 | 1 |
| records_list (after stop) | latency p95 | ms | 6.863 | 6.863 | 6.863 | 1 |
| records_list (after stop) | latency p99 | ms | 7.454 | 7.454 | 7.454 | 1 |
| records_list (before recording) | latency max | ms | 5.082 | 5.082 | 5.082 | 1 |
| records_list (before recording) | latency p50 | ms | 2.439 | 2.439 | 2.439 | 1 |
| records_list (before recording) | latency p95 | ms | 3.074 | 3.074 | 3.074 | 1 |
| records_list (before recording) | latency p99 | ms | 3.215 | 3.215 | 3.215 | 1 |
| records_list (recording) | latency max | ms | 28.482 | 28.482 | 28.482 | 1 |
| records_list (recording) | latency p50 | ms | 2.27 | 2.27 | 2.27 | 1 |
| records_list (recording) | latency p95 | ms | 2.859 | 2.859 | 2.859 | 1 |
| records_list (recording) | latency p99 | ms | 7.292 | 7.292 | 7.292 | 1 |
| whole_run | cgroup_peak | bytes | 615493632 | 615493632 | 615493632 | 1 |
| whole_run | cpu_ms | ms | 22450 | 22450 | 22450 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 16 | 16 | 16 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 108662784 | 108662784 | 108662784 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
