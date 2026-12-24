# B-wal (aarch64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:24:51+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 160.188 | 160.188 | 160.188 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.233 | 7.233 | 7.233 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.356 | 13.356 | 13.356 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 160.188 | 160.188 | 160.188 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.61 | 3.61 | 3.61 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.466 | 1.466 | 1.466 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.135 | 2.135 | 2.135 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.61 | 3.61 | 3.61 | 1 |
| programs_by_service (recording) | latency max | ms | 120.214 | 120.214 | 120.214 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.842 | 1.842 | 1.842 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.815 | 2.815 | 2.815 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.648 | 3.648 | 3.648 | 1 |
| record_by_id (after stop) | latency max | ms | 76.561 | 76.561 | 76.561 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.459 | 8.459 | 8.459 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.157 | 14.157 | 14.157 | 1 |
| record_by_id (after stop) | latency p99 | ms | 76.561 | 76.561 | 76.561 | 1 |
| record_by_id (before recording) | latency max | ms | 84.845 | 84.845 | 84.845 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.084 | 3.084 | 3.084 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.135 | 4.135 | 4.135 | 1 |
| record_by_id (before recording) | latency p99 | ms | 84.845 | 84.845 | 84.845 | 1 |
| record_by_id (recording) | latency max | ms | 478.412 | 478.412 | 478.412 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.075 | 3.075 | 3.075 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.427 | 4.427 | 4.427 | 1 |
| record_by_id (recording) | latency p99 | ms | 50.743 | 50.743 | 50.743 | 1 |
| record_delete (recording) | latency max | ms | 349.716 | 349.716 | 349.716 | 1 |
| record_delete (recording) | latency p50 | ms | 11.567 | 11.567 | 11.567 | 1 |
| record_delete (recording) | latency p95 | ms | 137.247 | 137.247 | 137.247 | 1 |
| record_delete (recording) | latency p99 | ms | 349.716 | 349.716 | 349.716 | 1 |
| recording | cgroup_current max | bytes | 824127488 | 824127488 | 824127488 | 1 |
| recording | cgroup_current p50 | bytes | 806965248 | 806965248 | 806965248 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638976 | 638976 | 638976 | 1 |
| recording | packets p50 | packets | 638365.5 | 638365.5 | 638365.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 373.64 | 373.64 | 373.64 | 1 |
| recording | start_delay p50 | ms | 26.719 | 26.719 | 26.719 | 1 |
| recording | start_request max | ms | 353.241 | 353.241 | 353.241 | 1 |
| recording | start_request p50 | ms | 6.696 | 6.696 | 6.696 | 1 |
| recording | stop_delay max | ms | 50.801 | 50.801 | 50.801 | 1 |
| recording | stop_delay p50 | ms | -5.984 | -5.984 | -5.984 | 1 |
| recording | stop_request max | ms | 65.596 | 65.596 | 65.596 | 1 |
| recording | stop_request p50 | ms | 0.657 | 0.657 | 0.657 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 114 | 114 | 114 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 596.343 | 596.343 | 596.343 | 1 |
| records_list (after stop) | latency p50 | ms | 117.69 | 117.69 | 117.69 | 1 |
| records_list (after stop) | latency p95 | ms | 177.863 | 177.863 | 177.863 | 1 |
| records_list (after stop) | latency p99 | ms | 596.343 | 596.343 | 596.343 | 1 |
| records_list (before recording) | latency max | ms | 218.289 | 218.289 | 218.289 | 1 |
| records_list (before recording) | latency p50 | ms | 94.557 | 94.557 | 94.557 | 1 |
| records_list (before recording) | latency p95 | ms | 104.723 | 104.723 | 104.723 | 1 |
| records_list (before recording) | latency p99 | ms | 218.289 | 218.289 | 218.289 | 1 |
| records_list (recording) | latency max | ms | 585.697 | 585.697 | 585.697 | 1 |
| records_list (recording) | latency p50 | ms | 96.498 | 96.498 | 96.498 | 1 |
| records_list (recording) | latency p95 | ms | 101.988 | 101.988 | 101.988 | 1 |
| records_list (recording) | latency p99 | ms | 134.037 | 134.037 | 134.037 | 1 |
| schedule_add (after stop) | latency max | ms | 545.488 | 545.488 | 545.488 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.792 | 6.792 | 6.792 | 1 |
| schedule_add (after stop) | latency p95 | ms | 141.803 | 141.803 | 141.803 | 1 |
| schedule_add (after stop) | latency p99 | ms | 545.488 | 545.488 | 545.488 | 1 |
| schedule_add (before recording) | latency max | ms | 164.616 | 164.616 | 164.616 | 1 |
| schedule_add (before recording) | latency p50 | ms | 14.526 | 14.526 | 14.526 | 1 |
| schedule_add (before recording) | latency p95 | ms | 128.821 | 128.821 | 128.821 | 1 |
| schedule_add (before recording) | latency p99 | ms | 164.616 | 164.616 | 164.616 | 1 |
| schedule_add (recording) | latency max | ms | 606.935 | 606.935 | 606.935 | 1 |
| schedule_add (recording) | latency p50 | ms | 16.563 | 16.563 | 16.563 | 1 |
| schedule_add (recording) | latency p95 | ms | 134.714 | 134.714 | 134.714 | 1 |
| schedule_add (recording) | latency p99 | ms | 146.902 | 146.902 | 146.902 | 1 |
| whole_run | cgroup_peak | bytes | 877056000 | 877056000 | 877056000 | 1 |
| whole_run | cpu_ms | ms | 134610 | 134610 | 134610 | 1 |
| whole_run | database_file_updates | count | 21 | 21 | 21 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 312205312 | 312205312 | 312205312 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
