# B-delete (x86_64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:50:10+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 170.748 | 170.748 | 170.748 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.056 | 7.056 | 7.056 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 18.974 | 18.974 | 18.974 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 170.748 | 170.748 | 170.748 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.149 | 3.149 | 3.149 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.529 | 1.529 | 1.529 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.453 | 2.453 | 2.453 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.149 | 3.149 | 3.149 | 1 |
| programs_by_service (recording) | latency max | ms | 7.368 | 7.368 | 7.368 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.776 | 1.776 | 1.776 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.295 | 3.295 | 3.295 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.977 | 4.977 | 4.977 | 1 |
| record_by_id (after stop) | latency max | ms | 120.684 | 120.684 | 120.684 | 1 |
| record_by_id (after stop) | latency p50 | ms | 9.84 | 9.84 | 9.84 | 1 |
| record_by_id (after stop) | latency p95 | ms | 19.889 | 19.889 | 19.889 | 1 |
| record_by_id (after stop) | latency p99 | ms | 120.684 | 120.684 | 120.684 | 1 |
| record_by_id (before recording) | latency max | ms | 13.362 | 13.362 | 13.362 | 1 |
| record_by_id (before recording) | latency p50 | ms | 4.462 | 4.462 | 4.462 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.779 | 5.779 | 5.779 | 1 |
| record_by_id (before recording) | latency p99 | ms | 13.362 | 13.362 | 13.362 | 1 |
| record_by_id (recording) | latency max | ms | 310.667 | 310.667 | 310.667 | 1 |
| record_by_id (recording) | latency p50 | ms | 4.686 | 4.686 | 4.686 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.447 | 6.447 | 6.447 | 1 |
| record_by_id (recording) | latency p99 | ms | 20.976 | 20.976 | 20.976 | 1 |
| record_delete (recording) | latency max | ms | 185.799 | 185.799 | 185.799 | 1 |
| record_delete (recording) | latency p50 | ms | 8.477 | 8.477 | 8.477 | 1 |
| record_delete (recording) | latency p95 | ms | 98.449 | 98.449 | 98.449 | 1 |
| record_delete (recording) | latency p99 | ms | 185.799 | 185.799 | 185.799 | 1 |
| recording | cgroup_current max | bytes | 1013293056 | 1013293056 | 1013293056 | 1 |
| recording | cgroup_current p50 | bytes | 1000419328 | 1000419328 | 1000419328 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641590 | 641590 | 641590 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 96.66 | 96.66 | 96.66 | 1 |
| recording | start_delay p50 | ms | 39.6 | 39.6 | 39.6 | 1 |
| recording | start_request max | ms | 204.141 | 204.141 | 204.141 | 1 |
| recording | start_request p50 | ms | 10.012 | 10.012 | 10.012 | 1 |
| recording | stop_delay max | ms | 85.112 | 85.112 | 85.112 | 1 |
| recording | stop_delay p50 | ms | -2.401 | -2.401 | -2.401 | 1 |
| recording | stop_request max | ms | 88.198 | 88.198 | 88.198 | 1 |
| recording | stop_request p50 | ms | 3.143 | 3.143 | 3.143 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 72 | 72 | 72 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 376.119 | 376.119 | 376.119 | 1 |
| records_list (after stop) | latency p50 | ms | 166.415 | 166.415 | 166.415 | 1 |
| records_list (after stop) | latency p95 | ms | 303.781 | 303.781 | 303.781 | 1 |
| records_list (after stop) | latency p99 | ms | 376.119 | 376.119 | 376.119 | 1 |
| records_list (before recording) | latency max | ms | 234.027 | 234.027 | 234.027 | 1 |
| records_list (before recording) | latency p50 | ms | 139.879 | 139.879 | 139.879 | 1 |
| records_list (before recording) | latency p95 | ms | 177.58 | 177.58 | 177.58 | 1 |
| records_list (before recording) | latency p99 | ms | 234.027 | 234.027 | 234.027 | 1 |
| records_list (recording) | latency max | ms | 230.297 | 230.297 | 230.297 | 1 |
| records_list (recording) | latency p50 | ms | 143.289 | 143.289 | 143.289 | 1 |
| records_list (recording) | latency p95 | ms | 159.12 | 159.12 | 159.12 | 1 |
| records_list (recording) | latency p99 | ms | 215.49 | 215.49 | 215.49 | 1 |
| whole_run | cgroup_peak | bytes | 1055027200 | 1055027200 | 1055027200 | 1 |
| whole_run | cpu_ms | ms | 157580 | 157580 | 157580 | 1 |
| whole_run | database_file_updates | count | 225 | 225 | 225 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 552071168 | 552071168 | 552071168 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
