# B-delete (aarch64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:28:04+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.414 | 10.414 | 10.414 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.298 | 6.298 | 6.298 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.858 | 9.858 | 9.858 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.414 | 10.414 | 10.414 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.625 | 2.625 | 2.625 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.324 | 1.324 | 1.324 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.273 | 2.273 | 2.273 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.625 | 2.625 | 2.625 | 1 |
| programs_by_service (recording) | latency max | ms | 3.426 | 3.426 | 3.426 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.705 | 1.705 | 1.705 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.539 | 2.539 | 2.539 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.973 | 2.973 | 2.973 | 1 |
| record_by_id (after stop) | latency max | ms | 179.536 | 179.536 | 179.536 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.459 | 8.459 | 8.459 | 1 |
| record_by_id (after stop) | latency p95 | ms | 28.967 | 28.967 | 28.967 | 1 |
| record_by_id (after stop) | latency p99 | ms | 179.536 | 179.536 | 179.536 | 1 |
| record_by_id (before recording) | latency max | ms | 91.049 | 91.049 | 91.049 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.957 | 2.957 | 2.957 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.022 | 5.022 | 5.022 | 1 |
| record_by_id (before recording) | latency p99 | ms | 91.049 | 91.049 | 91.049 | 1 |
| record_by_id (recording) | latency max | ms | 170.289 | 170.289 | 170.289 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.128 | 3.128 | 3.128 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.058 | 5.058 | 5.058 | 1 |
| record_by_id (recording) | latency p99 | ms | 48.37 | 48.37 | 48.37 | 1 |
| record_delete (recording) | latency max | ms | 202.684 | 202.684 | 202.684 | 1 |
| record_delete (recording) | latency p50 | ms | 14.032 | 14.032 | 14.032 | 1 |
| record_delete (recording) | latency p95 | ms | 97.082 | 97.082 | 97.082 | 1 |
| record_delete (recording) | latency p99 | ms | 202.684 | 202.684 | 202.684 | 1 |
| recording | cgroup_current max | bytes | 830431232 | 830431232 | 830431232 | 1 |
| recording | cgroup_current p50 | bytes | 817197056 | 817197056 | 817197056 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640718 | 640718 | 640718 | 1 |
| recording | packets p50 | packets | 638365.5 | 638365.5 | 638365.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 100.308 | 100.308 | 100.308 | 1 |
| recording | start_delay p50 | ms | 26.327 | 26.327 | 26.327 | 1 |
| recording | start_request max | ms | 149.716 | 149.716 | 149.716 | 1 |
| recording | start_request p50 | ms | 10.3 | 10.3 | 10.3 | 1 |
| recording | stop_delay max | ms | 2.23 | 2.23 | 2.23 | 1 |
| recording | stop_delay p50 | ms | -7.204 | -7.204 | -7.204 | 1 |
| recording | stop_request max | ms | 6.287 | 6.287 | 6.287 | 1 |
| recording | stop_request p50 | ms | 1.691 | 1.691 | 1.691 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 613.638 | 613.638 | 613.638 | 1 |
| records_list (after stop) | latency p50 | ms | 112.136 | 112.136 | 112.136 | 1 |
| records_list (after stop) | latency p95 | ms | 140.106 | 140.106 | 140.106 | 1 |
| records_list (after stop) | latency p99 | ms | 613.638 | 613.638 | 613.638 | 1 |
| records_list (before recording) | latency max | ms | 108.501 | 108.501 | 108.501 | 1 |
| records_list (before recording) | latency p50 | ms | 93.526 | 93.526 | 93.526 | 1 |
| records_list (before recording) | latency p95 | ms | 98.416 | 98.416 | 98.416 | 1 |
| records_list (before recording) | latency p99 | ms | 108.501 | 108.501 | 108.501 | 1 |
| records_list (recording) | latency max | ms | 890.696 | 890.696 | 890.696 | 1 |
| records_list (recording) | latency p50 | ms | 94.674 | 94.674 | 94.674 | 1 |
| records_list (recording) | latency p95 | ms | 99.018 | 99.018 | 99.018 | 1 |
| records_list (recording) | latency p99 | ms | 194.976 | 194.976 | 194.976 | 1 |
| schedule_add (after stop) | latency max | ms | 645.057 | 645.057 | 645.057 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.593 | 6.593 | 6.593 | 1 |
| schedule_add (after stop) | latency p95 | ms | 135.986 | 135.986 | 135.986 | 1 |
| schedule_add (after stop) | latency p99 | ms | 645.057 | 645.057 | 645.057 | 1 |
| schedule_add (before recording) | latency max | ms | 125.768 | 125.768 | 125.768 | 1 |
| schedule_add (before recording) | latency p50 | ms | 14.307 | 14.307 | 14.307 | 1 |
| schedule_add (before recording) | latency p95 | ms | 122.173 | 122.173 | 122.173 | 1 |
| schedule_add (before recording) | latency p99 | ms | 125.768 | 125.768 | 125.768 | 1 |
| schedule_add (recording) | latency max | ms | 763.566 | 763.566 | 763.566 | 1 |
| schedule_add (recording) | latency p50 | ms | 15.426 | 15.426 | 15.426 | 1 |
| schedule_add (recording) | latency p95 | ms | 127.072 | 127.072 | 127.072 | 1 |
| schedule_add (recording) | latency p99 | ms | 149.625 | 149.625 | 149.625 | 1 |
| whole_run | cgroup_peak | bytes | 877514752 | 877514752 | 877514752 | 1 |
| whole_run | cpu_ms | ms | 132240 | 132240 | 132240 | 1 |
| whole_run | database_file_updates | count | 1258 | 1258 | 1258 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 316903424 | 316903424 | 316903424 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
