# B-delete (x86_64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:18:24+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 166.971 | 166.971 | 166.971 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.037 | 4.037 | 4.037 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.41 | 9.41 | 9.41 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 166.971 | 166.971 | 166.971 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.315 | 3.315 | 3.315 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.295 | 1.295 | 1.295 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.026 | 2.026 | 2.026 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.315 | 3.315 | 3.315 | 1 |
| programs_by_service (recording) | latency max | ms | 8.799 | 8.799 | 8.799 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.558 | 1.558 | 1.558 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.18 | 2.18 | 2.18 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.68 | 2.68 | 2.68 | 1 |
| record_by_id (after stop) | latency max | ms | 65.978 | 65.978 | 65.978 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.016 | 6.016 | 6.016 | 1 |
| record_by_id (after stop) | latency p95 | ms | 11.939 | 11.939 | 11.939 | 1 |
| record_by_id (after stop) | latency p99 | ms | 65.978 | 65.978 | 65.978 | 1 |
| record_by_id (before recording) | latency max | ms | 125.032 | 125.032 | 125.032 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.369 | 2.369 | 2.369 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.798 | 3.798 | 3.798 | 1 |
| record_by_id (before recording) | latency p99 | ms | 125.032 | 125.032 | 125.032 | 1 |
| record_by_id (recording) | latency max | ms | 158.413 | 158.413 | 158.413 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.626 | 2.626 | 2.626 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.192 | 4.192 | 4.192 | 1 |
| record_by_id (recording) | latency p99 | ms | 90.239 | 90.239 | 90.239 | 1 |
| record_delete (recording) | latency max | ms | 171.395 | 171.395 | 171.395 | 1 |
| record_delete (recording) | latency p50 | ms | 14.389 | 14.389 | 14.389 | 1 |
| record_delete (recording) | latency p95 | ms | 133.534 | 133.534 | 133.534 | 1 |
| record_delete (recording) | latency p99 | ms | 171.395 | 171.395 | 171.395 | 1 |
| recording | cgroup_current max | bytes | 824336384 | 824336384 | 824336384 | 1 |
| recording | cgroup_current p50 | bytes | 793161728 | 793161728 | 793161728 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 61.768 | 61.768 | 61.768 | 1 |
| recording | start_delay p50 | ms | 38.169 | 38.169 | 38.169 | 1 |
| recording | start_request max | ms | 149.305 | 149.305 | 149.305 | 1 |
| recording | start_request p50 | ms | 10.372 | 10.372 | 10.372 | 1 |
| recording | stop_delay max | ms | 15.77 | 15.77 | 15.77 | 1 |
| recording | stop_delay p50 | ms | -4.771 | -4.771 | -4.771 | 1 |
| recording | stop_request max | ms | 167.993 | 167.993 | 167.993 | 1 |
| recording | stop_request p50 | ms | 1.465 | 1.465 | 1.465 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 48 | 48 | 48 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 245.092 | 245.092 | 245.092 | 1 |
| records_list (after stop) | latency p50 | ms | 121.028 | 121.028 | 121.028 | 1 |
| records_list (after stop) | latency p95 | ms | 217.669 | 217.669 | 217.669 | 1 |
| records_list (after stop) | latency p99 | ms | 245.092 | 245.092 | 245.092 | 1 |
| records_list (before recording) | latency max | ms | 158.848 | 158.848 | 158.848 | 1 |
| records_list (before recording) | latency p50 | ms | 101.938 | 101.938 | 101.938 | 1 |
| records_list (before recording) | latency p95 | ms | 109.328 | 109.328 | 109.328 | 1 |
| records_list (before recording) | latency p99 | ms | 158.848 | 158.848 | 158.848 | 1 |
| records_list (recording) | latency max | ms | 253.359 | 253.359 | 253.359 | 1 |
| records_list (recording) | latency p50 | ms | 103.924 | 103.924 | 103.924 | 1 |
| records_list (recording) | latency p95 | ms | 109.987 | 109.987 | 109.987 | 1 |
| records_list (recording) | latency p99 | ms | 157.163 | 157.163 | 157.163 | 1 |
| whole_run | cgroup_peak | bytes | 896491520 | 896491520 | 896491520 | 1 |
| whole_run | cpu_ms | ms | 139690 | 139690 | 139690 | 1 |
| whole_run | database_file_updates | count | 240 | 240 | 240 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 324517888 | 324517888 | 324517888 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
