# B-wal (aarch64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:44:28+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.159 | 11.159 | 11.159 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.343 | 6.343 | 6.343 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.892 | 9.892 | 9.892 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.159 | 11.159 | 11.159 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.047 | 2.047 | 2.047 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.301 | 1.301 | 1.301 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.853 | 1.853 | 1.853 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.047 | 2.047 | 2.047 | 1 |
| programs_by_service (recording) | latency max | ms | 3.13 | 3.13 | 3.13 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.606 | 1.606 | 1.606 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.209 | 2.209 | 2.209 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.618 | 2.618 | 2.618 | 1 |
| record_by_id (after stop) | latency max | ms | 68.303 | 68.303 | 68.303 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.587 | 8.587 | 8.587 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.206 | 14.206 | 14.206 | 1 |
| record_by_id (after stop) | latency p99 | ms | 68.303 | 68.303 | 68.303 | 1 |
| record_by_id (before recording) | latency max | ms | 104.969 | 104.969 | 104.969 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.53 | 2.53 | 2.53 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.979 | 2.979 | 2.979 | 1 |
| record_by_id (before recording) | latency p99 | ms | 104.969 | 104.969 | 104.969 | 1 |
| record_by_id (recording) | latency max | ms | 116.263 | 116.263 | 116.263 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.6 | 2.6 | 2.6 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.408 | 3.408 | 3.408 | 1 |
| record_by_id (recording) | latency p99 | ms | 13.026 | 13.026 | 13.026 | 1 |
| record_delete (recording) | latency max | ms | 139.668 | 139.668 | 139.668 | 1 |
| record_delete (recording) | latency p50 | ms | 11.801 | 11.801 | 11.801 | 1 |
| record_delete (recording) | latency p95 | ms | 126.118 | 126.118 | 126.118 | 1 |
| record_delete (recording) | latency p99 | ms | 139.668 | 139.668 | 139.668 | 1 |
| recording | cgroup_current max | bytes | 815190016 | 815190016 | 815190016 | 1 |
| recording | cgroup_current p50 | bytes | 810889216 | 810889216 | 810889216 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639847 | 639847 | 639847 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 103.695 | 103.695 | 103.695 | 1 |
| recording | start_delay p50 | ms | 25.873 | 25.873 | 25.873 | 1 |
| recording | start_request max | ms | 142.178 | 142.178 | 142.178 | 1 |
| recording | start_request p50 | ms | 9.864 | 9.864 | 9.864 | 1 |
| recording | stop_delay max | ms | 38.987 | 38.987 | 38.987 | 1 |
| recording | stop_delay p50 | ms | -7.526 | -7.526 | -7.526 | 1 |
| recording | stop_request max | ms | 42.44 | 42.44 | 42.44 | 1 |
| recording | stop_request p50 | ms | 0.581 | 0.581 | 0.581 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 235.476 | 235.476 | 235.476 | 1 |
| records_list (after stop) | latency p50 | ms | 111.017 | 111.017 | 111.017 | 1 |
| records_list (after stop) | latency p95 | ms | 163.993 | 163.993 | 163.993 | 1 |
| records_list (after stop) | latency p99 | ms | 235.476 | 235.476 | 235.476 | 1 |
| records_list (before recording) | latency max | ms | 111.724 | 111.724 | 111.724 | 1 |
| records_list (before recording) | latency p50 | ms | 94.576 | 94.576 | 94.576 | 1 |
| records_list (before recording) | latency p95 | ms | 100.521 | 100.521 | 100.521 | 1 |
| records_list (before recording) | latency p99 | ms | 111.724 | 111.724 | 111.724 | 1 |
| records_list (recording) | latency max | ms | 191.601 | 191.601 | 191.601 | 1 |
| records_list (recording) | latency p50 | ms | 94.846 | 94.846 | 94.846 | 1 |
| records_list (recording) | latency p95 | ms | 101.63 | 101.63 | 101.63 | 1 |
| records_list (recording) | latency p99 | ms | 119.224 | 119.224 | 119.224 | 1 |
| whole_run | cgroup_peak | bytes | 876515328 | 876515328 | 876515328 | 1 |
| whole_run | cpu_ms | ms | 131830 | 131830 | 131830 | 1 |
| whole_run | database_file_updates | count | 9 | 9 | 9 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 306065408 | 306065408 | 306065408 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
