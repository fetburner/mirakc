# B-wal-16m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:58:34+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 16.64 | 16.64 | 16.64 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.498 | 7.498 | 7.498 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.23 | 13.23 | 13.23 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 16.64 | 16.64 | 16.64 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.652 | 3.652 | 3.652 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.355 | 1.355 | 1.355 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.378 | 2.378 | 2.378 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.652 | 3.652 | 3.652 | 1 |
| programs_by_service (recording) | latency max | ms | 63.992 | 63.992 | 63.992 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.811 | 1.811 | 1.811 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.158 | 3.158 | 3.158 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.554 | 4.554 | 4.554 | 1 |
| record_by_id (after stop) | latency max | ms | 106.373 | 106.373 | 106.373 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.668 | 10.668 | 10.668 | 1 |
| record_by_id (after stop) | latency p95 | ms | 25.253 | 25.253 | 25.253 | 1 |
| record_by_id (after stop) | latency p99 | ms | 106.373 | 106.373 | 106.373 | 1 |
| record_by_id (before recording) | latency max | ms | 11.095 | 11.095 | 11.095 | 1 |
| record_by_id (before recording) | latency p50 | ms | 5.23 | 5.23 | 5.23 | 1 |
| record_by_id (before recording) | latency p95 | ms | 9.866 | 9.866 | 9.866 | 1 |
| record_by_id (before recording) | latency p99 | ms | 11.095 | 11.095 | 11.095 | 1 |
| record_by_id (recording) | latency max | ms | 76.331 | 76.331 | 76.331 | 1 |
| record_by_id (recording) | latency p50 | ms | 4.424 | 4.424 | 4.424 | 1 |
| record_by_id (recording) | latency p95 | ms | 8.2 | 8.2 | 8.2 | 1 |
| record_by_id (recording) | latency p99 | ms | 20.598 | 20.598 | 20.598 | 1 |
| record_delete (recording) | latency max | ms | 183.222 | 183.222 | 183.222 | 1 |
| record_delete (recording) | latency p50 | ms | 8.108 | 8.108 | 8.108 | 1 |
| record_delete (recording) | latency p95 | ms | 105.725 | 105.725 | 105.725 | 1 |
| record_delete (recording) | latency p99 | ms | 183.222 | 183.222 | 183.222 | 1 |
| recording | cgroup_current max | bytes | 848695296 | 848695296 | 848695296 | 1 |
| recording | cgroup_current p50 | bytes | 819974144 | 819974144 | 819974144 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641590 | 641590 | 641590 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 147.308 | 147.308 | 147.308 | 1 |
| recording | start_delay p50 | ms | 40.116 | 40.116 | 40.116 | 1 |
| recording | start_request max | ms | 183.425 | 183.425 | 183.425 | 1 |
| recording | start_request p50 | ms | 7.849 | 7.849 | 7.849 | 1 |
| recording | stop_delay max | ms | 72.595 | 72.595 | 72.595 | 1 |
| recording | stop_delay p50 | ms | -6.607 | -6.607 | -6.607 | 1 |
| recording | stop_request max | ms | 88.515 | 88.515 | 88.515 | 1 |
| recording | stop_request p50 | ms | 2.262 | 2.262 | 2.262 | 1 |
| recording | truncated_bytes max | bytes | 132 | 132 | 132 | 1 |
| recording | truncated_bytes p50 | bytes | 36 | 36 | 36 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 428.563 | 428.563 | 428.563 | 1 |
| records_list (after stop) | latency p50 | ms | 161.734 | 161.734 | 161.734 | 1 |
| records_list (after stop) | latency p95 | ms | 336.314 | 336.314 | 336.314 | 1 |
| records_list (after stop) | latency p99 | ms | 428.563 | 428.563 | 428.563 | 1 |
| records_list (before recording) | latency max | ms | 277.31 | 277.31 | 277.31 | 1 |
| records_list (before recording) | latency p50 | ms | 133.97 | 133.97 | 133.97 | 1 |
| records_list (before recording) | latency p95 | ms | 182.957 | 182.957 | 182.957 | 1 |
| records_list (before recording) | latency p99 | ms | 277.31 | 277.31 | 277.31 | 1 |
| records_list (recording) | latency max | ms | 416.978 | 416.978 | 416.978 | 1 |
| records_list (recording) | latency p50 | ms | 140.287 | 140.287 | 140.287 | 1 |
| records_list (recording) | latency p95 | ms | 150.133 | 150.133 | 150.133 | 1 |
| records_list (recording) | latency p99 | ms | 198.041 | 198.041 | 198.041 | 1 |
| schedule_add (after stop) | latency max | ms | 274.242 | 274.242 | 274.242 | 1 |
| schedule_add (after stop) | latency p50 | ms | 11.629 | 11.629 | 11.629 | 1 |
| schedule_add (after stop) | latency p95 | ms | 161.1 | 161.1 | 161.1 | 1 |
| schedule_add (after stop) | latency p99 | ms | 274.242 | 274.242 | 274.242 | 1 |
| schedule_add (before recording) | latency max | ms | 202.229 | 202.229 | 202.229 | 1 |
| schedule_add (before recording) | latency p50 | ms | 1.604 | 1.604 | 1.604 | 1 |
| schedule_add (before recording) | latency p95 | ms | 60.137 | 60.137 | 60.137 | 1 |
| schedule_add (before recording) | latency p99 | ms | 156.688 | 156.688 | 156.688 | 1 |
| schedule_add (recording) | latency max | ms | 385.789 | 385.789 | 385.789 | 1 |
| schedule_add (recording) | latency p50 | ms | 4.433 | 4.433 | 4.433 | 1 |
| schedule_add (recording) | latency p95 | ms | 12.842 | 12.842 | 12.842 | 1 |
| schedule_add (recording) | latency p99 | ms | 223.083 | 223.083 | 223.083 | 1 |
| whole_run | cgroup_peak | bytes | 882958336 | 882958336 | 882958336 | 1 |
| whole_run | cpu_ms | ms | 156540 | 156540 | 156540 | 1 |
| whole_run | database_file_updates | count | 33 | 33 | 33 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 335466496 | 335466496 | 335466496 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
