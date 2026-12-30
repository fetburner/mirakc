# base (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T04:21:49+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 12.883 | 12.883 | 12.883 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.373 | 6.373 | 6.373 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.653 | 12.653 | 12.653 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 12.883 | 12.883 | 12.883 | 1 |
| programs_by_service (before recording) | latency max | ms | 34.507 | 34.507 | 34.507 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.661 | 1.661 | 1.661 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.141 | 2.141 | 2.141 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.903 | 3.903 | 3.903 | 1 |
| programs_by_service (recording) | latency max | ms | 30.998 | 30.998 | 30.998 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.654 | 1.654 | 1.654 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.268 | 2.268 | 2.268 | 1 |
| programs_by_service (recording) | latency p99 | ms | 12.232 | 12.232 | 12.232 | 1 |
| record_by_id (after stop) | latency max | ms | 27.03 | 27.03 | 27.03 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.943 | 5.943 | 5.943 | 1 |
| record_by_id (after stop) | latency p95 | ms | 12.14 | 12.14 | 12.14 | 1 |
| record_by_id (after stop) | latency p99 | ms | 27.03 | 27.03 | 27.03 | 1 |
| record_by_id (before recording) | latency max | ms | 25.743 | 25.743 | 25.743 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.512 | 1.512 | 1.512 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.367 | 2.367 | 2.367 | 1 |
| record_by_id (before recording) | latency p99 | ms | 21.005 | 21.005 | 21.005 | 1 |
| record_by_id (recording) | latency max | ms | 38.695 | 38.695 | 38.695 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.573 | 1.573 | 1.573 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.584 | 2.584 | 2.584 | 1 |
| record_by_id (recording) | latency p99 | ms | 20.47 | 20.47 | 20.47 | 1 |
| record_delete (recording) | latency max | ms | 38.074 | 38.074 | 38.074 | 1 |
| record_delete (recording) | latency p50 | ms | 2.362 | 2.362 | 2.362 | 1 |
| record_delete (recording) | latency p95 | ms | 37.328 | 37.328 | 37.328 | 1 |
| record_delete (recording) | latency p99 | ms | 38.074 | 38.074 | 38.074 | 1 |
| recording | cgroup_current max | bytes | 580169728 | 580169728 | 580169728 | 1 |
| recording | cgroup_current p50 | bytes | 579393536 | 579393536 | 579393536 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638453 | 638453 | 638453 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 70.122 | 70.122 | 70.122 | 1 |
| recording | start_delay p50 | ms | 34.118 | 34.118 | 34.118 | 1 |
| recording | start_request max | ms | 40.105 | 40.105 | 40.105 | 1 |
| recording | start_request p50 | ms | 6.874 | 6.874 | 6.874 | 1 |
| recording | stop_delay max | ms | -2.229 | -2.229 | -2.229 | 1 |
| recording | stop_delay p50 | ms | -9.534 | -9.534 | -9.534 | 1 |
| recording | stop_request max | ms | 2.948 | 2.948 | 2.948 | 1 |
| recording | stop_request p50 | ms | 1.308 | 1.308 | 1.308 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 42.511 | 42.511 | 42.511 | 1 |
| records_list (after stop) | latency p50 | ms | 21.196 | 21.196 | 21.196 | 1 |
| records_list (after stop) | latency p95 | ms | 28.946 | 28.946 | 28.946 | 1 |
| records_list (after stop) | latency p99 | ms | 42.511 | 42.511 | 42.511 | 1 |
| records_list (before recording) | latency max | ms | 33.02 | 33.02 | 33.02 | 1 |
| records_list (before recording) | latency p50 | ms | 16.585 | 16.585 | 16.585 | 1 |
| records_list (before recording) | latency p95 | ms | 18.545 | 18.545 | 18.545 | 1 |
| records_list (before recording) | latency p99 | ms | 23.305 | 23.305 | 23.305 | 1 |
| records_list (recording) | latency max | ms | 41.002 | 41.002 | 41.002 | 1 |
| records_list (recording) | latency p50 | ms | 16.48 | 16.48 | 16.48 | 1 |
| records_list (recording) | latency p95 | ms | 18.817 | 18.817 | 18.817 | 1 |
| records_list (recording) | latency p99 | ms | 28.568 | 28.568 | 28.568 | 1 |
| whole_run | cgroup_peak | bytes | 603185152 | 603185152 | 603185152 | 1 |
| whole_run | cpu_ms | ms | 38940 | 38940 | 38940 | 1 |
| whole_run | database_file_updates | count | 0 | 0 | 0 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 17 | 17 | 17 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 71749632 | 71749632 | 71749632 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
