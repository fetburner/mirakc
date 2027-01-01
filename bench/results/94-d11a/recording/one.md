# one (x86_64)

- binary: mirakc 4.0.0-dev.0 fd518d57fd5a81898e58d2e967c17c553bfc8d26
- started at: 2027-01-01T23:03:56+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 3 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 3 |
| programs_by_service (after stop) | latency max | ms | 9.43 | 9.336 | 24.55 | 3 |
| programs_by_service (after stop) | latency p50 | ms | 3.375 | 3.139 | 3.676 | 3 |
| programs_by_service (after stop) | latency p95 | ms | 8.743 | 8.042 | 9.565 | 3 |
| programs_by_service (after stop) | latency p99 | ms | 9.43 | 9.336 | 24.55 | 3 |
| programs_by_service (before recording) | latency max | ms | 11.658 | 9.7 | 47.424 | 3 |
| programs_by_service (before recording) | latency p50 | ms | 1.878 | 1.695 | 1.982 | 3 |
| programs_by_service (before recording) | latency p95 | ms | 2.673 | 2.586 | 2.81 | 3 |
| programs_by_service (before recording) | latency p99 | ms | 5.748 | 5.678 | 5.912 | 3 |
| programs_by_service (recording) | latency max | ms | 30.5 | 24.601 | 33.646 | 3 |
| programs_by_service (recording) | latency p50 | ms | 1.727 | 1.685 | 1.753 | 3 |
| programs_by_service (recording) | latency p95 | ms | 2.422 | 2.283 | 2.509 | 3 |
| programs_by_service (recording) | latency p99 | ms | 11.711 | 7.248 | 12.362 | 3 |
| record_by_id (after stop) | latency max | ms | 8.689 | 8.138 | 17.085 | 3 |
| record_by_id (after stop) | latency p50 | ms | 4.627 | 3.946 | 5 | 3 |
| record_by_id (after stop) | latency p95 | ms | 7.649 | 7.372 | 9.892 | 3 |
| record_by_id (after stop) | latency p99 | ms | 8.689 | 8.138 | 17.085 | 3 |
| record_by_id (before recording) | latency max | ms | 23.613 | 13.049 | 49.28 | 3 |
| record_by_id (before recording) | latency p50 | ms | 1.772 | 1.622 | 1.889 | 3 |
| record_by_id (before recording) | latency p95 | ms | 2.846 | 2.671 | 3.129 | 3 |
| record_by_id (before recording) | latency p99 | ms | 11.872 | 9.405 | 15.994 | 3 |
| record_by_id (recording) | latency max | ms | 24.72 | 21.589 | 40.194 | 3 |
| record_by_id (recording) | latency p50 | ms | 1.63 | 1.59 | 1.706 | 3 |
| record_by_id (recording) | latency p95 | ms | 2.654 | 2.599 | 2.655 | 3 |
| record_by_id (recording) | latency p99 | ms | 12.045 | 10.258 | 20.884 | 3 |
| record_delete (recording) | latency max | ms | 31.464 | 25.861 | 32.503 | 3 |
| record_delete (recording) | latency p50 | ms | 3.284 | 3.273 | 3.412 | 3 |
| record_delete (recording) | latency p95 | ms | 21.05 | 20.004 | 25.726 | 3 |
| record_delete (recording) | latency p99 | ms | 31.464 | 25.861 | 32.503 | 3 |
| recording | cgroup_current max | bytes | 289685504 | 271908864 | 314163200 | 3 |
| recording | cgroup_current p50 | bytes | 288411648 | 270696448 | 313225216 | 3 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 3 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 3 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 3 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 3 |
| recording | packets max | packets | 213166 | 212992 | 213340 | 3 |
| recording | packets p50 | packets | 212817 | 212817 | 212817 | 3 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 3 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 3 |
| recording | start_delay max | ms | 44.662 | 37.804 | 45.18 | 3 |
| recording | start_delay p50 | ms | 30.823 | 29.526 | 31.024 | 3 |
| recording | start_request max | ms | 28.379 | 24.753 | 42.261 | 3 |
| recording | start_request p50 | ms | 9.16 | 9 | 10.813 | 3 |
| recording | stop_delay max | ms | 0.492 | 0.35 | 0.543 | 3 |
| recording | stop_delay p50 | ms | -4.888 | -8.291 | -4.232 | 3 |
| recording | stop_request max | ms | 10.061 | 2.295 | 11.256 | 3 |
| recording | stop_request p50 | ms | 1.223 | 1.042 | 1.313 | 3 |
| recording | truncated_bytes max | bytes | 132 | 132 | 132 | 3 |
| recording | truncated_bytes p50 | bytes | 94 | 76 | 104 | 3 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 3 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 3 |
| records_list (after stop) | latency max | ms | 26.56 | 26.105 | 29.286 | 3 |
| records_list (after stop) | latency p50 | ms | 16.059 | 15.36 | 17.024 | 3 |
| records_list (after stop) | latency p95 | ms | 22.832 | 22.208 | 25.389 | 3 |
| records_list (after stop) | latency p99 | ms | 26.56 | 26.105 | 29.286 | 3 |
| records_list (before recording) | latency max | ms | 39.875 | 35.96 | 44.43 | 3 |
| records_list (before recording) | latency p50 | ms | 14.262 | 12.902 | 15.069 | 3 |
| records_list (before recording) | latency p95 | ms | 17.986 | 16.671 | 18.436 | 3 |
| records_list (before recording) | latency p99 | ms | 21.303 | 20.032 | 39.488 | 3 |
| records_list (recording) | latency max | ms | 47.93 | 39.432 | 52.097 | 3 |
| records_list (recording) | latency p50 | ms | 13.244 | 12.618 | 13.273 | 3 |
| records_list (recording) | latency p95 | ms | 16.426 | 15.787 | 17.132 | 3 |
| records_list (recording) | latency p99 | ms | 23.718 | 23.307 | 25.263 | 3 |
| whole_run | cgroup_peak | bytes | 313544704 | 299417600 | 337612800 | 3 |
| whole_run | cpu_ms | ms | 22360 | 22200 | 22820 | 3 |
| whole_run | database_file_updates | count | 0 | 0 | 0 | 3 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 3 |
| whole_run | epg_updates | count | 10 | 10 | 11 | 3 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 3 |
| whole_run | peak_rss | bytes | 109621248 | 91725824 | 133951488 | 3 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
