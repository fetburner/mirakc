# base (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T04:27:17+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 17.125 | 17.125 | 17.125 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.836 | 4.836 | 4.836 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 16.082 | 16.082 | 16.082 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 17.125 | 17.125 | 17.125 | 1 |
| programs_by_service (before recording) | latency max | ms | 17.14 | 17.14 | 17.14 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.618 | 1.618 | 1.618 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.038 | 2.038 | 2.038 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 13.397 | 13.397 | 13.397 | 1 |
| programs_by_service (recording) | latency max | ms | 41.632 | 41.632 | 41.632 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.659 | 1.659 | 1.659 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.322 | 2.322 | 2.322 | 1 |
| programs_by_service (recording) | latency p99 | ms | 10.174 | 10.174 | 10.174 | 1 |
| record_by_id (after stop) | latency max | ms | 26.785 | 26.785 | 26.785 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.229 | 6.229 | 6.229 | 1 |
| record_by_id (after stop) | latency p95 | ms | 15.778 | 15.778 | 15.778 | 1 |
| record_by_id (after stop) | latency p99 | ms | 26.785 | 26.785 | 26.785 | 1 |
| record_by_id (before recording) | latency max | ms | 19.547 | 19.547 | 19.547 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.49 | 1.49 | 1.49 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.27 | 2.27 | 2.27 | 1 |
| record_by_id (before recording) | latency p99 | ms | 11.096 | 11.096 | 11.096 | 1 |
| record_by_id (recording) | latency max | ms | 27.505 | 27.505 | 27.505 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.638 | 1.638 | 1.638 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.671 | 2.671 | 2.671 | 1 |
| record_by_id (recording) | latency p99 | ms | 16.697 | 16.697 | 16.697 | 1 |
| record_delete (recording) | latency max | ms | 46.624 | 46.624 | 46.624 | 1 |
| record_delete (recording) | latency p50 | ms | 2.491 | 2.491 | 2.491 | 1 |
| record_delete (recording) | latency p95 | ms | 37.809 | 37.809 | 37.809 | 1 |
| record_delete (recording) | latency p99 | ms | 46.624 | 46.624 | 46.624 | 1 |
| recording | cgroup_current max | bytes | 584544256 | 584544256 | 584544256 | 1 |
| recording | cgroup_current p50 | bytes | 581623808 | 581623808 | 581623808 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638453 | 638453 | 638453 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 81.128 | 81.128 | 81.128 | 1 |
| recording | start_delay p50 | ms | 41.017 | 41.017 | 41.017 | 1 |
| recording | start_request max | ms | 54.5 | 54.5 | 54.5 | 1 |
| recording | start_request p50 | ms | 7.657 | 7.657 | 7.657 | 1 |
| recording | stop_delay max | ms | -0.667 | -0.667 | -0.667 | 1 |
| recording | stop_delay p50 | ms | -9.561 | -9.561 | -9.561 | 1 |
| recording | stop_request max | ms | 3.089 | 3.089 | 3.089 | 1 |
| recording | stop_request p50 | ms | 0.682 | 0.682 | 0.682 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 20 | 20 | 20 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 40.62 | 40.62 | 40.62 | 1 |
| records_list (after stop) | latency p50 | ms | 19.935 | 19.935 | 19.935 | 1 |
| records_list (after stop) | latency p95 | ms | 26.145 | 26.145 | 26.145 | 1 |
| records_list (after stop) | latency p99 | ms | 40.62 | 40.62 | 40.62 | 1 |
| records_list (before recording) | latency max | ms | 36.412 | 36.412 | 36.412 | 1 |
| records_list (before recording) | latency p50 | ms | 16.684 | 16.684 | 16.684 | 1 |
| records_list (before recording) | latency p95 | ms | 18.498 | 18.498 | 18.498 | 1 |
| records_list (before recording) | latency p99 | ms | 23.199 | 23.199 | 23.199 | 1 |
| records_list (recording) | latency max | ms | 62.207 | 62.207 | 62.207 | 1 |
| records_list (recording) | latency p50 | ms | 16.544 | 16.544 | 16.544 | 1 |
| records_list (recording) | latency p95 | ms | 18.765 | 18.765 | 18.765 | 1 |
| records_list (recording) | latency p99 | ms | 38.458 | 38.458 | 38.458 | 1 |
| whole_run | cgroup_peak | bytes | 604348416 | 604348416 | 604348416 | 1 |
| whole_run | cpu_ms | ms | 38820 | 38820 | 38820 | 1 |
| whole_run | database_file_updates | count | 0 | 0 | 0 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 17 | 17 | 17 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 72507392 | 72507392 | 72507392 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
