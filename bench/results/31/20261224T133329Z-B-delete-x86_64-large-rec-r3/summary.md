# B-delete (x86_64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:33:29+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.173 | 10.173 | 10.173 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.446 | 2.446 | 2.446 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.061 | 5.061 | 5.061 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.173 | 10.173 | 10.173 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.466 | 3.466 | 3.466 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.042 | 1.042 | 1.042 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.434 | 2.434 | 2.434 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.09 | 3.09 | 3.09 | 1 |
| programs_by_service (recording) | latency max | ms | 5.516 | 5.516 | 5.516 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.199 | 1.199 | 1.199 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.523 | 1.523 | 1.523 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.534 | 2.534 | 2.534 | 1 |
| record_by_id (after stop) | latency max | ms | 96.75 | 96.75 | 96.75 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.971 | 4.971 | 4.971 | 1 |
| record_by_id (after stop) | latency p95 | ms | 8.231 | 8.231 | 8.231 | 1 |
| record_by_id (after stop) | latency p99 | ms | 96.75 | 96.75 | 96.75 | 1 |
| record_by_id (before recording) | latency max | ms | 34.761 | 34.761 | 34.761 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.258 | 2.258 | 2.258 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.809 | 3.809 | 3.809 | 1 |
| record_by_id (before recording) | latency p99 | ms | 5.708 | 5.708 | 5.708 | 1 |
| record_by_id (recording) | latency max | ms | 59.61 | 59.61 | 59.61 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.494 | 2.494 | 2.494 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.339 | 3.339 | 3.339 | 1 |
| record_by_id (recording) | latency p99 | ms | 10.019 | 10.019 | 10.019 | 1 |
| record_delete (recording) | latency max | ms | 124.855 | 124.855 | 124.855 | 1 |
| record_delete (recording) | latency p50 | ms | 4.293 | 4.293 | 4.293 | 1 |
| record_delete (recording) | latency p95 | ms | 49.425 | 49.425 | 49.425 | 1 |
| record_delete (recording) | latency p99 | ms | 124.855 | 124.855 | 124.855 | 1 |
| recording | cgroup_current max | bytes | 1007017984 | 1007017984 | 1007017984 | 1 |
| recording | cgroup_current p50 | bytes | 987361280 | 987361280 | 987361280 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 60.581 | 60.581 | 60.581 | 1 |
| recording | start_delay p50 | ms | 25.324 | 25.324 | 25.324 | 1 |
| recording | start_request max | ms | 107.227 | 107.227 | 107.227 | 1 |
| recording | start_request p50 | ms | 7.024 | 7.024 | 7.024 | 1 |
| recording | stop_delay max | ms | 7.37 | 7.37 | 7.37 | 1 |
| recording | stop_delay p50 | ms | -6.502 | -6.502 | -6.502 | 1 |
| recording | stop_request max | ms | 8.73 | 8.73 | 8.73 | 1 |
| recording | stop_request p50 | ms | 1.264 | 1.264 | 1.264 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 248.157 | 248.157 | 248.157 | 1 |
| records_list (after stop) | latency p50 | ms | 95.315 | 95.315 | 95.315 | 1 |
| records_list (after stop) | latency p95 | ms | 126.391 | 126.391 | 126.391 | 1 |
| records_list (after stop) | latency p99 | ms | 248.157 | 248.157 | 248.157 | 1 |
| records_list (before recording) | latency max | ms | 121.139 | 121.139 | 121.139 | 1 |
| records_list (before recording) | latency p50 | ms | 80.949 | 80.949 | 80.949 | 1 |
| records_list (before recording) | latency p95 | ms | 96.664 | 96.664 | 96.664 | 1 |
| records_list (before recording) | latency p99 | ms | 98.053 | 98.053 | 98.053 | 1 |
| records_list (recording) | latency max | ms | 125.78 | 125.78 | 125.78 | 1 |
| records_list (recording) | latency p50 | ms | 82.169 | 82.169 | 82.169 | 1 |
| records_list (recording) | latency p95 | ms | 88.119 | 88.119 | 88.119 | 1 |
| records_list (recording) | latency p99 | ms | 108.498 | 108.498 | 108.498 | 1 |
| whole_run | cgroup_peak | bytes | 1055789056 | 1055789056 | 1055789056 | 1 |
| whole_run | cpu_ms | ms | 126730 | 126730 | 126730 | 1 |
| whole_run | database_file_updates | count | 207 | 207 | 207 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 494755840 | 494755840 | 494755840 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
