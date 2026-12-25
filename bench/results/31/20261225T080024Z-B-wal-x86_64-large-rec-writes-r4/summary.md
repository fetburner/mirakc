# B-wal (x86_64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:00:24+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 6.055 | 6.055 | 6.055 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.441 | 3.441 | 3.441 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 6.034 | 6.034 | 6.034 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 6.055 | 6.055 | 6.055 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.766 | 2.766 | 2.766 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.313 | 1.313 | 1.313 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.842 | 1.842 | 1.842 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.175 | 2.175 | 2.175 | 1 |
| programs_by_service (recording) | latency max | ms | 7.516 | 7.516 | 7.516 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.56 | 1.56 | 1.56 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.239 | 2.239 | 2.239 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.772 | 2.772 | 2.772 | 1 |
| record_by_id (after stop) | latency max | ms | 87.234 | 87.234 | 87.234 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.648 | 6.648 | 6.648 | 1 |
| record_by_id (after stop) | latency p95 | ms | 10.65 | 10.65 | 10.65 | 1 |
| record_by_id (after stop) | latency p99 | ms | 87.234 | 87.234 | 87.234 | 1 |
| record_by_id (before recording) | latency max | ms | 113.938 | 113.938 | 113.938 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.63 | 2.63 | 2.63 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.735 | 3.735 | 3.735 | 1 |
| record_by_id (before recording) | latency p99 | ms | 4.656 | 4.656 | 4.656 | 1 |
| record_by_id (recording) | latency max | ms | 181.089 | 181.089 | 181.089 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.688 | 2.688 | 2.688 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.161 | 4.161 | 4.161 | 1 |
| record_by_id (recording) | latency p99 | ms | 90.423 | 90.423 | 90.423 | 1 |
| record_delete (recording) | latency max | ms | 137.214 | 137.214 | 137.214 | 1 |
| record_delete (recording) | latency p50 | ms | 4.048 | 4.048 | 4.048 | 1 |
| record_delete (recording) | latency p95 | ms | 55.712 | 55.712 | 55.712 | 1 |
| record_delete (recording) | latency p99 | ms | 137.214 | 137.214 | 137.214 | 1 |
| recording | cgroup_current max | bytes | 853127168 | 853127168 | 853127168 | 1 |
| recording | cgroup_current p50 | bytes | 843743232 | 843743232 | 843743232 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640370 | 640370 | 640370 | 1 |
| recording | packets p50 | packets | 639237 | 639237 | 639237 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 97.007 | 97.007 | 97.007 | 1 |
| recording | start_delay p50 | ms | 34.822 | 34.822 | 34.822 | 1 |
| recording | start_request max | ms | 137.466 | 137.466 | 137.466 | 1 |
| recording | start_request p50 | ms | 7.909 | 7.909 | 7.909 | 1 |
| recording | stop_delay max | ms | 42.098 | 42.098 | 42.098 | 1 |
| recording | stop_delay p50 | ms | -5.457 | -5.457 | -5.457 | 1 |
| recording | stop_request max | ms | 47.246 | 47.246 | 47.246 | 1 |
| recording | stop_request p50 | ms | 1.411 | 1.411 | 1.411 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 64 | 64 | 64 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 233.467 | 233.467 | 233.467 | 1 |
| records_list (after stop) | latency p50 | ms | 106.961 | 106.961 | 106.961 | 1 |
| records_list (after stop) | latency p95 | ms | 179.602 | 179.602 | 179.602 | 1 |
| records_list (after stop) | latency p99 | ms | 233.467 | 233.467 | 233.467 | 1 |
| records_list (before recording) | latency max | ms | 206.892 | 206.892 | 206.892 | 1 |
| records_list (before recording) | latency p50 | ms | 86.082 | 86.082 | 86.082 | 1 |
| records_list (before recording) | latency p95 | ms | 92.601 | 92.601 | 92.601 | 1 |
| records_list (before recording) | latency p99 | ms | 111.637 | 111.637 | 111.637 | 1 |
| records_list (recording) | latency max | ms | 224.977 | 224.977 | 224.977 | 1 |
| records_list (recording) | latency p50 | ms | 88.717 | 88.717 | 88.717 | 1 |
| records_list (recording) | latency p95 | ms | 99.262 | 99.262 | 99.262 | 1 |
| records_list (recording) | latency p99 | ms | 152.668 | 152.668 | 152.668 | 1 |
| schedule_add (after stop) | latency max | ms | 154.881 | 154.881 | 154.881 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.67 | 6.67 | 6.67 | 1 |
| schedule_add (after stop) | latency p95 | ms | 117.549 | 117.549 | 117.549 | 1 |
| schedule_add (after stop) | latency p99 | ms | 154.881 | 154.881 | 154.881 | 1 |
| schedule_add (before recording) | latency max | ms | 112.72 | 112.72 | 112.72 | 1 |
| schedule_add (before recording) | latency p50 | ms | 10.878 | 10.878 | 10.878 | 1 |
| schedule_add (before recording) | latency p95 | ms | 13.319 | 13.319 | 13.319 | 1 |
| schedule_add (before recording) | latency p99 | ms | 106.508 | 106.508 | 106.508 | 1 |
| schedule_add (recording) | latency max | ms | 183.832 | 183.832 | 183.832 | 1 |
| schedule_add (recording) | latency p50 | ms | 11.605 | 11.605 | 11.605 | 1 |
| schedule_add (recording) | latency p95 | ms | 16.494 | 16.494 | 16.494 | 1 |
| schedule_add (recording) | latency p99 | ms | 155.267 | 155.267 | 155.267 | 1 |
| whole_run | cgroup_peak | bytes | 911351808 | 911351808 | 911351808 | 1 |
| whole_run | cpu_ms | ms | 128360 | 128360 | 128360 | 1 |
| whole_run | database_file_updates | count | 23 | 23 | 23 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 334110720 | 334110720 | 334110720 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
