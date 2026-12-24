# B-wal (x86_64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:58:01+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 148.18 | 148.18 | 148.18 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.17 | 4.17 | 4.17 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 6.894 | 6.894 | 6.894 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 148.18 | 148.18 | 148.18 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.782 | 2.782 | 2.782 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.1 | 1.1 | 1.1 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.768 | 1.768 | 1.768 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.782 | 2.782 | 2.782 | 1 |
| programs_by_service (recording) | latency max | ms | 4.97 | 4.97 | 4.97 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.346 | 1.346 | 1.346 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.019 | 2.019 | 2.019 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.764 | 2.764 | 2.764 | 1 |
| record_by_id (after stop) | latency max | ms | 20.352 | 20.352 | 20.352 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.969 | 5.969 | 5.969 | 1 |
| record_by_id (after stop) | latency p95 | ms | 8.691 | 8.691 | 8.691 | 1 |
| record_by_id (after stop) | latency p99 | ms | 20.352 | 20.352 | 20.352 | 1 |
| record_by_id (before recording) | latency max | ms | 91.057 | 91.057 | 91.057 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.278 | 2.278 | 2.278 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.666 | 3.666 | 3.666 | 1 |
| record_by_id (before recording) | latency p99 | ms | 91.057 | 91.057 | 91.057 | 1 |
| record_by_id (recording) | latency max | ms | 124.288 | 124.288 | 124.288 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.335 | 2.335 | 2.335 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.723 | 3.723 | 3.723 | 1 |
| record_by_id (recording) | latency p99 | ms | 61.246 | 61.246 | 61.246 | 1 |
| record_delete (recording) | latency max | ms | 90.139 | 90.139 | 90.139 | 1 |
| record_delete (recording) | latency p50 | ms | 4.485 | 4.485 | 4.485 | 1 |
| record_delete (recording) | latency p95 | ms | 68.736 | 68.736 | 68.736 | 1 |
| record_delete (recording) | latency p99 | ms | 90.139 | 90.139 | 90.139 | 1 |
| recording | cgroup_current max | bytes | 851066880 | 851066880 | 851066880 | 1 |
| recording | cgroup_current p50 | bytes | 813219840 | 813219840 | 813219840 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639498 | 639498 | 639498 | 1 |
| recording | packets p50 | packets | 638627 | 638627 | 638627 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 44.064 | 44.064 | 44.064 | 1 |
| recording | start_delay p50 | ms | 26.559 | 26.559 | 26.559 | 1 |
| recording | start_request max | ms | 17.016 | 17.016 | 17.016 | 1 |
| recording | start_request p50 | ms | 4.368 | 4.368 | 4.368 | 1 |
| recording | stop_delay max | ms | 52.626 | 52.626 | 52.626 | 1 |
| recording | stop_delay p50 | ms | -3.475 | -3.475 | -3.475 | 1 |
| recording | stop_request max | ms | 53.217 | 53.217 | 53.217 | 1 |
| recording | stop_request p50 | ms | 0.65 | 0.65 | 0.65 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 152 | 152 | 152 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 238.429 | 238.429 | 238.429 | 1 |
| records_list (after stop) | latency p50 | ms | 122.626 | 122.626 | 122.626 | 1 |
| records_list (after stop) | latency p95 | ms | 221.955 | 221.955 | 221.955 | 1 |
| records_list (after stop) | latency p99 | ms | 238.429 | 238.429 | 238.429 | 1 |
| records_list (before recording) | latency max | ms | 205.655 | 205.655 | 205.655 | 1 |
| records_list (before recording) | latency p50 | ms | 104.819 | 104.819 | 104.819 | 1 |
| records_list (before recording) | latency p95 | ms | 121.249 | 121.249 | 121.249 | 1 |
| records_list (before recording) | latency p99 | ms | 205.655 | 205.655 | 205.655 | 1 |
| records_list (recording) | latency max | ms | 276.143 | 276.143 | 276.143 | 1 |
| records_list (recording) | latency p50 | ms | 107.275 | 107.275 | 107.275 | 1 |
| records_list (recording) | latency p95 | ms | 117.507 | 117.507 | 117.507 | 1 |
| records_list (recording) | latency p99 | ms | 168.711 | 168.711 | 168.711 | 1 |
| schedule_add (after stop) | latency max | ms | 209.287 | 209.287 | 209.287 | 1 |
| schedule_add (after stop) | latency p50 | ms | 5.988 | 5.988 | 5.988 | 1 |
| schedule_add (after stop) | latency p95 | ms | 150.214 | 150.214 | 150.214 | 1 |
| schedule_add (after stop) | latency p99 | ms | 209.287 | 209.287 | 209.287 | 1 |
| schedule_add (before recording) | latency max | ms | 125.523 | 125.523 | 125.523 | 1 |
| schedule_add (before recording) | latency p50 | ms | 3.073 | 3.073 | 3.073 | 1 |
| schedule_add (before recording) | latency p95 | ms | 117.962 | 117.962 | 117.962 | 1 |
| schedule_add (before recording) | latency p99 | ms | 124.812 | 124.812 | 124.812 | 1 |
| schedule_add (recording) | latency max | ms | 203.977 | 203.977 | 203.977 | 1 |
| schedule_add (recording) | latency p50 | ms | 2.008 | 2.008 | 2.008 | 1 |
| schedule_add (recording) | latency p95 | ms | 40.115 | 40.115 | 40.115 | 1 |
| schedule_add (recording) | latency p99 | ms | 139.028 | 139.028 | 139.028 | 1 |
| whole_run | cgroup_peak | bytes | 908615680 | 908615680 | 908615680 | 1 |
| whole_run | cpu_ms | ms | 136250 | 136250 | 136250 | 1 |
| whole_run | database_file_updates | count | 26 | 26 | 26 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 331747328 | 331747328 | 331747328 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
