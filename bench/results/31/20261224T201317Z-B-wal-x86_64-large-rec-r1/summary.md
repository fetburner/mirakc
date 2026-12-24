# B-wal (x86_64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:13:17+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 137.26 | 137.26 | 137.26 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.802 | 2.802 | 2.802 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.417 | 5.417 | 5.417 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 137.26 | 137.26 | 137.26 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.708 | 4.708 | 4.708 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.995 | 0.995 | 0.995 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.776 | 1.776 | 1.776 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.708 | 4.708 | 4.708 | 1 |
| programs_by_service (recording) | latency max | ms | 7.281 | 7.281 | 7.281 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.309 | 1.309 | 1.309 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.774 | 1.774 | 1.774 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.15 | 2.15 | 2.15 | 1 |
| record_by_id (after stop) | latency max | ms | 538.187 | 538.187 | 538.187 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.026 | 6.026 | 6.026 | 1 |
| record_by_id (after stop) | latency p95 | ms | 83.605 | 83.605 | 83.605 | 1 |
| record_by_id (after stop) | latency p99 | ms | 538.187 | 538.187 | 538.187 | 1 |
| record_by_id (before recording) | latency max | ms | 120.788 | 120.788 | 120.788 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.973 | 1.973 | 1.973 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.172 | 3.172 | 3.172 | 1 |
| record_by_id (before recording) | latency p99 | ms | 120.788 | 120.788 | 120.788 | 1 |
| record_by_id (recording) | latency max | ms | 143.643 | 143.643 | 143.643 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.079 | 2.079 | 2.079 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.044 | 3.044 | 3.044 | 1 |
| record_by_id (recording) | latency p99 | ms | 72.899 | 72.899 | 72.899 | 1 |
| record_delete (recording) | latency max | ms | 346.831 | 346.831 | 346.831 | 1 |
| record_delete (recording) | latency p50 | ms | 4.221 | 4.221 | 4.221 | 1 |
| record_delete (recording) | latency p95 | ms | 163.945 | 163.945 | 163.945 | 1 |
| record_delete (recording) | latency p99 | ms | 346.831 | 346.831 | 346.831 | 1 |
| recording | cgroup_current max | bytes | 806588416 | 806588416 | 806588416 | 1 |
| recording | cgroup_current p50 | bytes | 800591872 | 800591872 | 800591872 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639324 | 639324 | 639324 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 373.513 | 373.513 | 373.513 | 1 |
| recording | start_delay p50 | ms | 28.262 | 28.262 | 28.262 | 1 |
| recording | start_request max | ms | 356.59 | 356.59 | 356.59 | 1 |
| recording | start_request p50 | ms | 7.27 | 7.27 | 7.27 | 1 |
| recording | stop_delay max | ms | 66.227 | 66.227 | 66.227 | 1 |
| recording | stop_delay p50 | ms | -3.345 | -3.345 | -3.345 | 1 |
| recording | stop_request max | ms | 77.44 | 77.44 | 77.44 | 1 |
| recording | stop_request p50 | ms | 0.484 | 0.484 | 0.484 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 30 | 30 | 30 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 294.724 | 294.724 | 294.724 | 1 |
| records_list (after stop) | latency p50 | ms | 120.521 | 120.521 | 120.521 | 1 |
| records_list (after stop) | latency p95 | ms | 268.822 | 268.822 | 268.822 | 1 |
| records_list (after stop) | latency p99 | ms | 294.724 | 294.724 | 294.724 | 1 |
| records_list (before recording) | latency max | ms | 181.017 | 181.017 | 181.017 | 1 |
| records_list (before recording) | latency p50 | ms | 99.678 | 99.678 | 99.678 | 1 |
| records_list (before recording) | latency p95 | ms | 109.741 | 109.741 | 109.741 | 1 |
| records_list (before recording) | latency p99 | ms | 181.017 | 181.017 | 181.017 | 1 |
| records_list (recording) | latency max | ms | 445.207 | 445.207 | 445.207 | 1 |
| records_list (recording) | latency p50 | ms | 104.751 | 104.751 | 104.751 | 1 |
| records_list (recording) | latency p95 | ms | 117.111 | 117.111 | 117.111 | 1 |
| records_list (recording) | latency p99 | ms | 150.454 | 150.454 | 150.454 | 1 |
| whole_run | cgroup_peak | bytes | 860512256 | 860512256 | 860512256 | 1 |
| whole_run | cpu_ms | ms | 132640 | 132640 | 132640 | 1 |
| whole_run | database_file_updates | count | 9 | 9 | 9 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 315293696 | 315293696 | 315293696 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
