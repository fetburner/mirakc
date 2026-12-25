# B-wal (x86_64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:46:08+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 149.614 | 149.614 | 149.614 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.247 | 3.247 | 3.247 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 6.532 | 6.532 | 6.532 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 149.614 | 149.614 | 149.614 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.791 | 1.791 | 1.791 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.018 | 1.018 | 1.018 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.566 | 1.566 | 1.566 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.791 | 1.791 | 1.791 | 1 |
| programs_by_service (recording) | latency max | ms | 3.179 | 3.179 | 3.179 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.242 | 1.242 | 1.242 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.788 | 1.788 | 1.788 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.284 | 2.284 | 2.284 | 1 |
| record_by_id (after stop) | latency max | ms | 14.195 | 14.195 | 14.195 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.878 | 6.878 | 6.878 | 1 |
| record_by_id (after stop) | latency p95 | ms | 10.001 | 10.001 | 10.001 | 1 |
| record_by_id (after stop) | latency p99 | ms | 14.195 | 14.195 | 14.195 | 1 |
| record_by_id (before recording) | latency max | ms | 24.342 | 24.342 | 24.342 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.045 | 2.045 | 2.045 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.028 | 3.028 | 3.028 | 1 |
| record_by_id (before recording) | latency p99 | ms | 24.342 | 24.342 | 24.342 | 1 |
| record_by_id (recording) | latency max | ms | 235.858 | 235.858 | 235.858 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.235 | 2.235 | 2.235 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.975 | 2.975 | 2.975 | 1 |
| record_by_id (recording) | latency p99 | ms | 82.986 | 82.986 | 82.986 | 1 |
| record_delete (recording) | latency max | ms | 272.164 | 272.164 | 272.164 | 1 |
| record_delete (recording) | latency p50 | ms | 2.961 | 2.961 | 2.961 | 1 |
| record_delete (recording) | latency p95 | ms | 104.897 | 104.897 | 104.897 | 1 |
| record_delete (recording) | latency p99 | ms | 272.164 | 272.164 | 272.164 | 1 |
| recording | cgroup_current max | bytes | 841715712 | 841715712 | 841715712 | 1 |
| recording | cgroup_current p50 | bytes | 830787584 | 830787584 | 830787584 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638976 | 638976 | 638976 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 43.892 | 43.892 | 43.892 | 1 |
| recording | start_delay p50 | ms | 25.787 | 25.787 | 25.787 | 1 |
| recording | start_request max | ms | 16.906 | 16.906 | 16.906 | 1 |
| recording | start_request p50 | ms | 5.794 | 5.794 | 5.794 | 1 |
| recording | stop_delay max | ms | 60.453 | 60.453 | 60.453 | 1 |
| recording | stop_delay p50 | ms | -3.476 | -3.476 | -3.476 | 1 |
| recording | stop_request max | ms | 79.367 | 79.367 | 79.367 | 1 |
| recording | stop_request p50 | ms | 0.411 | 0.411 | 0.411 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 335.434 | 335.434 | 335.434 | 1 |
| records_list (after stop) | latency p50 | ms | 126.324 | 126.324 | 126.324 | 1 |
| records_list (after stop) | latency p95 | ms | 225.117 | 225.117 | 225.117 | 1 |
| records_list (after stop) | latency p99 | ms | 335.434 | 335.434 | 335.434 | 1 |
| records_list (before recording) | latency max | ms | 154.002 | 154.002 | 154.002 | 1 |
| records_list (before recording) | latency p50 | ms | 110.928 | 110.928 | 110.928 | 1 |
| records_list (before recording) | latency p95 | ms | 116.897 | 116.897 | 116.897 | 1 |
| records_list (before recording) | latency p99 | ms | 154.002 | 154.002 | 154.002 | 1 |
| records_list (recording) | latency max | ms | 258.642 | 258.642 | 258.642 | 1 |
| records_list (recording) | latency p50 | ms | 111.879 | 111.879 | 111.879 | 1 |
| records_list (recording) | latency p95 | ms | 115.429 | 115.429 | 115.429 | 1 |
| records_list (recording) | latency p99 | ms | 153.083 | 153.083 | 153.083 | 1 |
| whole_run | cgroup_peak | bytes | 911691776 | 911691776 | 911691776 | 1 |
| whole_run | cpu_ms | ms | 140030 | 140030 | 140030 | 1 |
| whole_run | database_file_updates | count | 9 | 9 | 9 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 325160960 | 325160960 | 325160960 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
