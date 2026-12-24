# B-delete (x86_64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:19:13+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 9.96 | 9.96 | 9.96 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.381 | 2.381 | 2.381 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.145 | 5.145 | 5.145 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 9.96 | 9.96 | 9.96 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.766 | 1.766 | 1.766 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.99 | 0.99 | 0.99 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.428 | 1.428 | 1.428 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.766 | 1.766 | 1.766 | 1 |
| programs_by_service (recording) | latency max | ms | 4.923 | 4.923 | 4.923 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.235 | 1.235 | 1.235 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.625 | 1.625 | 1.625 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.023 | 2.023 | 2.023 | 1 |
| record_by_id (after stop) | latency max | ms | 10.066 | 10.066 | 10.066 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.635 | 4.635 | 4.635 | 1 |
| record_by_id (after stop) | latency p95 | ms | 8.487 | 8.487 | 8.487 | 1 |
| record_by_id (after stop) | latency p99 | ms | 10.066 | 10.066 | 10.066 | 1 |
| record_by_id (before recording) | latency max | ms | 44.16 | 44.16 | 44.16 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.748 | 1.748 | 1.748 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.22 | 3.22 | 3.22 | 1 |
| record_by_id (before recording) | latency p99 | ms | 44.16 | 44.16 | 44.16 | 1 |
| record_by_id (recording) | latency max | ms | 619.253 | 619.253 | 619.253 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.956 | 1.956 | 1.956 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.017 | 3.017 | 3.017 | 1 |
| record_by_id (recording) | latency p99 | ms | 51.443 | 51.443 | 51.443 | 1 |
| record_delete (recording) | latency max | ms | 504.622 | 504.622 | 504.622 | 1 |
| record_delete (recording) | latency p50 | ms | 16.11 | 16.11 | 16.11 | 1 |
| record_delete (recording) | latency p95 | ms | 144.01 | 144.01 | 144.01 | 1 |
| record_delete (recording) | latency p99 | ms | 504.622 | 504.622 | 504.622 | 1 |
| recording | cgroup_current max | bytes | 845426688 | 845426688 | 845426688 | 1 |
| recording | cgroup_current p50 | bytes | 830296064 | 830296064 | 830296064 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642636 | 642636 | 642636 | 1 |
| recording | packets p50 | packets | 638888.5 | 638888.5 | 638888.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 633.822 | 633.822 | 633.822 | 1 |
| recording | start_delay p50 | ms | 29.305 | 29.305 | 29.305 | 1 |
| recording | start_request max | ms | 618.678 | 618.678 | 618.678 | 1 |
| recording | start_request p50 | ms | 12.45 | 12.45 | 12.45 | 1 |
| recording | stop_delay max | ms | 64.391 | 64.391 | 64.391 | 1 |
| recording | stop_delay p50 | ms | -5.573 | -5.573 | -5.573 | 1 |
| recording | stop_request max | ms | 75.303 | 75.303 | 75.303 | 1 |
| recording | stop_request p50 | ms | 0.537 | 0.537 | 0.537 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 240.385 | 240.385 | 240.385 | 1 |
| records_list (after stop) | latency p50 | ms | 113.641 | 113.641 | 113.641 | 1 |
| records_list (after stop) | latency p95 | ms | 197.744 | 197.744 | 197.744 | 1 |
| records_list (after stop) | latency p99 | ms | 240.385 | 240.385 | 240.385 | 1 |
| records_list (before recording) | latency max | ms | 133.837 | 133.837 | 133.837 | 1 |
| records_list (before recording) | latency p50 | ms | 99.112 | 99.112 | 99.112 | 1 |
| records_list (before recording) | latency p95 | ms | 106.317 | 106.317 | 106.317 | 1 |
| records_list (before recording) | latency p99 | ms | 133.837 | 133.837 | 133.837 | 1 |
| records_list (recording) | latency max | ms | 422.152 | 422.152 | 422.152 | 1 |
| records_list (recording) | latency p50 | ms | 100.162 | 100.162 | 100.162 | 1 |
| records_list (recording) | latency p95 | ms | 109.711 | 109.711 | 109.711 | 1 |
| records_list (recording) | latency p99 | ms | 150.881 | 150.881 | 150.881 | 1 |
| whole_run | cgroup_peak | bytes | 894263296 | 894263296 | 894263296 | 1 |
| whole_run | cpu_ms | ms | 130960 | 130960 | 130960 | 1 |
| whole_run | database_file_updates | count | 224 | 224 | 224 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 331108352 | 331108352 | 331108352 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
