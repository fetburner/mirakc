# B-delete (x86_64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:54:58+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 191.511 | 191.511 | 191.511 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.716 | 4.716 | 4.716 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.392 | 9.392 | 9.392 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 191.511 | 191.511 | 191.511 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.574 | 3.574 | 3.574 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.45 | 1.45 | 1.45 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.359 | 2.359 | 2.359 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.574 | 3.574 | 3.574 | 1 |
| programs_by_service (recording) | latency max | ms | 4.555 | 4.555 | 4.555 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.659 | 1.659 | 1.659 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.43 | 2.43 | 2.43 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.18 | 3.18 | 3.18 | 1 |
| record_by_id (after stop) | latency max | ms | 392.997 | 392.997 | 392.997 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.761 | 7.761 | 7.761 | 1 |
| record_by_id (after stop) | latency p95 | ms | 137.695 | 137.695 | 137.695 | 1 |
| record_by_id (after stop) | latency p99 | ms | 392.997 | 392.997 | 392.997 | 1 |
| record_by_id (before recording) | latency max | ms | 47.66 | 47.66 | 47.66 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.579 | 3.579 | 3.579 | 1 |
| record_by_id (before recording) | latency p95 | ms | 6.268 | 6.268 | 6.268 | 1 |
| record_by_id (before recording) | latency p99 | ms | 47.66 | 47.66 | 47.66 | 1 |
| record_by_id (recording) | latency max | ms | 339.192 | 339.192 | 339.192 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.591 | 3.591 | 3.591 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.558 | 6.558 | 6.558 | 1 |
| record_by_id (recording) | latency p99 | ms | 130.059 | 130.059 | 130.059 | 1 |
| record_delete (recording) | latency max | ms | 315.628 | 315.628 | 315.628 | 1 |
| record_delete (recording) | latency p50 | ms | 15.244 | 15.244 | 15.244 | 1 |
| record_delete (recording) | latency p95 | ms | 139.348 | 139.348 | 139.348 | 1 |
| record_delete (recording) | latency p99 | ms | 315.628 | 315.628 | 315.628 | 1 |
| recording | cgroup_current max | bytes | 857464832 | 857464832 | 857464832 | 1 |
| recording | cgroup_current p50 | bytes | 794849280 | 794849280 | 794849280 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641241 | 641241 | 641241 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 350.244 | 350.244 | 350.244 | 1 |
| recording | start_delay p50 | ms | 37.81 | 37.81 | 37.81 | 1 |
| recording | start_request max | ms | 320.565 | 320.565 | 320.565 | 1 |
| recording | start_request p50 | ms | 14.137 | 14.137 | 14.137 | 1 |
| recording | stop_delay max | ms | 52.696 | 52.696 | 52.696 | 1 |
| recording | stop_delay p50 | ms | -7.519 | -7.519 | -7.519 | 1 |
| recording | stop_request max | ms | 68.247 | 68.247 | 68.247 | 1 |
| recording | stop_request p50 | ms | 0.487 | 0.487 | 0.487 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 114 | 114 | 114 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 364.887 | 364.887 | 364.887 | 1 |
| records_list (after stop) | latency p50 | ms | 123.427 | 123.427 | 123.427 | 1 |
| records_list (after stop) | latency p95 | ms | 240.604 | 240.604 | 240.604 | 1 |
| records_list (after stop) | latency p99 | ms | 364.887 | 364.887 | 364.887 | 1 |
| records_list (before recording) | latency max | ms | 232.974 | 232.974 | 232.974 | 1 |
| records_list (before recording) | latency p50 | ms | 100.464 | 100.464 | 100.464 | 1 |
| records_list (before recording) | latency p95 | ms | 108.267 | 108.267 | 108.267 | 1 |
| records_list (before recording) | latency p99 | ms | 232.974 | 232.974 | 232.974 | 1 |
| records_list (recording) | latency max | ms | 489.586 | 489.586 | 489.586 | 1 |
| records_list (recording) | latency p50 | ms | 103.285 | 103.285 | 103.285 | 1 |
| records_list (recording) | latency p95 | ms | 111.007 | 111.007 | 111.007 | 1 |
| records_list (recording) | latency p99 | ms | 223.66 | 223.66 | 223.66 | 1 |
| schedule_add (after stop) | latency max | ms | 407.874 | 407.874 | 407.874 | 1 |
| schedule_add (after stop) | latency p50 | ms | 8.189 | 8.189 | 8.189 | 1 |
| schedule_add (after stop) | latency p95 | ms | 200.002 | 200.002 | 200.002 | 1 |
| schedule_add (after stop) | latency p99 | ms | 407.874 | 407.874 | 407.874 | 1 |
| schedule_add (before recording) | latency max | ms | 159.741 | 159.741 | 159.741 | 1 |
| schedule_add (before recording) | latency p50 | ms | 124.5 | 124.5 | 124.5 | 1 |
| schedule_add (before recording) | latency p95 | ms | 135.066 | 135.066 | 135.066 | 1 |
| schedule_add (before recording) | latency p99 | ms | 159.741 | 159.741 | 159.741 | 1 |
| schedule_add (recording) | latency max | ms | 522.222 | 522.222 | 522.222 | 1 |
| schedule_add (recording) | latency p50 | ms | 18.015 | 18.015 | 18.015 | 1 |
| schedule_add (recording) | latency p95 | ms | 140.516 | 140.516 | 140.516 | 1 |
| schedule_add (recording) | latency p99 | ms | 215.086 | 215.086 | 215.086 | 1 |
| whole_run | cgroup_peak | bytes | 909639680 | 909639680 | 909639680 | 1 |
| whole_run | cpu_ms | ms | 140730 | 140730 | 140730 | 1 |
| whole_run | database_file_updates | count | 1688 | 1688 | 1688 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 343375872 | 343375872 | 343375872 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
