# A-prime (aarch64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:59:55+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.438 | 4.438 | 4.438 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.126 | 2.126 | 2.126 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.363 | 4.363 | 4.363 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.438 | 4.438 | 4.438 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.22 | 4.22 | 4.22 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.831 | 0.831 | 0.831 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.008 | 1.008 | 1.008 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.22 | 4.22 | 4.22 | 1 |
| programs_by_service (recording) | latency max | ms | 9.304 | 9.304 | 9.304 | 1 |
| programs_by_service (recording) | latency p50 | ms | 0.955 | 0.955 | 0.955 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.228 | 1.228 | 1.228 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.923 | 4.923 | 4.923 | 1 |
| record_by_id (after stop) | latency max | ms | 261.236 | 261.236 | 261.236 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.457 | 4.457 | 4.457 | 1 |
| record_by_id (after stop) | latency p95 | ms | 92.29 | 92.29 | 92.29 | 1 |
| record_by_id (after stop) | latency p99 | ms | 261.236 | 261.236 | 261.236 | 1 |
| record_by_id (before recording) | latency max | ms | 297.319 | 297.319 | 297.319 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.201 | 1.201 | 1.201 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.198 | 5.198 | 5.198 | 1 |
| record_by_id (before recording) | latency p99 | ms | 297.319 | 297.319 | 297.319 | 1 |
| record_by_id (recording) | latency max | ms | 444.111 | 444.111 | 444.111 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.215 | 1.215 | 1.215 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.438 | 5.438 | 5.438 | 1 |
| record_by_id (recording) | latency p99 | ms | 139.179 | 139.179 | 139.179 | 1 |
| record_delete (recording) | latency max | ms | 301.008 | 301.008 | 301.008 | 1 |
| record_delete (recording) | latency p50 | ms | 2.336 | 2.336 | 2.336 | 1 |
| record_delete (recording) | latency p95 | ms | 101.704 | 101.704 | 101.704 | 1 |
| record_delete (recording) | latency p99 | ms | 301.008 | 301.008 | 301.008 | 1 |
| recording | cgroup_current max | bytes | 1070235648 | 1070235648 | 1070235648 | 1 |
| recording | cgroup_current p50 | bytes | 999473152 | 999473152 | 999473152 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640370 | 640370 | 640370 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 28.593 | 28.593 | 28.593 | 1 |
| recording | start_delay p50 | ms | 18.918 | 18.918 | 18.918 | 1 |
| recording | start_request max | ms | 94.539 | 94.539 | 94.539 | 1 |
| recording | start_request p50 | ms | 16.943 | 16.943 | 16.943 | 1 |
| recording | stop_delay max | ms | 79.749 | 79.749 | 79.749 | 1 |
| recording | stop_delay p50 | ms | -3.35 | -3.35 | -3.35 | 1 |
| recording | stop_request max | ms | 80.94 | 80.94 | 80.94 | 1 |
| recording | stop_request p50 | ms | 0.166 | 0.166 | 0.166 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 246.875 | 246.875 | 246.875 | 1 |
| records_list (after stop) | latency p50 | ms | 121.593 | 121.593 | 121.593 | 1 |
| records_list (after stop) | latency p95 | ms | 202.244 | 202.244 | 202.244 | 1 |
| records_list (after stop) | latency p99 | ms | 246.875 | 246.875 | 246.875 | 1 |
| records_list (before recording) | latency max | ms | 154.292 | 154.292 | 154.292 | 1 |
| records_list (before recording) | latency p50 | ms | 117.346 | 117.346 | 117.346 | 1 |
| records_list (before recording) | latency p95 | ms | 124.355 | 124.355 | 124.355 | 1 |
| records_list (before recording) | latency p99 | ms | 154.292 | 154.292 | 154.292 | 1 |
| records_list (recording) | latency max | ms | 433.091 | 433.091 | 433.091 | 1 |
| records_list (recording) | latency p50 | ms | 117.285 | 117.285 | 117.285 | 1 |
| records_list (recording) | latency p95 | ms | 123.226 | 123.226 | 123.226 | 1 |
| records_list (recording) | latency p99 | ms | 183.228 | 183.228 | 183.228 | 1 |
| schedule_add (after stop) | latency max | ms | 123.341 | 123.341 | 123.341 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.647 | 6.647 | 6.647 | 1 |
| schedule_add (after stop) | latency p95 | ms | 97.081 | 97.081 | 97.081 | 1 |
| schedule_add (after stop) | latency p99 | ms | 123.341 | 123.341 | 123.341 | 1 |
| schedule_add (before recording) | latency max | ms | 250.125 | 250.125 | 250.125 | 1 |
| schedule_add (before recording) | latency p50 | ms | 4.184 | 4.184 | 4.184 | 1 |
| schedule_add (before recording) | latency p95 | ms | 92.525 | 92.525 | 92.525 | 1 |
| schedule_add (before recording) | latency p99 | ms | 205.333 | 205.333 | 205.333 | 1 |
| schedule_add (recording) | latency max | ms | 463.65 | 463.65 | 463.65 | 1 |
| schedule_add (recording) | latency p50 | ms | 4.289 | 4.289 | 4.289 | 1 |
| schedule_add (recording) | latency p95 | ms | 90.641 | 90.641 | 90.641 | 1 |
| schedule_add (recording) | latency p99 | ms | 179.314 | 179.314 | 179.314 | 1 |
| whole_run | cgroup_peak | bytes | 1118842880 | 1118842880 | 1118842880 | 1 |
| whole_run | cpu_ms | ms | 159640 | 159640 | 159640 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 515121152 | 515121152 | 515121152 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
