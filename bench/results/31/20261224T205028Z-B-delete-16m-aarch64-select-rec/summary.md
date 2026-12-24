# B-delete-16m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:50:28+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 131.48 | 131.48 | 131.48 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.487 | 6.487 | 6.487 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 14.536 | 14.536 | 14.536 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 131.48 | 131.48 | 131.48 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.503 | 2.503 | 2.503 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.383 | 1.383 | 1.383 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.076 | 2.076 | 2.076 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.503 | 2.503 | 2.503 | 1 |
| programs_by_service (recording) | latency max | ms | 4.132 | 4.132 | 4.132 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.678 | 1.678 | 1.678 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.453 | 2.453 | 2.453 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.907 | 2.907 | 2.907 | 1 |
| record_by_id (after stop) | latency max | ms | 488.814 | 488.814 | 488.814 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.639 | 8.639 | 8.639 | 1 |
| record_by_id (after stop) | latency p95 | ms | 15.321 | 15.321 | 15.321 | 1 |
| record_by_id (after stop) | latency p99 | ms | 488.814 | 488.814 | 488.814 | 1 |
| record_by_id (before recording) | latency max | ms | 39.239 | 39.239 | 39.239 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.287 | 3.287 | 3.287 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.617 | 4.617 | 4.617 | 1 |
| record_by_id (before recording) | latency p99 | ms | 39.239 | 39.239 | 39.239 | 1 |
| record_by_id (recording) | latency max | ms | 538.161 | 538.161 | 538.161 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.395 | 3.395 | 3.395 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.715 | 5.715 | 5.715 | 1 |
| record_by_id (recording) | latency p99 | ms | 46.084 | 46.084 | 46.084 | 1 |
| record_delete (recording) | latency max | ms | 168.924 | 168.924 | 168.924 | 1 |
| record_delete (recording) | latency p50 | ms | 12.698 | 12.698 | 12.698 | 1 |
| record_delete (recording) | latency p95 | ms | 71.495 | 71.495 | 71.495 | 1 |
| record_delete (recording) | latency p99 | ms | 168.924 | 168.924 | 168.924 | 1 |
| recording | cgroup_current max | bytes | 877072384 | 877072384 | 877072384 | 1 |
| recording | cgroup_current p50 | bytes | 849453056 | 849453056 | 849453056 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640718 | 640718 | 640718 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 75.018 | 75.018 | 75.018 | 1 |
| recording | start_delay p50 | ms | 26.258 | 26.258 | 26.258 | 1 |
| recording | start_request max | ms | 132.347 | 132.347 | 132.347 | 1 |
| recording | start_request p50 | ms | 8.705 | 8.705 | 8.705 | 1 |
| recording | stop_delay max | ms | 8.461 | 8.461 | 8.461 | 1 |
| recording | stop_delay p50 | ms | -2.244 | -2.244 | -2.244 | 1 |
| recording | stop_request max | ms | 13.954 | 13.954 | 13.954 | 1 |
| recording | stop_request p50 | ms | 2.709 | 2.709 | 2.709 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 130 | 130 | 130 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 190.839 | 190.839 | 190.839 | 1 |
| records_list (after stop) | latency p50 | ms | 113.094 | 113.094 | 113.094 | 1 |
| records_list (after stop) | latency p95 | ms | 139.851 | 139.851 | 139.851 | 1 |
| records_list (after stop) | latency p99 | ms | 190.839 | 190.839 | 190.839 | 1 |
| records_list (before recording) | latency max | ms | 210.018 | 210.018 | 210.018 | 1 |
| records_list (before recording) | latency p50 | ms | 96.855 | 96.855 | 96.855 | 1 |
| records_list (before recording) | latency p95 | ms | 105.824 | 105.824 | 105.824 | 1 |
| records_list (before recording) | latency p99 | ms | 210.018 | 210.018 | 210.018 | 1 |
| records_list (recording) | latency max | ms | 798.663 | 798.663 | 798.663 | 1 |
| records_list (recording) | latency p50 | ms | 96.365 | 96.365 | 96.365 | 1 |
| records_list (recording) | latency p95 | ms | 100.006 | 100.006 | 100.006 | 1 |
| records_list (recording) | latency p99 | ms | 166.697 | 166.697 | 166.697 | 1 |
| schedule_add (after stop) | latency max | ms | 500.836 | 500.836 | 500.836 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.52 | 6.52 | 6.52 | 1 |
| schedule_add (after stop) | latency p95 | ms | 133.383 | 133.383 | 133.383 | 1 |
| schedule_add (after stop) | latency p99 | ms | 500.836 | 500.836 | 500.836 | 1 |
| schedule_add (before recording) | latency max | ms | 139.055 | 139.055 | 139.055 | 1 |
| schedule_add (before recording) | latency p50 | ms | 15.607 | 15.607 | 15.607 | 1 |
| schedule_add (before recording) | latency p95 | ms | 129.976 | 129.976 | 129.976 | 1 |
| schedule_add (before recording) | latency p99 | ms | 139.055 | 139.055 | 139.055 | 1 |
| schedule_add (recording) | latency max | ms | 673.298 | 673.298 | 673.298 | 1 |
| schedule_add (recording) | latency p50 | ms | 15.473 | 15.473 | 15.473 | 1 |
| schedule_add (recording) | latency p95 | ms | 126.411 | 126.411 | 126.411 | 1 |
| schedule_add (recording) | latency p99 | ms | 139.857 | 139.857 | 139.857 | 1 |
| whole_run | cgroup_peak | bytes | 928325632 | 928325632 | 928325632 | 1 |
| whole_run | cpu_ms | ms | 133770 | 133770 | 133770 | 1 |
| whole_run | database_file_updates | count | 1257 | 1257 | 1257 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 360099840 | 360099840 | 360099840 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
