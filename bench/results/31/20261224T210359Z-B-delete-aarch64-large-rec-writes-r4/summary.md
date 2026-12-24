# B-delete (aarch64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:03:59+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 7.235 | 7.235 | 7.235 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.708 | 2.708 | 2.708 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.698 | 4.698 | 4.698 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 7.235 | 7.235 | 7.235 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.475 | 1.475 | 1.475 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.877 | 0.877 | 0.877 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.257 | 1.257 | 1.257 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.42 | 1.42 | 1.42 | 1 |
| programs_by_service (recording) | latency max | ms | 5.575 | 5.575 | 5.575 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.027 | 1.027 | 1.027 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.392 | 1.392 | 1.392 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.986 | 1.986 | 1.986 | 1 |
| record_by_id (after stop) | latency max | ms | 59.012 | 59.012 | 59.012 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.73 | 4.73 | 4.73 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.222 | 7.222 | 7.222 | 1 |
| record_by_id (after stop) | latency p99 | ms | 59.012 | 59.012 | 59.012 | 1 |
| record_by_id (before recording) | latency max | ms | 71.456 | 71.456 | 71.456 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.029 | 2.029 | 2.029 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.421 | 3.421 | 3.421 | 1 |
| record_by_id (before recording) | latency p99 | ms | 3.588 | 3.588 | 3.588 | 1 |
| record_by_id (recording) | latency max | ms | 214.464 | 214.464 | 214.464 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.804 | 1.804 | 1.804 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.854 | 3.854 | 3.854 | 1 |
| record_by_id (recording) | latency p99 | ms | 94.406 | 94.406 | 94.406 | 1 |
| record_delete (recording) | latency max | ms | 64.939 | 64.939 | 64.939 | 1 |
| record_delete (recording) | latency p50 | ms | 4.193 | 4.193 | 4.193 | 1 |
| record_delete (recording) | latency p95 | ms | 61.3 | 61.3 | 61.3 | 1 |
| record_delete (recording) | latency p99 | ms | 64.939 | 64.939 | 64.939 | 1 |
| recording | cgroup_current max | bytes | 815087616 | 815087616 | 815087616 | 1 |
| recording | cgroup_current p50 | bytes | 797937664 | 797937664 | 797937664 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639324 | 639324 | 639324 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 72.604 | 72.604 | 72.604 | 1 |
| recording | start_delay p50 | ms | 16.47 | 16.47 | 16.47 | 1 |
| recording | start_request max | ms | 97.803 | 97.803 | 97.803 | 1 |
| recording | start_request p50 | ms | 8.495 | 8.495 | 8.495 | 1 |
| recording | stop_delay max | ms | 0.745 | 0.745 | 0.745 | 1 |
| recording | stop_delay p50 | ms | -7.022 | -7.022 | -7.022 | 1 |
| recording | stop_request max | ms | 0.553 | 0.553 | 0.553 | 1 |
| recording | stop_request p50 | ms | 0.173 | 0.173 | 0.173 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 152 | 152 | 152 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 157.26 | 157.26 | 157.26 | 1 |
| records_list (after stop) | latency p50 | ms | 86.909 | 86.909 | 86.909 | 1 |
| records_list (after stop) | latency p95 | ms | 133.238 | 133.238 | 133.238 | 1 |
| records_list (after stop) | latency p99 | ms | 157.26 | 157.26 | 157.26 | 1 |
| records_list (before recording) | latency max | ms | 231.424 | 231.424 | 231.424 | 1 |
| records_list (before recording) | latency p50 | ms | 83.005 | 83.005 | 83.005 | 1 |
| records_list (before recording) | latency p95 | ms | 86.068 | 86.068 | 86.068 | 1 |
| records_list (before recording) | latency p99 | ms | 161.707 | 161.707 | 161.707 | 1 |
| records_list (recording) | latency max | ms | 415.828 | 415.828 | 415.828 | 1 |
| records_list (recording) | latency p50 | ms | 80.888 | 80.888 | 80.888 | 1 |
| records_list (recording) | latency p95 | ms | 84.321 | 84.321 | 84.321 | 1 |
| records_list (recording) | latency p99 | ms | 166.564 | 166.564 | 166.564 | 1 |
| schedule_add (after stop) | latency max | ms | 70.285 | 70.285 | 70.285 | 1 |
| schedule_add (after stop) | latency p50 | ms | 12.481 | 12.481 | 12.481 | 1 |
| schedule_add (after stop) | latency p95 | ms | 46.815 | 46.815 | 46.815 | 1 |
| schedule_add (after stop) | latency p99 | ms | 70.285 | 70.285 | 70.285 | 1 |
| schedule_add (before recording) | latency max | ms | 116.288 | 116.288 | 116.288 | 1 |
| schedule_add (before recording) | latency p50 | ms | 9.834 | 9.834 | 9.834 | 1 |
| schedule_add (before recording) | latency p95 | ms | 12.714 | 12.714 | 12.714 | 1 |
| schedule_add (before recording) | latency p99 | ms | 79.511 | 79.511 | 79.511 | 1 |
| schedule_add (recording) | latency max | ms | 261.281 | 261.281 | 261.281 | 1 |
| schedule_add (recording) | latency p50 | ms | 9.883 | 9.883 | 9.883 | 1 |
| schedule_add (recording) | latency p95 | ms | 20.201 | 20.201 | 20.201 | 1 |
| schedule_add (recording) | latency p99 | ms | 113.261 | 113.261 | 113.261 | 1 |
| whole_run | cgroup_peak | bytes | 863473664 | 863473664 | 863473664 | 1 |
| whole_run | cpu_ms | ms | 123450 | 123450 | 123450 | 1 |
| whole_run | database_file_updates | count | 1423 | 1423 | 1423 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 299360256 | 299360256 | 299360256 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
