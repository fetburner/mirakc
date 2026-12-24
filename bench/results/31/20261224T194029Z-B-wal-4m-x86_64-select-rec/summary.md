# B-wal-4m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T19:40:29+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 16.771 | 16.771 | 16.771 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 5.246 | 5.246 | 5.246 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.101 | 7.101 | 7.101 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 16.771 | 16.771 | 16.771 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.483 | 2.483 | 2.483 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.133 | 1.133 | 1.133 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.637 | 1.637 | 1.637 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.483 | 2.483 | 2.483 | 1 |
| programs_by_service (recording) | latency max | ms | 5.932 | 5.932 | 5.932 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.433 | 1.433 | 1.433 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.343 | 2.343 | 2.343 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.8 | 2.8 | 2.8 | 1 |
| record_by_id (after stop) | latency max | ms | 187.783 | 187.783 | 187.783 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.394 | 7.394 | 7.394 | 1 |
| record_by_id (after stop) | latency p95 | ms | 183.93 | 183.93 | 183.93 | 1 |
| record_by_id (after stop) | latency p99 | ms | 187.783 | 187.783 | 187.783 | 1 |
| record_by_id (before recording) | latency max | ms | 158.349 | 158.349 | 158.349 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.454 | 2.454 | 2.454 | 1 |
| record_by_id (before recording) | latency p95 | ms | 8.749 | 8.749 | 8.749 | 1 |
| record_by_id (before recording) | latency p99 | ms | 158.349 | 158.349 | 158.349 | 1 |
| record_by_id (recording) | latency max | ms | 445.222 | 445.222 | 445.222 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.602 | 2.602 | 2.602 | 1 |
| record_by_id (recording) | latency p95 | ms | 18.33 | 18.33 | 18.33 | 1 |
| record_by_id (recording) | latency p99 | ms | 121.437 | 121.437 | 121.437 | 1 |
| record_delete (recording) | latency max | ms | 407.455 | 407.455 | 407.455 | 1 |
| record_delete (recording) | latency p50 | ms | 12.285 | 12.285 | 12.285 | 1 |
| record_delete (recording) | latency p95 | ms | 178.369 | 178.369 | 178.369 | 1 |
| record_delete (recording) | latency p99 | ms | 407.455 | 407.455 | 407.455 | 1 |
| recording | cgroup_current max | bytes | 846749696 | 846749696 | 846749696 | 1 |
| recording | cgroup_current p50 | bytes | 830971904 | 830971904 | 830971904 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642287 | 642287 | 642287 | 1 |
| recording | packets p50 | packets | 639324.5 | 639324.5 | 639324.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 200.003 | 200.003 | 200.003 | 1 |
| recording | start_delay p50 | ms | 37.922 | 37.922 | 37.922 | 1 |
| recording | start_request max | ms | 250.806 | 250.806 | 250.806 | 1 |
| recording | start_request p50 | ms | 17.627 | 17.627 | 17.627 | 1 |
| recording | stop_delay max | ms | 105.472 | 105.472 | 105.472 | 1 |
| recording | stop_delay p50 | ms | -6.683 | -6.683 | -6.683 | 1 |
| recording | stop_request max | ms | 145.998 | 145.998 | 145.998 | 1 |
| recording | stop_request p50 | ms | 0.761 | 0.761 | 0.761 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 56 | 56 | 56 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 300.327 | 300.327 | 300.327 | 1 |
| records_list (after stop) | latency p50 | ms | 134.412 | 134.412 | 134.412 | 1 |
| records_list (after stop) | latency p95 | ms | 287.112 | 287.112 | 287.112 | 1 |
| records_list (after stop) | latency p99 | ms | 300.327 | 300.327 | 300.327 | 1 |
| records_list (before recording) | latency max | ms | 275.511 | 275.511 | 275.511 | 1 |
| records_list (before recording) | latency p50 | ms | 114.104 | 114.104 | 114.104 | 1 |
| records_list (before recording) | latency p95 | ms | 163.827 | 163.827 | 163.827 | 1 |
| records_list (before recording) | latency p99 | ms | 275.511 | 275.511 | 275.511 | 1 |
| records_list (recording) | latency max | ms | 418.567 | 418.567 | 418.567 | 1 |
| records_list (recording) | latency p50 | ms | 116.868 | 116.868 | 116.868 | 1 |
| records_list (recording) | latency p95 | ms | 145.67 | 145.67 | 145.67 | 1 |
| records_list (recording) | latency p99 | ms | 228.167 | 228.167 | 228.167 | 1 |
| schedule_add (after stop) | latency max | ms | 311.665 | 311.665 | 311.665 | 1 |
| schedule_add (after stop) | latency p50 | ms | 5.587 | 5.587 | 5.587 | 1 |
| schedule_add (after stop) | latency p95 | ms | 218.55 | 218.55 | 218.55 | 1 |
| schedule_add (after stop) | latency p99 | ms | 311.665 | 311.665 | 311.665 | 1 |
| schedule_add (before recording) | latency max | ms | 226.524 | 226.524 | 226.524 | 1 |
| schedule_add (before recording) | latency p50 | ms | 2.565 | 2.565 | 2.565 | 1 |
| schedule_add (before recording) | latency p95 | ms | 156.095 | 156.095 | 156.095 | 1 |
| schedule_add (before recording) | latency p99 | ms | 192.309 | 192.309 | 192.309 | 1 |
| schedule_add (recording) | latency max | ms | 474.213 | 474.213 | 474.213 | 1 |
| schedule_add (recording) | latency p50 | ms | 2.166 | 2.166 | 2.166 | 1 |
| schedule_add (recording) | latency p95 | ms | 137.022 | 137.022 | 137.022 | 1 |
| schedule_add (recording) | latency p99 | ms | 239.295 | 239.295 | 239.295 | 1 |
| whole_run | cgroup_peak | bytes | 894111744 | 894111744 | 894111744 | 1 |
| whole_run | cpu_ms | ms | 140440 | 140440 | 140440 | 1 |
| whole_run | database_file_updates | count | 28 | 28 | 28 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 329564160 | 329564160 | 329564160 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
