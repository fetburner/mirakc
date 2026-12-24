# B-delete (aarch64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:20:07+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 128.012 | 128.012 | 128.012 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.285 | 6.285 | 6.285 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.292 | 10.292 | 10.292 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 128.012 | 128.012 | 128.012 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.83 | 2.83 | 2.83 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.269 | 1.269 | 1.269 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.776 | 1.776 | 1.776 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.83 | 2.83 | 2.83 | 1 |
| programs_by_service (recording) | latency max | ms | 2.935 | 2.935 | 2.935 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.571 | 1.571 | 1.571 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.173 | 2.173 | 2.173 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.584 | 2.584 | 2.584 | 1 |
| record_by_id (after stop) | latency max | ms | 144.004 | 144.004 | 144.004 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.6 | 8.6 | 8.6 | 1 |
| record_by_id (after stop) | latency p95 | ms | 12.007 | 12.007 | 12.007 | 1 |
| record_by_id (after stop) | latency p99 | ms | 144.004 | 144.004 | 144.004 | 1 |
| record_by_id (before recording) | latency max | ms | 5.543 | 5.543 | 5.543 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.68 | 2.68 | 2.68 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.218 | 3.218 | 3.218 | 1 |
| record_by_id (before recording) | latency p99 | ms | 5.543 | 5.543 | 5.543 | 1 |
| record_by_id (recording) | latency max | ms | 133.94 | 133.94 | 133.94 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.646 | 2.646 | 2.646 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.516 | 3.516 | 3.516 | 1 |
| record_by_id (recording) | latency p99 | ms | 55.691 | 55.691 | 55.691 | 1 |
| record_delete (recording) | latency max | ms | 313.301 | 313.301 | 313.301 | 1 |
| record_delete (recording) | latency p50 | ms | 13.271 | 13.271 | 13.271 | 1 |
| record_delete (recording) | latency p95 | ms | 70.731 | 70.731 | 70.731 | 1 |
| record_delete (recording) | latency p99 | ms | 313.301 | 313.301 | 313.301 | 1 |
| recording | cgroup_current max | bytes | 854138880 | 854138880 | 854138880 | 1 |
| recording | cgroup_current p50 | bytes | 829038592 | 829038592 | 829038592 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640718 | 640718 | 640718 | 1 |
| recording | packets p50 | packets | 638627 | 638627 | 638627 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 321.768 | 321.768 | 321.768 | 1 |
| recording | start_delay p50 | ms | 27.204 | 27.204 | 27.204 | 1 |
| recording | start_request max | ms | 301.785 | 301.785 | 301.785 | 1 |
| recording | start_request p50 | ms | 14.323 | 14.323 | 14.323 | 1 |
| recording | stop_delay max | ms | 24.153 | 24.153 | 24.153 | 1 |
| recording | stop_delay p50 | ms | -5.354 | -5.354 | -5.354 | 1 |
| recording | stop_request max | ms | 28.463 | 28.463 | 28.463 | 1 |
| recording | stop_request p50 | ms | 1.09 | 1.09 | 1.09 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 94 | 94 | 94 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 231.038 | 231.038 | 231.038 | 1 |
| records_list (after stop) | latency p50 | ms | 109.372 | 109.372 | 109.372 | 1 |
| records_list (after stop) | latency p95 | ms | 138.055 | 138.055 | 138.055 | 1 |
| records_list (after stop) | latency p99 | ms | 231.038 | 231.038 | 231.038 | 1 |
| records_list (before recording) | latency max | ms | 259.781 | 259.781 | 259.781 | 1 |
| records_list (before recording) | latency p50 | ms | 94.701 | 94.701 | 94.701 | 1 |
| records_list (before recording) | latency p95 | ms | 104.824 | 104.824 | 104.824 | 1 |
| records_list (before recording) | latency p99 | ms | 259.781 | 259.781 | 259.781 | 1 |
| records_list (recording) | latency max | ms | 202.349 | 202.349 | 202.349 | 1 |
| records_list (recording) | latency p50 | ms | 94.518 | 94.518 | 94.518 | 1 |
| records_list (recording) | latency p95 | ms | 98.645 | 98.645 | 98.645 | 1 |
| records_list (recording) | latency p99 | ms | 132.443 | 132.443 | 132.443 | 1 |
| whole_run | cgroup_peak | bytes | 917389312 | 917389312 | 917389312 | 1 |
| whole_run | cpu_ms | ms | 131400 | 131400 | 131400 | 1 |
| whole_run | database_file_updates | count | 236 | 236 | 236 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 337162240 | 337162240 | 337162240 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
