# B-delete (x86_64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:58:15+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 9.821 | 9.821 | 9.821 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.955 | 3.955 | 3.955 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.408 | 9.408 | 9.408 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 9.821 | 9.821 | 9.821 | 1 |
| programs_by_service (before recording) | latency max | ms | 153.53 | 153.53 | 153.53 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.286 | 1.286 | 1.286 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.839 | 1.839 | 1.839 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 153.53 | 153.53 | 153.53 | 1 |
| programs_by_service (recording) | latency max | ms | 6.195 | 6.195 | 6.195 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.586 | 1.586 | 1.586 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.357 | 2.357 | 2.357 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.057 | 3.057 | 3.057 | 1 |
| record_by_id (after stop) | latency max | ms | 489.657 | 489.657 | 489.657 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.563 | 7.563 | 7.563 | 1 |
| record_by_id (after stop) | latency p95 | ms | 77.996 | 77.996 | 77.996 | 1 |
| record_by_id (after stop) | latency p99 | ms | 489.657 | 489.657 | 489.657 | 1 |
| record_by_id (before recording) | latency max | ms | 65.696 | 65.696 | 65.696 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.333 | 2.333 | 2.333 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.221 | 4.221 | 4.221 | 1 |
| record_by_id (before recording) | latency p99 | ms | 65.696 | 65.696 | 65.696 | 1 |
| record_by_id (recording) | latency max | ms | 658.273 | 658.273 | 658.273 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.674 | 2.674 | 2.674 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.171 | 4.171 | 4.171 | 1 |
| record_by_id (recording) | latency p99 | ms | 71.194 | 71.194 | 71.194 | 1 |
| record_delete (recording) | latency max | ms | 215.812 | 215.812 | 215.812 | 1 |
| record_delete (recording) | latency p50 | ms | 13.782 | 13.782 | 13.782 | 1 |
| record_delete (recording) | latency p95 | ms | 136.092 | 136.092 | 136.092 | 1 |
| record_delete (recording) | latency p99 | ms | 215.812 | 215.812 | 215.812 | 1 |
| recording | cgroup_current max | bytes | 799940608 | 799940608 | 799940608 | 1 |
| recording | cgroup_current p50 | bytes | 791621632 | 791621632 | 791621632 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639498 | 639498 | 639498 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 101.845 | 101.845 | 101.845 | 1 |
| recording | start_delay p50 | ms | 37.616 | 37.616 | 37.616 | 1 |
| recording | start_request max | ms | 74.097 | 74.097 | 74.097 | 1 |
| recording | start_request p50 | ms | 9.069 | 9.069 | 9.069 | 1 |
| recording | stop_delay max | ms | 34.182 | 34.182 | 34.182 | 1 |
| recording | stop_delay p50 | ms | -3.123 | -3.123 | -3.123 | 1 |
| recording | stop_request max | ms | 37.346 | 37.346 | 37.346 | 1 |
| recording | stop_request p50 | ms | 3.193 | 3.193 | 3.193 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 86 | 86 | 86 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 356.832 | 356.832 | 356.832 | 1 |
| records_list (after stop) | latency p50 | ms | 122.791 | 122.791 | 122.791 | 1 |
| records_list (after stop) | latency p95 | ms | 295.107 | 295.107 | 295.107 | 1 |
| records_list (after stop) | latency p99 | ms | 356.832 | 356.832 | 356.832 | 1 |
| records_list (before recording) | latency max | ms | 139.531 | 139.531 | 139.531 | 1 |
| records_list (before recording) | latency p50 | ms | 104.47 | 104.47 | 104.47 | 1 |
| records_list (before recording) | latency p95 | ms | 113.79 | 113.79 | 113.79 | 1 |
| records_list (before recording) | latency p99 | ms | 139.531 | 139.531 | 139.531 | 1 |
| records_list (recording) | latency max | ms | 261.1 | 261.1 | 261.1 | 1 |
| records_list (recording) | latency p50 | ms | 104.517 | 104.517 | 104.517 | 1 |
| records_list (recording) | latency p95 | ms | 113.019 | 113.019 | 113.019 | 1 |
| records_list (recording) | latency p99 | ms | 150.126 | 150.126 | 150.126 | 1 |
| whole_run | cgroup_peak | bytes | 848637952 | 848637952 | 848637952 | 1 |
| whole_run | cpu_ms | ms | 140620 | 140620 | 140620 | 1 |
| whole_run | database_file_updates | count | 233 | 233 | 233 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 296308736 | 296308736 | 296308736 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
