# B-delete (aarch64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:00:14+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 140.132 | 140.132 | 140.132 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.561 | 6.561 | 6.561 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.434 | 11.434 | 11.434 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 140.132 | 140.132 | 140.132 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.625 | 2.625 | 2.625 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.455 | 1.455 | 1.455 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.337 | 2.337 | 2.337 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.625 | 2.625 | 2.625 | 1 |
| programs_by_service (recording) | latency max | ms | 4.807 | 4.807 | 4.807 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.804 | 1.804 | 1.804 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.54 | 2.54 | 2.54 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.121 | 3.121 | 3.121 | 1 |
| record_by_id (after stop) | latency max | ms | 147.126 | 147.126 | 147.126 | 1 |
| record_by_id (after stop) | latency p50 | ms | 9.564 | 9.564 | 9.564 | 1 |
| record_by_id (after stop) | latency p95 | ms | 74.699 | 74.699 | 74.699 | 1 |
| record_by_id (after stop) | latency p99 | ms | 147.126 | 147.126 | 147.126 | 1 |
| record_by_id (before recording) | latency max | ms | 72.906 | 72.906 | 72.906 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.792 | 2.792 | 2.792 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.232 | 5.232 | 5.232 | 1 |
| record_by_id (before recording) | latency p99 | ms | 72.906 | 72.906 | 72.906 | 1 |
| record_by_id (recording) | latency max | ms | 149.185 | 149.185 | 149.185 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.049 | 3.049 | 3.049 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.656 | 6.656 | 6.656 | 1 |
| record_by_id (recording) | latency p99 | ms | 60.205 | 60.205 | 60.205 | 1 |
| record_delete (recording) | latency max | ms | 143.389 | 143.389 | 143.389 | 1 |
| record_delete (recording) | latency p50 | ms | 16.591 | 16.591 | 16.591 | 1 |
| record_delete (recording) | latency p95 | ms | 135.956 | 135.956 | 135.956 | 1 |
| record_delete (recording) | latency p99 | ms | 143.389 | 143.389 | 143.389 | 1 |
| recording | cgroup_current max | bytes | 828440576 | 828440576 | 828440576 | 1 |
| recording | cgroup_current p50 | bytes | 811208704 | 811208704 | 811208704 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644204 | 644204 | 644204 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 159.936 | 159.936 | 159.936 | 1 |
| recording | start_delay p50 | ms | 28.886 | 28.886 | 28.886 | 1 |
| recording | start_request max | ms | 150.034 | 150.034 | 150.034 | 1 |
| recording | start_request p50 | ms | 9.437 | 9.437 | 9.437 | 1 |
| recording | stop_delay max | ms | 417.81 | 417.81 | 417.81 | 1 |
| recording | stop_delay p50 | ms | -5.877 | -5.877 | -5.877 | 1 |
| recording | stop_request max | ms | 429.97 | 429.97 | 429.97 | 1 |
| recording | stop_request p50 | ms | 3.797 | 3.797 | 3.797 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 84 | 84 | 84 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 439.885 | 439.885 | 439.885 | 1 |
| records_list (after stop) | latency p50 | ms | 119.504 | 119.504 | 119.504 | 1 |
| records_list (after stop) | latency p95 | ms | 151.408 | 151.408 | 151.408 | 1 |
| records_list (after stop) | latency p99 | ms | 439.885 | 439.885 | 439.885 | 1 |
| records_list (before recording) | latency max | ms | 123.249 | 123.249 | 123.249 | 1 |
| records_list (before recording) | latency p50 | ms | 101.303 | 101.303 | 101.303 | 1 |
| records_list (before recording) | latency p95 | ms | 108.163 | 108.163 | 108.163 | 1 |
| records_list (before recording) | latency p99 | ms | 123.249 | 123.249 | 123.249 | 1 |
| records_list (recording) | latency max | ms | 231.984 | 231.984 | 231.984 | 1 |
| records_list (recording) | latency p50 | ms | 100.17 | 100.17 | 100.17 | 1 |
| records_list (recording) | latency p95 | ms | 106.022 | 106.022 | 106.022 | 1 |
| records_list (recording) | latency p99 | ms | 176.968 | 176.968 | 176.968 | 1 |
| whole_run | cgroup_peak | bytes | 873820160 | 873820160 | 873820160 | 1 |
| whole_run | cpu_ms | ms | 138490 | 138490 | 138490 | 1 |
| whole_run | database_file_updates | count | 255 | 255 | 255 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 330342400 | 330342400 | 330342400 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
