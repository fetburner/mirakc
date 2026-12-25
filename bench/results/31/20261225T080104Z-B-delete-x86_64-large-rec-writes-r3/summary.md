# B-delete (x86_64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:01:04+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 124.401 | 124.401 | 124.401 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.385 | 2.385 | 2.385 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 100.327 | 100.327 | 100.327 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 124.401 | 124.401 | 124.401 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.419 | 1.419 | 1.419 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.869 | 0.869 | 0.869 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.311 | 1.311 | 1.311 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.397 | 1.397 | 1.397 | 1 |
| programs_by_service (recording) | latency max | ms | 5.894 | 5.894 | 5.894 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.077 | 1.077 | 1.077 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.465 | 1.465 | 1.465 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.841 | 1.841 | 1.841 | 1 |
| record_by_id (after stop) | latency max | ms | 12.932 | 12.932 | 12.932 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.916 | 4.916 | 4.916 | 1 |
| record_by_id (after stop) | latency p95 | ms | 9.53 | 9.53 | 9.53 | 1 |
| record_by_id (after stop) | latency p99 | ms | 12.932 | 12.932 | 12.932 | 1 |
| record_by_id (before recording) | latency max | ms | 92.38 | 92.38 | 92.38 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.771 | 1.771 | 1.771 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.251 | 3.251 | 3.251 | 1 |
| record_by_id (before recording) | latency p99 | ms | 9.57 | 9.57 | 9.57 | 1 |
| record_by_id (recording) | latency max | ms | 256.264 | 256.264 | 256.264 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.996 | 1.996 | 1.996 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.924 | 3.924 | 3.924 | 1 |
| record_by_id (recording) | latency p99 | ms | 91.706 | 91.706 | 91.706 | 1 |
| record_delete (recording) | latency max | ms | 78.503 | 78.503 | 78.503 | 1 |
| record_delete (recording) | latency p50 | ms | 12.892 | 12.892 | 12.892 | 1 |
| record_delete (recording) | latency p95 | ms | 73.513 | 73.513 | 73.513 | 1 |
| record_delete (recording) | latency p99 | ms | 78.503 | 78.503 | 78.503 | 1 |
| recording | cgroup_current max | bytes | 839340032 | 839340032 | 839340032 | 1 |
| recording | cgroup_current p50 | bytes | 829292544 | 829292544 | 829292544 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640370 | 640370 | 640370 | 1 |
| recording | packets p50 | packets | 638540 | 638540 | 638540 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 55.377 | 55.377 | 55.377 | 1 |
| recording | start_delay p50 | ms | 22.561 | 22.561 | 22.561 | 1 |
| recording | start_request max | ms | 124.715 | 124.715 | 124.715 | 1 |
| recording | start_request p50 | ms | 8.935 | 8.935 | 8.935 | 1 |
| recording | stop_delay max | ms | 10.859 | 10.859 | 10.859 | 1 |
| recording | stop_delay p50 | ms | -6.886 | -6.886 | -6.886 | 1 |
| recording | stop_request max | ms | 18.692 | 18.692 | 18.692 | 1 |
| recording | stop_request p50 | ms | 1.825 | 1.825 | 1.825 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 74 | 74 | 74 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 240.744 | 240.744 | 240.744 | 1 |
| records_list (after stop) | latency p50 | ms | 103.63 | 103.63 | 103.63 | 1 |
| records_list (after stop) | latency p95 | ms | 181.756 | 181.756 | 181.756 | 1 |
| records_list (after stop) | latency p99 | ms | 240.744 | 240.744 | 240.744 | 1 |
| records_list (before recording) | latency max | ms | 179.318 | 179.318 | 179.318 | 1 |
| records_list (before recording) | latency p50 | ms | 87.927 | 87.927 | 87.927 | 1 |
| records_list (before recording) | latency p95 | ms | 92.966 | 92.966 | 92.966 | 1 |
| records_list (before recording) | latency p99 | ms | 161.275 | 161.275 | 161.275 | 1 |
| records_list (recording) | latency max | ms | 1282.203 | 1282.203 | 1282.203 | 1 |
| records_list (recording) | latency p50 | ms | 89.192 | 89.192 | 89.192 | 1 |
| records_list (recording) | latency p95 | ms | 101.666 | 101.666 | 101.666 | 1 |
| records_list (recording) | latency p99 | ms | 176.635 | 176.635 | 176.635 | 1 |
| schedule_add (after stop) | latency max | ms | 106.089 | 106.089 | 106.089 | 1 |
| schedule_add (after stop) | latency p50 | ms | 4.82 | 4.82 | 4.82 | 1 |
| schedule_add (after stop) | latency p95 | ms | 105.014 | 105.014 | 105.014 | 1 |
| schedule_add (after stop) | latency p99 | ms | 106.089 | 106.089 | 106.089 | 1 |
| schedule_add (before recording) | latency max | ms | 113.395 | 113.395 | 113.395 | 1 |
| schedule_add (before recording) | latency p50 | ms | 18.484 | 18.484 | 18.484 | 1 |
| schedule_add (before recording) | latency p95 | ms | 20.042 | 20.042 | 20.042 | 1 |
| schedule_add (before recording) | latency p99 | ms | 112.799 | 112.799 | 112.799 | 1 |
| schedule_add (recording) | latency max | ms | 273.767 | 273.767 | 273.767 | 1 |
| schedule_add (recording) | latency p50 | ms | 19.367 | 19.367 | 19.367 | 1 |
| schedule_add (recording) | latency p95 | ms | 25.441 | 25.441 | 25.441 | 1 |
| schedule_add (recording) | latency p99 | ms | 179.228 | 179.228 | 179.228 | 1 |
| whole_run | cgroup_peak | bytes | 895021056 | 895021056 | 895021056 | 1 |
| whole_run | cpu_ms | ms | 125830 | 125830 | 125830 | 1 |
| whole_run | database_file_updates | count | 1316 | 1316 | 1316 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 327991296 | 327991296 | 327991296 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
