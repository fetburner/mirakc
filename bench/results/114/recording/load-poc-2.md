# poc (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T04:13:38+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 16.598 | 16.598 | 16.598 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.206 | 4.206 | 4.206 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.272 | 12.272 | 12.272 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 16.598 | 16.598 | 16.598 | 1 |
| programs_by_service (before recording) | latency max | ms | 27.72 | 27.72 | 27.72 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.601 | 1.601 | 1.601 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.143 | 2.143 | 2.143 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 6.501 | 6.501 | 6.501 | 1 |
| programs_by_service (recording) | latency max | ms | 45.368 | 45.368 | 45.368 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.572 | 1.572 | 1.572 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.205 | 2.205 | 2.205 | 1 |
| programs_by_service (recording) | latency p99 | ms | 9.566 | 9.566 | 9.566 | 1 |
| record_by_id (after stop) | latency max | ms | 12.773 | 12.773 | 12.773 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.768 | 5.768 | 5.768 | 1 |
| record_by_id (after stop) | latency p95 | ms | 11.498 | 11.498 | 11.498 | 1 |
| record_by_id (after stop) | latency p99 | ms | 12.773 | 12.773 | 12.773 | 1 |
| record_by_id (before recording) | latency max | ms | 37.73 | 37.73 | 37.73 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.522 | 1.522 | 1.522 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.488 | 2.488 | 2.488 | 1 |
| record_by_id (before recording) | latency p99 | ms | 10.582 | 10.582 | 10.582 | 1 |
| record_by_id (recording) | latency max | ms | 42.977 | 42.977 | 42.977 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.444 | 1.444 | 1.444 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.324 | 2.324 | 2.324 | 1 |
| record_by_id (recording) | latency p99 | ms | 18.928 | 18.928 | 18.928 | 1 |
| record_delete (recording) | latency max | ms | 36.218 | 36.218 | 36.218 | 1 |
| record_delete (recording) | latency p50 | ms | 2.497 | 2.497 | 2.497 | 1 |
| record_delete (recording) | latency p95 | ms | 35.017 | 35.017 | 35.017 | 1 |
| record_delete (recording) | latency p99 | ms | 36.218 | 36.218 | 36.218 | 1 |
| recording | cgroup_current max | bytes | 583864320 | 583864320 | 583864320 | 1 |
| recording | cgroup_current p50 | bytes | 580935680 | 580935680 | 580935680 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638627 | 638627 | 638627 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 60.141 | 60.141 | 60.141 | 1 |
| recording | start_delay p50 | ms | 39.88 | 39.88 | 39.88 | 1 |
| recording | start_request max | ms | 40.931 | 40.931 | 40.931 | 1 |
| recording | start_request p50 | ms | 11.224 | 11.224 | 11.224 | 1 |
| recording | stop_delay max | ms | -0.321 | -0.321 | -0.321 | 1 |
| recording | stop_delay p50 | ms | -4.58 | -4.58 | -4.58 | 1 |
| recording | stop_request max | ms | 2.817 | 2.817 | 2.817 | 1 |
| recording | stop_request p50 | ms | 0.843 | 0.843 | 0.843 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 124 | 124 | 124 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 31.88 | 31.88 | 31.88 | 1 |
| records_list (after stop) | latency p50 | ms | 19.209 | 19.209 | 19.209 | 1 |
| records_list (after stop) | latency p95 | ms | 25.414 | 25.414 | 25.414 | 1 |
| records_list (after stop) | latency p99 | ms | 31.88 | 31.88 | 31.88 | 1 |
| records_list (before recording) | latency max | ms | 22.029 | 22.029 | 22.029 | 1 |
| records_list (before recording) | latency p50 | ms | 16.458 | 16.458 | 16.458 | 1 |
| records_list (before recording) | latency p95 | ms | 17.634 | 17.634 | 17.634 | 1 |
| records_list (before recording) | latency p99 | ms | 18.489 | 18.489 | 18.489 | 1 |
| records_list (recording) | latency max | ms | 46.298 | 46.298 | 46.298 | 1 |
| records_list (recording) | latency p50 | ms | 16.185 | 16.185 | 16.185 | 1 |
| records_list (recording) | latency p95 | ms | 17.85 | 17.85 | 17.85 | 1 |
| records_list (recording) | latency p99 | ms | 25.785 | 25.785 | 25.785 | 1 |
| whole_run | cgroup_peak | bytes | 602943488 | 602943488 | 602943488 | 1 |
| whole_run | cpu_ms | ms | 37360 | 37360 | 37360 | 1 |
| whole_run | database_file_updates | count | 0 | 0 | 0 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 17 | 17 | 17 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 71647232 | 71647232 | 71647232 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
