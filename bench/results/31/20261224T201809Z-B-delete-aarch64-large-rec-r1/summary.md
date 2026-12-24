# B-delete (aarch64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:18:09+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.47 | 10.47 | 10.47 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.393 | 3.393 | 3.393 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 8.133 | 8.133 | 8.133 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.47 | 10.47 | 10.47 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.894 | 1.894 | 1.894 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.233 | 1.233 | 1.233 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.661 | 1.661 | 1.661 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.894 | 1.894 | 1.894 | 1 |
| programs_by_service (recording) | latency max | ms | 5.964 | 5.964 | 5.964 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.488 | 1.488 | 1.488 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.041 | 2.041 | 2.041 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.438 | 2.438 | 2.438 | 1 |
| record_by_id (after stop) | latency max | ms | 255.016 | 255.016 | 255.016 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.357 | 8.357 | 8.357 | 1 |
| record_by_id (after stop) | latency p95 | ms | 15.082 | 15.082 | 15.082 | 1 |
| record_by_id (after stop) | latency p99 | ms | 255.016 | 255.016 | 255.016 | 1 |
| record_by_id (before recording) | latency max | ms | 45.107 | 45.107 | 45.107 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.67 | 2.67 | 2.67 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.424 | 3.424 | 3.424 | 1 |
| record_by_id (before recording) | latency p99 | ms | 45.107 | 45.107 | 45.107 | 1 |
| record_by_id (recording) | latency max | ms | 617.168 | 617.168 | 617.168 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.661 | 2.661 | 2.661 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.397 | 3.397 | 3.397 | 1 |
| record_by_id (recording) | latency p99 | ms | 13.932 | 13.932 | 13.932 | 1 |
| record_delete (recording) | latency max | ms | 471.494 | 471.494 | 471.494 | 1 |
| record_delete (recording) | latency p50 | ms | 15.035 | 15.035 | 15.035 | 1 |
| record_delete (recording) | latency p95 | ms | 72.827 | 72.827 | 72.827 | 1 |
| record_delete (recording) | latency p99 | ms | 471.494 | 471.494 | 471.494 | 1 |
| recording | cgroup_current max | bytes | 850284544 | 850284544 | 850284544 | 1 |
| recording | cgroup_current p50 | bytes | 841699328 | 841699328 | 841699328 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640021 | 640021 | 640021 | 1 |
| recording | packets p50 | packets | 639585.5 | 639585.5 | 639585.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 494.606 | 494.606 | 494.606 | 1 |
| recording | start_delay p50 | ms | 24.224 | 24.224 | 24.224 | 1 |
| recording | start_request max | ms | 476.018 | 476.018 | 476.018 | 1 |
| recording | start_request p50 | ms | 10.279 | 10.279 | 10.279 | 1 |
| recording | stop_delay max | ms | 10.229 | 10.229 | 10.229 | 1 |
| recording | stop_delay p50 | ms | -4.075 | -4.075 | -4.075 | 1 |
| recording | stop_request max | ms | 14.495 | 14.495 | 14.495 | 1 |
| recording | stop_request p50 | ms | 1.067 | 1.067 | 1.067 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 223.049 | 223.049 | 223.049 | 1 |
| records_list (after stop) | latency p50 | ms | 107.412 | 107.412 | 107.412 | 1 |
| records_list (after stop) | latency p95 | ms | 123.6 | 123.6 | 123.6 | 1 |
| records_list (after stop) | latency p99 | ms | 223.049 | 223.049 | 223.049 | 1 |
| records_list (before recording) | latency max | ms | 105.233 | 105.233 | 105.233 | 1 |
| records_list (before recording) | latency p50 | ms | 94.075 | 94.075 | 94.075 | 1 |
| records_list (before recording) | latency p95 | ms | 97.438 | 97.438 | 97.438 | 1 |
| records_list (before recording) | latency p99 | ms | 105.233 | 105.233 | 105.233 | 1 |
| records_list (recording) | latency max | ms | 317.263 | 317.263 | 317.263 | 1 |
| records_list (recording) | latency p50 | ms | 93.277 | 93.277 | 93.277 | 1 |
| records_list (recording) | latency p95 | ms | 96.68 | 96.68 | 96.68 | 1 |
| records_list (recording) | latency p99 | ms | 124.002 | 124.002 | 124.002 | 1 |
| whole_run | cgroup_peak | bytes | 904626176 | 904626176 | 904626176 | 1 |
| whole_run | cpu_ms | ms | 128590 | 128590 | 128590 | 1 |
| whole_run | database_file_updates | count | 245 | 245 | 245 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 339623936 | 339623936 | 339623936 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
