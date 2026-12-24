# B-wal (aarch64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:58:08+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 6.333 | 6.333 | 6.333 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.381 | 2.381 | 2.381 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.475 | 4.475 | 4.475 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 6.333 | 6.333 | 6.333 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.566 | 2.566 | 2.566 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.908 | 0.908 | 0.908 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.364 | 1.364 | 1.364 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.315 | 2.315 | 2.315 | 1 |
| programs_by_service (recording) | latency max | ms | 3.004 | 3.004 | 3.004 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.086 | 1.086 | 1.086 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.451 | 1.451 | 1.451 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.896 | 1.896 | 1.896 | 1 |
| record_by_id (after stop) | latency max | ms | 9.115 | 9.115 | 9.115 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.272 | 3.272 | 3.272 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.338 | 7.338 | 7.338 | 1 |
| record_by_id (after stop) | latency p99 | ms | 9.115 | 9.115 | 9.115 | 1 |
| record_by_id (before recording) | latency max | ms | 11.045 | 11.045 | 11.045 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.676 | 1.676 | 1.676 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.819 | 2.819 | 2.819 | 1 |
| record_by_id (before recording) | latency p99 | ms | 3.805 | 3.805 | 3.805 | 1 |
| record_by_id (recording) | latency max | ms | 420.616 | 420.616 | 420.616 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.74 | 1.74 | 1.74 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.747 | 2.747 | 2.747 | 1 |
| record_by_id (recording) | latency p99 | ms | 50.399 | 50.399 | 50.399 | 1 |
| record_delete (recording) | latency max | ms | 166.837 | 166.837 | 166.837 | 1 |
| record_delete (recording) | latency p50 | ms | 2.553 | 2.553 | 2.553 | 1 |
| record_delete (recording) | latency p95 | ms | 103.266 | 103.266 | 103.266 | 1 |
| record_delete (recording) | latency p99 | ms | 166.837 | 166.837 | 166.837 | 1 |
| recording | cgroup_current max | bytes | 852393984 | 852393984 | 852393984 | 1 |
| recording | cgroup_current p50 | bytes | 827109376 | 827109376 | 827109376 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639498 | 639498 | 639498 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 117.92 | 117.92 | 117.92 | 1 |
| recording | start_delay p50 | ms | 17.152 | 17.152 | 17.152 | 1 |
| recording | start_request max | ms | 112.411 | 112.411 | 112.411 | 1 |
| recording | start_request p50 | ms | 6.575 | 6.575 | 6.575 | 1 |
| recording | stop_delay max | ms | 7.114 | 7.114 | 7.114 | 1 |
| recording | stop_delay p50 | ms | -7.011 | -7.011 | -7.011 | 1 |
| recording | stop_request max | ms | 11.235 | 11.235 | 11.235 | 1 |
| recording | stop_request p50 | ms | 0.188 | 0.188 | 0.188 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 176.274 | 176.274 | 176.274 | 1 |
| records_list (after stop) | latency p50 | ms | 88.205 | 88.205 | 88.205 | 1 |
| records_list (after stop) | latency p95 | ms | 144.398 | 144.398 | 144.398 | 1 |
| records_list (after stop) | latency p99 | ms | 176.274 | 176.274 | 176.274 | 1 |
| records_list (before recording) | latency max | ms | 154.986 | 154.986 | 154.986 | 1 |
| records_list (before recording) | latency p50 | ms | 82.383 | 82.383 | 82.383 | 1 |
| records_list (before recording) | latency p95 | ms | 85.926 | 85.926 | 85.926 | 1 |
| records_list (before recording) | latency p99 | ms | 129.159 | 129.159 | 129.159 | 1 |
| records_list (recording) | latency max | ms | 246.715 | 246.715 | 246.715 | 1 |
| records_list (recording) | latency p50 | ms | 81.976 | 81.976 | 81.976 | 1 |
| records_list (recording) | latency p95 | ms | 85.346 | 85.346 | 85.346 | 1 |
| records_list (recording) | latency p99 | ms | 130.441 | 130.441 | 130.441 | 1 |
| schedule_add (after stop) | latency max | ms | 96.372 | 96.372 | 96.372 | 1 |
| schedule_add (after stop) | latency p50 | ms | 10.002 | 10.002 | 10.002 | 1 |
| schedule_add (after stop) | latency p95 | ms | 49.571 | 49.571 | 49.571 | 1 |
| schedule_add (after stop) | latency p99 | ms | 96.372 | 96.372 | 96.372 | 1 |
| schedule_add (before recording) | latency max | ms | 58.572 | 58.572 | 58.572 | 1 |
| schedule_add (before recording) | latency p50 | ms | 10.23 | 10.23 | 10.23 | 1 |
| schedule_add (before recording) | latency p95 | ms | 11.882 | 11.882 | 11.882 | 1 |
| schedule_add (before recording) | latency p99 | ms | 46.366 | 46.366 | 46.366 | 1 |
| schedule_add (recording) | latency max | ms | 399.121 | 399.121 | 399.121 | 1 |
| schedule_add (recording) | latency p50 | ms | 10.111 | 10.111 | 10.111 | 1 |
| schedule_add (recording) | latency p95 | ms | 12.053 | 12.053 | 12.053 | 1 |
| schedule_add (recording) | latency p99 | ms | 81.389 | 81.389 | 81.389 | 1 |
| whole_run | cgroup_peak | bytes | 897601536 | 897601536 | 897601536 | 1 |
| whole_run | cpu_ms | ms | 124320 | 124320 | 124320 | 1 |
| whole_run | database_file_updates | count | 24 | 24 | 24 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 344629248 | 344629248 | 344629248 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
