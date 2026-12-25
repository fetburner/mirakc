# B-delete (aarch64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:42:24+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.532 | 4.532 | 4.532 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.116 | 2.116 | 2.116 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.117 | 4.117 | 4.117 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.532 | 4.532 | 4.532 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.313 | 1.313 | 1.313 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.91 | 0.91 | 0.91 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.159 | 1.159 | 1.159 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.218 | 1.218 | 1.218 | 1 |
| programs_by_service (recording) | latency max | ms | 97.808 | 97.808 | 97.808 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.02 | 1.02 | 1.02 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.297 | 1.297 | 1.297 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.576 | 1.576 | 1.576 | 1 |
| record_by_id (after stop) | latency max | ms | 32.558 | 32.558 | 32.558 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.65 | 4.65 | 4.65 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.231 | 7.231 | 7.231 | 1 |
| record_by_id (after stop) | latency p99 | ms | 32.558 | 32.558 | 32.558 | 1 |
| record_by_id (before recording) | latency max | ms | 95.183 | 95.183 | 95.183 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.365 | 1.365 | 1.365 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.876 | 1.876 | 1.876 | 1 |
| record_by_id (before recording) | latency p99 | ms | 3.408 | 3.408 | 3.408 | 1 |
| record_by_id (recording) | latency max | ms | 418.305 | 418.305 | 418.305 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.535 | 1.535 | 1.535 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.215 | 2.215 | 2.215 | 1 |
| record_by_id (recording) | latency p99 | ms | 30.496 | 30.496 | 30.496 | 1 |
| record_delete (recording) | latency max | ms | 301.35 | 301.35 | 301.35 | 1 |
| record_delete (recording) | latency p50 | ms | 10.553 | 10.553 | 10.553 | 1 |
| record_delete (recording) | latency p95 | ms | 102.232 | 102.232 | 102.232 | 1 |
| record_delete (recording) | latency p99 | ms | 301.35 | 301.35 | 301.35 | 1 |
| recording | cgroup_current max | bytes | 847110144 | 847110144 | 847110144 | 1 |
| recording | cgroup_current p50 | bytes | 838402048 | 838402048 | 838402048 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640544 | 640544 | 640544 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 462.652 | 462.652 | 462.652 | 1 |
| recording | start_delay p50 | ms | 16.924 | 16.924 | 16.924 | 1 |
| recording | start_request max | ms | 619.095 | 619.095 | 619.095 | 1 |
| recording | start_request p50 | ms | 6.314 | 6.314 | 6.314 | 1 |
| recording | stop_delay max | ms | 30.646 | 30.646 | 30.646 | 1 |
| recording | stop_delay p50 | ms | -8.327 | -8.327 | -8.327 | 1 |
| recording | stop_request max | ms | 35.612 | 35.612 | 35.612 | 1 |
| recording | stop_request p50 | ms | 0.259 | 0.259 | 0.259 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 190.389 | 190.389 | 190.389 | 1 |
| records_list (after stop) | latency p50 | ms | 87.885 | 87.885 | 87.885 | 1 |
| records_list (after stop) | latency p95 | ms | 152.683 | 152.683 | 152.683 | 1 |
| records_list (after stop) | latency p99 | ms | 190.389 | 190.389 | 190.389 | 1 |
| records_list (before recording) | latency max | ms | 108.287 | 108.287 | 108.287 | 1 |
| records_list (before recording) | latency p50 | ms | 80.935 | 80.935 | 80.935 | 1 |
| records_list (before recording) | latency p95 | ms | 84.381 | 84.381 | 84.381 | 1 |
| records_list (before recording) | latency p99 | ms | 103.913 | 103.913 | 103.913 | 1 |
| records_list (recording) | latency max | ms | 220.266 | 220.266 | 220.266 | 1 |
| records_list (recording) | latency p50 | ms | 81.374 | 81.374 | 81.374 | 1 |
| records_list (recording) | latency p95 | ms | 83.988 | 83.988 | 83.988 | 1 |
| records_list (recording) | latency p99 | ms | 129.628 | 129.628 | 129.628 | 1 |
| whole_run | cgroup_peak | bytes | 903696384 | 903696384 | 903696384 | 1 |
| whole_run | cpu_ms | ms | 123520 | 123520 | 123520 | 1 |
| whole_run | database_file_updates | count | 195 | 195 | 195 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 327352320 | 327352320 | 327352320 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
