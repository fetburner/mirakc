# B-wal (x86_64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:15:09+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 105.385 | 105.385 | 105.385 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.306 | 3.306 | 3.306 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.436 | 7.436 | 7.436 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 105.385 | 105.385 | 105.385 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.169 | 3.169 | 3.169 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.164 | 1.164 | 1.164 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.74 | 1.74 | 1.74 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.713 | 2.713 | 2.713 | 1 |
| programs_by_service (recording) | latency max | ms | 7.406 | 7.406 | 7.406 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.479 | 1.479 | 1.479 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.126 | 2.126 | 2.126 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.576 | 2.576 | 2.576 | 1 |
| record_by_id (after stop) | latency max | ms | 10.222 | 10.222 | 10.222 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.242 | 5.242 | 5.242 | 1 |
| record_by_id (after stop) | latency p95 | ms | 8.365 | 8.365 | 8.365 | 1 |
| record_by_id (after stop) | latency p99 | ms | 10.222 | 10.222 | 10.222 | 1 |
| record_by_id (before recording) | latency max | ms | 4.368 | 4.368 | 4.368 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.841 | 1.841 | 1.841 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.412 | 3.412 | 3.412 | 1 |
| record_by_id (before recording) | latency p99 | ms | 3.826 | 3.826 | 3.826 | 1 |
| record_by_id (recording) | latency max | ms | 55.77 | 55.77 | 55.77 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.947 | 1.947 | 1.947 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.772 | 2.772 | 2.772 | 1 |
| record_by_id (recording) | latency p99 | ms | 5.01 | 5.01 | 5.01 | 1 |
| record_delete (recording) | latency max | ms | 128.201 | 128.201 | 128.201 | 1 |
| record_delete (recording) | latency p50 | ms | 9.53 | 9.53 | 9.53 | 1 |
| record_delete (recording) | latency p95 | ms | 52.283 | 52.283 | 52.283 | 1 |
| record_delete (recording) | latency p99 | ms | 128.201 | 128.201 | 128.201 | 1 |
| recording | cgroup_current max | bytes | 823218176 | 823218176 | 823218176 | 1 |
| recording | cgroup_current p50 | bytes | 808468480 | 808468480 | 808468480 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638976 | 638976 | 638976 | 1 |
| recording | packets p50 | packets | 638191 | 638191 | 638191 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 54.165 | 54.165 | 54.165 | 1 |
| recording | start_delay p50 | ms | 25.959 | 25.959 | 25.959 | 1 |
| recording | start_request max | ms | 36.488 | 36.488 | 36.488 | 1 |
| recording | start_request p50 | ms | 3.764 | 3.764 | 3.764 | 1 |
| recording | stop_delay max | ms | 5.306 | 5.306 | 5.306 | 1 |
| recording | stop_delay p50 | ms | -7.042 | -7.042 | -7.042 | 1 |
| recording | stop_request max | ms | 12.384 | 12.384 | 12.384 | 1 |
| recording | stop_request p50 | ms | 0.349 | 0.349 | 0.349 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 244.763 | 244.763 | 244.763 | 1 |
| records_list (after stop) | latency p50 | ms | 96.279 | 96.279 | 96.279 | 1 |
| records_list (after stop) | latency p95 | ms | 217.86 | 217.86 | 217.86 | 1 |
| records_list (after stop) | latency p99 | ms | 244.763 | 244.763 | 244.763 | 1 |
| records_list (before recording) | latency max | ms | 186.529 | 186.529 | 186.529 | 1 |
| records_list (before recording) | latency p50 | ms | 78.798 | 78.798 | 78.798 | 1 |
| records_list (before recording) | latency p95 | ms | 83.884 | 83.884 | 83.884 | 1 |
| records_list (before recording) | latency p99 | ms | 110.225 | 110.225 | 110.225 | 1 |
| records_list (recording) | latency max | ms | 143.908 | 143.908 | 143.908 | 1 |
| records_list (recording) | latency p50 | ms | 81.423 | 81.423 | 81.423 | 1 |
| records_list (recording) | latency p95 | ms | 85.774 | 85.774 | 85.774 | 1 |
| records_list (recording) | latency p99 | ms | 103.694 | 103.694 | 103.694 | 1 |
| schedule_add (after stop) | latency max | ms | 125.385 | 125.385 | 125.385 | 1 |
| schedule_add (after stop) | latency p50 | ms | 7.389 | 7.389 | 7.389 | 1 |
| schedule_add (after stop) | latency p95 | ms | 106.915 | 106.915 | 106.915 | 1 |
| schedule_add (after stop) | latency p99 | ms | 125.385 | 125.385 | 125.385 | 1 |
| schedule_add (before recording) | latency max | ms | 112.021 | 112.021 | 112.021 | 1 |
| schedule_add (before recording) | latency p50 | ms | 5.348 | 5.348 | 5.348 | 1 |
| schedule_add (before recording) | latency p95 | ms | 12.223 | 12.223 | 12.223 | 1 |
| schedule_add (before recording) | latency p99 | ms | 97.384 | 97.384 | 97.384 | 1 |
| schedule_add (recording) | latency max | ms | 146.731 | 146.731 | 146.731 | 1 |
| schedule_add (recording) | latency p50 | ms | 10.711 | 10.711 | 10.711 | 1 |
| schedule_add (recording) | latency p95 | ms | 13.993 | 13.993 | 13.993 | 1 |
| schedule_add (recording) | latency p99 | ms | 29.845 | 29.845 | 29.845 | 1 |
| whole_run | cgroup_peak | bytes | 871899136 | 871899136 | 871899136 | 1 |
| whole_run | cpu_ms | ms | 125050 | 125050 | 125050 | 1 |
| whole_run | database_file_updates | count | 27 | 27 | 27 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 330510336 | 330510336 | 330510336 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
