# B-wal (aarch64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:12:11+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 130.744 | 130.744 | 130.744 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.152 | 6.152 | 6.152 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.879 | 13.879 | 13.879 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 130.744 | 130.744 | 130.744 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.054 | 2.054 | 2.054 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.223 | 1.223 | 1.223 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.738 | 1.738 | 1.738 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.054 | 2.054 | 2.054 | 1 |
| programs_by_service (recording) | latency max | ms | 7.079 | 7.079 | 7.079 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.492 | 1.492 | 1.492 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.052 | 2.052 | 2.052 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.488 | 2.488 | 2.488 | 1 |
| record_by_id (after stop) | latency max | ms | 131.645 | 131.645 | 131.645 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.661 | 8.661 | 8.661 | 1 |
| record_by_id (after stop) | latency p95 | ms | 40.297 | 40.297 | 40.297 | 1 |
| record_by_id (after stop) | latency p99 | ms | 131.645 | 131.645 | 131.645 | 1 |
| record_by_id (before recording) | latency max | ms | 75.418 | 75.418 | 75.418 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.638 | 2.638 | 2.638 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.226 | 3.226 | 3.226 | 1 |
| record_by_id (before recording) | latency p99 | ms | 75.418 | 75.418 | 75.418 | 1 |
| record_by_id (recording) | latency max | ms | 283.568 | 283.568 | 283.568 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.609 | 2.609 | 2.609 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.208 | 3.208 | 3.208 | 1 |
| record_by_id (recording) | latency p99 | ms | 9.114 | 9.114 | 9.114 | 1 |
| record_delete (recording) | latency max | ms | 129.935 | 129.935 | 129.935 | 1 |
| record_delete (recording) | latency p50 | ms | 10.954 | 10.954 | 10.954 | 1 |
| record_delete (recording) | latency p95 | ms | 61.096 | 61.096 | 61.096 | 1 |
| record_delete (recording) | latency p99 | ms | 129.935 | 129.935 | 129.935 | 1 |
| recording | cgroup_current max | bytes | 867258368 | 867258368 | 867258368 | 1 |
| recording | cgroup_current p50 | bytes | 821166080 | 821166080 | 821166080 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639847 | 639847 | 639847 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 146.767 | 146.767 | 146.767 | 1 |
| recording | start_delay p50 | ms | 23.742 | 23.742 | 23.742 | 1 |
| recording | start_request max | ms | 136.922 | 136.922 | 136.922 | 1 |
| recording | start_request p50 | ms | 8.874 | 8.874 | 8.874 | 1 |
| recording | stop_delay max | ms | 0.716 | 0.716 | 0.716 | 1 |
| recording | stop_delay p50 | ms | -2.965 | -2.965 | -2.965 | 1 |
| recording | stop_request max | ms | 3.159 | 3.159 | 3.159 | 1 |
| recording | stop_request p50 | ms | 0.436 | 0.436 | 0.436 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 234.264 | 234.264 | 234.264 | 1 |
| records_list (after stop) | latency p50 | ms | 107.602 | 107.602 | 107.602 | 1 |
| records_list (after stop) | latency p95 | ms | 152.116 | 152.116 | 152.116 | 1 |
| records_list (after stop) | latency p99 | ms | 234.264 | 234.264 | 234.264 | 1 |
| records_list (before recording) | latency max | ms | 106.513 | 106.513 | 106.513 | 1 |
| records_list (before recording) | latency p50 | ms | 93.763 | 93.763 | 93.763 | 1 |
| records_list (before recording) | latency p95 | ms | 99.276 | 99.276 | 99.276 | 1 |
| records_list (before recording) | latency p99 | ms | 106.513 | 106.513 | 106.513 | 1 |
| records_list (recording) | latency max | ms | 249.132 | 249.132 | 249.132 | 1 |
| records_list (recording) | latency p50 | ms | 93.201 | 93.201 | 93.201 | 1 |
| records_list (recording) | latency p95 | ms | 96.769 | 96.769 | 96.769 | 1 |
| records_list (recording) | latency p99 | ms | 102.47 | 102.47 | 102.47 | 1 |
| whole_run | cgroup_peak | bytes | 892170240 | 892170240 | 892170240 | 1 |
| whole_run | cpu_ms | ms | 128410 | 128410 | 128410 | 1 |
| whole_run | database_file_updates | count | 9 | 9 | 9 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 327897088 | 327897088 | 327897088 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
