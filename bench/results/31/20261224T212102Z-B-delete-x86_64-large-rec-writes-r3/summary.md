# B-delete (x86_64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:21:02+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 99.868 | 99.868 | 99.868 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.448 | 3.448 | 3.448 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 8.112 | 8.112 | 8.112 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 99.868 | 99.868 | 99.868 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.332 | 2.332 | 2.332 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.228 | 1.228 | 1.228 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.722 | 1.722 | 1.722 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.311 | 2.311 | 2.311 | 1 |
| programs_by_service (recording) | latency max | ms | 54.641 | 54.641 | 54.641 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.436 | 1.436 | 1.436 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.015 | 2.015 | 2.015 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.256 | 2.256 | 2.256 | 1 |
| record_by_id (after stop) | latency max | ms | 13.884 | 13.884 | 13.884 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.443 | 5.443 | 5.443 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.674 | 7.674 | 7.674 | 1 |
| record_by_id (after stop) | latency p99 | ms | 13.884 | 13.884 | 13.884 | 1 |
| record_by_id (before recording) | latency max | ms | 3.731 | 3.731 | 3.731 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.982 | 1.982 | 1.982 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.232 | 3.232 | 3.232 | 1 |
| record_by_id (before recording) | latency p99 | ms | 3.717 | 3.717 | 3.717 | 1 |
| record_by_id (recording) | latency max | ms | 56.048 | 56.048 | 56.048 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.986 | 1.986 | 1.986 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.078 | 3.078 | 3.078 | 1 |
| record_by_id (recording) | latency p99 | ms | 12.333 | 12.333 | 12.333 | 1 |
| record_delete (recording) | latency max | ms | 99.689 | 99.689 | 99.689 | 1 |
| record_delete (recording) | latency p50 | ms | 2.894 | 2.894 | 2.894 | 1 |
| record_delete (recording) | latency p95 | ms | 29.151 | 29.151 | 29.151 | 1 |
| record_delete (recording) | latency p99 | ms | 99.689 | 99.689 | 99.689 | 1 |
| recording | cgroup_current max | bytes | 827899904 | 827899904 | 827899904 | 1 |
| recording | cgroup_current p50 | bytes | 793989120 | 793989120 | 793989120 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639150 | 639150 | 639150 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 35.292 | 35.292 | 35.292 | 1 |
| recording | start_delay p50 | ms | 25.12 | 25.12 | 25.12 | 1 |
| recording | start_request max | ms | 12.778 | 12.778 | 12.778 | 1 |
| recording | start_request p50 | ms | 4.819 | 4.819 | 4.819 | 1 |
| recording | stop_delay max | ms | 14.964 | 14.964 | 14.964 | 1 |
| recording | stop_delay p50 | ms | -3.498 | -3.498 | -3.498 | 1 |
| recording | stop_request max | ms | 34.96 | 34.96 | 34.96 | 1 |
| recording | stop_request p50 | ms | 0.399 | 0.399 | 0.399 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 181.818 | 181.818 | 181.818 | 1 |
| records_list (after stop) | latency p50 | ms | 97.322 | 97.322 | 97.322 | 1 |
| records_list (after stop) | latency p95 | ms | 123.963 | 123.963 | 123.963 | 1 |
| records_list (after stop) | latency p99 | ms | 181.818 | 181.818 | 181.818 | 1 |
| records_list (before recording) | latency max | ms | 195.782 | 195.782 | 195.782 | 1 |
| records_list (before recording) | latency p50 | ms | 81.543 | 81.543 | 81.543 | 1 |
| records_list (before recording) | latency p95 | ms | 85.804 | 85.804 | 85.804 | 1 |
| records_list (before recording) | latency p99 | ms | 112.345 | 112.345 | 112.345 | 1 |
| records_list (recording) | latency max | ms | 129.137 | 129.137 | 129.137 | 1 |
| records_list (recording) | latency p50 | ms | 80.055 | 80.055 | 80.055 | 1 |
| records_list (recording) | latency p95 | ms | 84.616 | 84.616 | 84.616 | 1 |
| records_list (recording) | latency p99 | ms | 106.263 | 106.263 | 106.263 | 1 |
| schedule_add (after stop) | latency max | ms | 140.459 | 140.459 | 140.459 | 1 |
| schedule_add (after stop) | latency p50 | ms | 8.841 | 8.841 | 8.841 | 1 |
| schedule_add (after stop) | latency p95 | ms | 114.285 | 114.285 | 114.285 | 1 |
| schedule_add (after stop) | latency p99 | ms | 140.459 | 140.459 | 140.459 | 1 |
| schedule_add (before recording) | latency max | ms | 108.457 | 108.457 | 108.457 | 1 |
| schedule_add (before recording) | latency p50 | ms | 10.239 | 10.239 | 10.239 | 1 |
| schedule_add (before recording) | latency p95 | ms | 13.692 | 13.692 | 13.692 | 1 |
| schedule_add (before recording) | latency p99 | ms | 103.55 | 103.55 | 103.55 | 1 |
| schedule_add (recording) | latency max | ms | 174.118 | 174.118 | 174.118 | 1 |
| schedule_add (recording) | latency p50 | ms | 10.441 | 10.441 | 10.441 | 1 |
| schedule_add (recording) | latency p95 | ms | 13.443 | 13.443 | 13.443 | 1 |
| schedule_add (recording) | latency p99 | ms | 106.012 | 106.012 | 106.012 | 1 |
| whole_run | cgroup_peak | bytes | 877441024 | 877441024 | 877441024 | 1 |
| whole_run | cpu_ms | ms | 125500 | 125500 | 125500 | 1 |
| whole_run | database_file_updates | count | 1369 | 1369 | 1369 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 304984064 | 304984064 | 304984064 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
