# B-delete (x86_64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:08:30+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 46.481 | 46.481 | 46.481 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.862 | 2.862 | 2.862 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.11 | 5.11 | 5.11 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 46.481 | 46.481 | 46.481 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.19 | 2.19 | 2.19 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.172 | 1.172 | 1.172 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.703 | 1.703 | 1.703 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.057 | 2.057 | 2.057 | 1 |
| programs_by_service (recording) | latency max | ms | 3.284 | 3.284 | 3.284 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.304 | 1.304 | 1.304 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.884 | 1.884 | 1.884 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.292 | 2.292 | 2.292 | 1 |
| record_by_id (after stop) | latency max | ms | 62.809 | 62.809 | 62.809 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.729 | 4.729 | 4.729 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.583 | 7.583 | 7.583 | 1 |
| record_by_id (after stop) | latency p99 | ms | 62.809 | 62.809 | 62.809 | 1 |
| record_by_id (before recording) | latency max | ms | 6.857 | 6.857 | 6.857 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.749 | 1.749 | 1.749 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.863 | 2.863 | 2.863 | 1 |
| record_by_id (before recording) | latency p99 | ms | 4.555 | 4.555 | 4.555 | 1 |
| record_by_id (recording) | latency max | ms | 47.198 | 47.198 | 47.198 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.634 | 1.634 | 1.634 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.694 | 2.694 | 2.694 | 1 |
| record_by_id (recording) | latency p99 | ms | 8.059 | 8.059 | 8.059 | 1 |
| record_delete (recording) | latency max | ms | 103.659 | 103.659 | 103.659 | 1 |
| record_delete (recording) | latency p50 | ms | 9.073 | 9.073 | 9.073 | 1 |
| record_delete (recording) | latency p95 | ms | 51.361 | 51.361 | 51.361 | 1 |
| record_delete (recording) | latency p99 | ms | 103.659 | 103.659 | 103.659 | 1 |
| recording | cgroup_current max | bytes | 850432000 | 850432000 | 850432000 | 1 |
| recording | cgroup_current p50 | bytes | 848703488 | 848703488 | 848703488 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638976 | 638976 | 638976 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 35.353 | 35.353 | 35.353 | 1 |
| recording | start_delay p50 | ms | 26.465 | 26.465 | 26.465 | 1 |
| recording | start_request max | ms | 12.34 | 12.34 | 12.34 | 1 |
| recording | start_request p50 | ms | 4.535 | 4.535 | 4.535 | 1 |
| recording | stop_delay max | ms | 6.43 | 6.43 | 6.43 | 1 |
| recording | stop_delay p50 | ms | -5.235 | -5.235 | -5.235 | 1 |
| recording | stop_request max | ms | 8.996 | 8.996 | 8.996 | 1 |
| recording | stop_request p50 | ms | 0.366 | 0.366 | 0.366 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 209.226 | 209.226 | 209.226 | 1 |
| records_list (after stop) | latency p50 | ms | 88.678 | 88.678 | 88.678 | 1 |
| records_list (after stop) | latency p95 | ms | 109.484 | 109.484 | 109.484 | 1 |
| records_list (after stop) | latency p99 | ms | 209.226 | 209.226 | 209.226 | 1 |
| records_list (before recording) | latency max | ms | 172.427 | 172.427 | 172.427 | 1 |
| records_list (before recording) | latency p50 | ms | 74.997 | 74.997 | 74.997 | 1 |
| records_list (before recording) | latency p95 | ms | 79.715 | 79.715 | 79.715 | 1 |
| records_list (before recording) | latency p99 | ms | 86.092 | 86.092 | 86.092 | 1 |
| records_list (recording) | latency max | ms | 113.788 | 113.788 | 113.788 | 1 |
| records_list (recording) | latency p50 | ms | 73.903 | 73.903 | 73.903 | 1 |
| records_list (recording) | latency p95 | ms | 79.254 | 79.254 | 79.254 | 1 |
| records_list (recording) | latency p99 | ms | 98.369 | 98.369 | 98.369 | 1 |
| schedule_add (after stop) | latency max | ms | 90.194 | 90.194 | 90.194 | 1 |
| schedule_add (after stop) | latency p50 | ms | 10.482 | 10.482 | 10.482 | 1 |
| schedule_add (after stop) | latency p95 | ms | 71.98 | 71.98 | 71.98 | 1 |
| schedule_add (after stop) | latency p99 | ms | 90.194 | 90.194 | 90.194 | 1 |
| schedule_add (before recording) | latency max | ms | 10.751 | 10.751 | 10.751 | 1 |
| schedule_add (before recording) | latency p50 | ms | 8.511 | 8.511 | 8.511 | 1 |
| schedule_add (before recording) | latency p95 | ms | 10.24 | 10.24 | 10.24 | 1 |
| schedule_add (before recording) | latency p99 | ms | 10.55 | 10.55 | 10.55 | 1 |
| schedule_add (recording) | latency max | ms | 118.938 | 118.938 | 118.938 | 1 |
| schedule_add (recording) | latency p50 | ms | 9.09 | 9.09 | 9.09 | 1 |
| schedule_add (recording) | latency p95 | ms | 10.546 | 10.546 | 10.546 | 1 |
| schedule_add (recording) | latency p99 | ms | 28.012 | 28.012 | 28.012 | 1 |
| whole_run | cgroup_peak | bytes | 902471680 | 902471680 | 902471680 | 1 |
| whole_run | cpu_ms | ms | 120740 | 120740 | 120740 | 1 |
| whole_run | database_file_updates | count | 1422 | 1422 | 1422 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 336977920 | 336977920 | 336977920 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
