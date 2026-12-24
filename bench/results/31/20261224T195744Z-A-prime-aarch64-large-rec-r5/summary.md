# A-prime (aarch64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T19:57:44+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.454 | 4.454 | 4.454 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.102 | 2.102 | 2.102 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.291 | 4.291 | 4.291 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.454 | 4.454 | 4.454 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.969 | 3.969 | 3.969 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.919 | 0.919 | 0.919 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.241 | 1.241 | 1.241 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.969 | 3.969 | 3.969 | 1 |
| programs_by_service (recording) | latency max | ms | 9.229 | 9.229 | 9.229 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.04 | 1.04 | 1.04 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.303 | 1.303 | 1.303 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.69 | 1.69 | 1.69 | 1 |
| record_by_id (after stop) | latency max | ms | 246.588 | 246.588 | 246.588 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.374 | 4.374 | 4.374 | 1 |
| record_by_id (after stop) | latency p95 | ms | 95.11 | 95.11 | 95.11 | 1 |
| record_by_id (after stop) | latency p99 | ms | 246.588 | 246.588 | 246.588 | 1 |
| record_by_id (before recording) | latency max | ms | 169.029 | 169.029 | 169.029 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.305 | 1.305 | 1.305 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.651 | 1.651 | 1.651 | 1 |
| record_by_id (before recording) | latency p99 | ms | 169.029 | 169.029 | 169.029 | 1 |
| record_by_id (recording) | latency max | ms | 962.376 | 962.376 | 962.376 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.412 | 1.412 | 1.412 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.328 | 2.328 | 2.328 | 1 |
| record_by_id (recording) | latency p99 | ms | 163.334 | 163.334 | 163.334 | 1 |
| record_delete (recording) | latency max | ms | 238.092 | 238.092 | 238.092 | 1 |
| record_delete (recording) | latency p50 | ms | 1.819 | 1.819 | 1.819 | 1 |
| record_delete (recording) | latency p95 | ms | 87.815 | 87.815 | 87.815 | 1 |
| record_delete (recording) | latency p99 | ms | 238.092 | 238.092 | 238.092 | 1 |
| recording | cgroup_current max | bytes | 1019441152 | 1019441152 | 1019441152 | 1 |
| recording | cgroup_current p50 | bytes | 915931136 | 915931136 | 915931136 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640893 | 640893 | 640893 | 1 |
| recording | packets p50 | packets | 639498 | 639498 | 639498 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 107.581 | 107.581 | 107.581 | 1 |
| recording | start_delay p50 | ms | 23.12 | 23.12 | 23.12 | 1 |
| recording | start_request max | ms | 100.413 | 100.413 | 100.413 | 1 |
| recording | start_request p50 | ms | 27.092 | 27.092 | 27.092 | 1 |
| recording | stop_delay max | ms | 84.803 | 84.803 | 84.803 | 1 |
| recording | stop_delay p50 | ms | -5.078 | -5.078 | -5.078 | 1 |
| recording | stop_request max | ms | 123.033 | 123.033 | 123.033 | 1 |
| recording | stop_request p50 | ms | 0.358 | 0.358 | 0.358 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 72 | 72 | 72 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 269.574 | 269.574 | 269.574 | 1 |
| records_list (after stop) | latency p50 | ms | 127.338 | 127.338 | 127.338 | 1 |
| records_list (after stop) | latency p95 | ms | 231.439 | 231.439 | 231.439 | 1 |
| records_list (after stop) | latency p99 | ms | 269.574 | 269.574 | 269.574 | 1 |
| records_list (before recording) | latency max | ms | 288.55 | 288.55 | 288.55 | 1 |
| records_list (before recording) | latency p50 | ms | 121.926 | 121.926 | 121.926 | 1 |
| records_list (before recording) | latency p95 | ms | 127.309 | 127.309 | 127.309 | 1 |
| records_list (before recording) | latency p99 | ms | 288.55 | 288.55 | 288.55 | 1 |
| records_list (recording) | latency max | ms | 297.175 | 297.175 | 297.175 | 1 |
| records_list (recording) | latency p50 | ms | 121.585 | 121.585 | 121.585 | 1 |
| records_list (recording) | latency p95 | ms | 125.4 | 125.4 | 125.4 | 1 |
| records_list (recording) | latency p99 | ms | 175.843 | 175.843 | 175.843 | 1 |
| whole_run | cgroup_peak | bytes | 1072574464 | 1072574464 | 1072574464 | 1 |
| whole_run | cpu_ms | ms | 157760 | 157760 | 157760 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 476209152 | 476209152 | 476209152 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
