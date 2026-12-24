# B-delete-4m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:23:02+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 9.541 | 9.541 | 9.541 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.06 | 4.06 | 4.06 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.963 | 7.963 | 7.963 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 9.541 | 9.541 | 9.541 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.436 | 2.436 | 2.436 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.207 | 1.207 | 1.207 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.146 | 2.146 | 2.146 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.436 | 2.436 | 2.436 | 1 |
| programs_by_service (recording) | latency max | ms | 3.882 | 3.882 | 3.882 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.36 | 1.36 | 1.36 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.184 | 2.184 | 2.184 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.787 | 2.787 | 2.787 | 1 |
| record_by_id (after stop) | latency max | ms | 260.777 | 260.777 | 260.777 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.555 | 7.555 | 7.555 | 1 |
| record_by_id (after stop) | latency p95 | ms | 249.632 | 249.632 | 249.632 | 1 |
| record_by_id (after stop) | latency p99 | ms | 260.777 | 260.777 | 260.777 | 1 |
| record_by_id (before recording) | latency max | ms | 408.088 | 408.088 | 408.088 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.799 | 2.799 | 2.799 | 1 |
| record_by_id (before recording) | latency p95 | ms | 203.502 | 203.502 | 203.502 | 1 |
| record_by_id (before recording) | latency p99 | ms | 408.088 | 408.088 | 408.088 | 1 |
| record_by_id (recording) | latency max | ms | 917.928 | 917.928 | 917.928 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.815 | 2.815 | 2.815 | 1 |
| record_by_id (recording) | latency p95 | ms | 135.183 | 135.183 | 135.183 | 1 |
| record_by_id (recording) | latency p99 | ms | 277.226 | 277.226 | 277.226 | 1 |
| record_delete (recording) | latency max | ms | 394.601 | 394.601 | 394.601 | 1 |
| record_delete (recording) | latency p50 | ms | 81.874 | 81.874 | 81.874 | 1 |
| record_delete (recording) | latency p95 | ms | 368.153 | 368.153 | 368.153 | 1 |
| record_delete (recording) | latency p99 | ms | 394.601 | 394.601 | 394.601 | 1 |
| recording | cgroup_current max | bytes | 828620800 | 828620800 | 828620800 | 1 |
| recording | cgroup_current p50 | bytes | 815316992 | 815316992 | 815316992 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641241 | 641241 | 641241 | 1 |
| recording | packets p50 | packets | 639237 | 639237 | 639237 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 258.363 | 258.363 | 258.363 | 1 |
| recording | start_delay p50 | ms | 28.161 | 28.161 | 28.161 | 1 |
| recording | start_request max | ms | 332.323 | 332.323 | 332.323 | 1 |
| recording | start_request p50 | ms | 19.962 | 19.962 | 19.962 | 1 |
| recording | stop_delay max | ms | 117.322 | 117.322 | 117.322 | 1 |
| recording | stop_delay p50 | ms | -1.977 | -1.977 | -1.977 | 1 |
| recording | stop_request max | ms | 127.464 | 127.464 | 127.464 | 1 |
| recording | stop_request p50 | ms | 1.392 | 1.392 | 1.392 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 74 | 74 | 74 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 362.385 | 362.385 | 362.385 | 1 |
| records_list (after stop) | latency p50 | ms | 136.253 | 136.253 | 136.253 | 1 |
| records_list (after stop) | latency p95 | ms | 345.186 | 345.186 | 345.186 | 1 |
| records_list (after stop) | latency p99 | ms | 362.385 | 362.385 | 362.385 | 1 |
| records_list (before recording) | latency max | ms | 392.424 | 392.424 | 392.424 | 1 |
| records_list (before recording) | latency p50 | ms | 115.391 | 115.391 | 115.391 | 1 |
| records_list (before recording) | latency p95 | ms | 222.756 | 222.756 | 222.756 | 1 |
| records_list (before recording) | latency p99 | ms | 392.424 | 392.424 | 392.424 | 1 |
| records_list (recording) | latency max | ms | 1082.199 | 1082.199 | 1082.199 | 1 |
| records_list (recording) | latency p50 | ms | 115.37 | 115.37 | 115.37 | 1 |
| records_list (recording) | latency p95 | ms | 198.061 | 198.061 | 198.061 | 1 |
| records_list (recording) | latency p99 | ms | 344 | 344 | 344 | 1 |
| schedule_add (after stop) | latency max | ms | 423.77 | 423.77 | 423.77 | 1 |
| schedule_add (after stop) | latency p50 | ms | 59.167 | 59.167 | 59.167 | 1 |
| schedule_add (after stop) | latency p95 | ms | 390.649 | 390.649 | 390.649 | 1 |
| schedule_add (after stop) | latency p99 | ms | 423.77 | 423.77 | 423.77 | 1 |
| schedule_add (before recording) | latency max | ms | 542.227 | 542.227 | 542.227 | 1 |
| schedule_add (before recording) | latency p50 | ms | 118.692 | 118.692 | 118.692 | 1 |
| schedule_add (before recording) | latency p95 | ms | 343.32 | 343.32 | 343.32 | 1 |
| schedule_add (before recording) | latency p99 | ms | 542.227 | 542.227 | 542.227 | 1 |
| schedule_add (recording) | latency max | ms | 1013.731 | 1013.731 | 1013.731 | 1 |
| schedule_add (recording) | latency p50 | ms | 24.239 | 24.239 | 24.239 | 1 |
| schedule_add (recording) | latency p95 | ms | 237.532 | 237.532 | 237.532 | 1 |
| schedule_add (recording) | latency p99 | ms | 387.121 | 387.121 | 387.121 | 1 |
| whole_run | cgroup_peak | bytes | 869945344 | 869945344 | 869945344 | 1 |
| whole_run | cpu_ms | ms | 134070 | 134070 | 134070 | 1 |
| whole_run | database_file_updates | count | 1594 | 1594 | 1594 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 348274688 | 348274688 | 348274688 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
