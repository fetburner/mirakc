# B-wal (aarch64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:58:44+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 7.302 | 7.302 | 7.302 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.232 | 2.232 | 2.232 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.49 | 4.49 | 4.49 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 7.302 | 7.302 | 7.302 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.139 | 2.139 | 2.139 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.932 | 0.932 | 0.932 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.288 | 1.288 | 1.288 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.634 | 1.634 | 1.634 | 1 |
| programs_by_service (recording) | latency max | ms | 2.905 | 2.905 | 2.905 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.047 | 1.047 | 1.047 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.369 | 1.369 | 1.369 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.666 | 1.666 | 1.666 | 1 |
| record_by_id (after stop) | latency max | ms | 69.264 | 69.264 | 69.264 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.298 | 4.298 | 4.298 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.149 | 7.149 | 7.149 | 1 |
| record_by_id (after stop) | latency p99 | ms | 69.264 | 69.264 | 69.264 | 1 |
| record_by_id (before recording) | latency max | ms | 52.13 | 52.13 | 52.13 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.734 | 1.734 | 1.734 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.738 | 2.738 | 2.738 | 1 |
| record_by_id (before recording) | latency p99 | ms | 30.319 | 30.319 | 30.319 | 1 |
| record_by_id (recording) | latency max | ms | 300.685 | 300.685 | 300.685 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.685 | 1.685 | 1.685 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.587 | 2.587 | 2.587 | 1 |
| record_by_id (recording) | latency p99 | ms | 13.506 | 13.506 | 13.506 | 1 |
| record_delete (recording) | latency max | ms | 224.202 | 224.202 | 224.202 | 1 |
| record_delete (recording) | latency p50 | ms | 2.175 | 2.175 | 2.175 | 1 |
| record_delete (recording) | latency p95 | ms | 124.993 | 124.993 | 124.993 | 1 |
| record_delete (recording) | latency p99 | ms | 224.202 | 224.202 | 224.202 | 1 |
| recording | cgroup_current max | bytes | 865415168 | 865415168 | 865415168 | 1 |
| recording | cgroup_current p50 | bytes | 826130432 | 826130432 | 826130432 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641067 | 641067 | 641067 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 253.576 | 253.576 | 253.576 | 1 |
| recording | start_delay p50 | ms | 34.832 | 34.832 | 34.832 | 1 |
| recording | start_request max | ms | 265.908 | 265.908 | 265.908 | 1 |
| recording | start_request p50 | ms | 21.582 | 21.582 | 21.582 | 1 |
| recording | stop_delay max | ms | 3.666 | 3.666 | 3.666 | 1 |
| recording | stop_delay p50 | ms | -9.14 | -9.14 | -9.14 | 1 |
| recording | stop_request max | ms | 18.382 | 18.382 | 18.382 | 1 |
| recording | stop_request p50 | ms | 0.14 | 0.14 | 0.14 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 152 | 152 | 152 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 173.555 | 173.555 | 173.555 | 1 |
| records_list (after stop) | latency p50 | ms | 87.525 | 87.525 | 87.525 | 1 |
| records_list (after stop) | latency p95 | ms | 170.444 | 170.444 | 170.444 | 1 |
| records_list (after stop) | latency p99 | ms | 173.555 | 173.555 | 173.555 | 1 |
| records_list (before recording) | latency max | ms | 147.803 | 147.803 | 147.803 | 1 |
| records_list (before recording) | latency p50 | ms | 80.26 | 80.26 | 80.26 | 1 |
| records_list (before recording) | latency p95 | ms | 82.291 | 82.291 | 82.291 | 1 |
| records_list (before recording) | latency p99 | ms | 98.776 | 98.776 | 98.776 | 1 |
| records_list (recording) | latency max | ms | 189.36 | 189.36 | 189.36 | 1 |
| records_list (recording) | latency p50 | ms | 81.241 | 81.241 | 81.241 | 1 |
| records_list (recording) | latency p95 | ms | 84.318 | 84.318 | 84.318 | 1 |
| records_list (recording) | latency p99 | ms | 139.076 | 139.076 | 139.076 | 1 |
| schedule_add (after stop) | latency max | ms | 88.491 | 88.491 | 88.491 | 1 |
| schedule_add (after stop) | latency p50 | ms | 11.292 | 11.292 | 11.292 | 1 |
| schedule_add (after stop) | latency p95 | ms | 70.75 | 70.75 | 70.75 | 1 |
| schedule_add (after stop) | latency p99 | ms | 88.491 | 88.491 | 88.491 | 1 |
| schedule_add (before recording) | latency max | ms | 38.448 | 38.448 | 38.448 | 1 |
| schedule_add (before recording) | latency p50 | ms | 2.426 | 2.426 | 2.426 | 1 |
| schedule_add (before recording) | latency p95 | ms | 10.81 | 10.81 | 10.81 | 1 |
| schedule_add (before recording) | latency p99 | ms | 13.078 | 13.078 | 13.078 | 1 |
| schedule_add (recording) | latency max | ms | 267.245 | 267.245 | 267.245 | 1 |
| schedule_add (recording) | latency p50 | ms | 2.547 | 2.547 | 2.547 | 1 |
| schedule_add (recording) | latency p95 | ms | 11.046 | 11.046 | 11.046 | 1 |
| schedule_add (recording) | latency p99 | ms | 70.666 | 70.666 | 70.666 | 1 |
| whole_run | cgroup_peak | bytes | 900485120 | 900485120 | 900485120 | 1 |
| whole_run | cpu_ms | ms | 123510 | 123510 | 123510 | 1 |
| whole_run | database_file_updates | count | 24 | 24 | 24 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 344911872 | 344911872 | 344911872 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
