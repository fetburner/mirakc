# A-prime (aarch64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:06:13+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 127.434 | 127.434 | 127.434 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.236 | 6.236 | 6.236 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.753 | 9.753 | 9.753 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 127.434 | 127.434 | 127.434 | 1 |
| programs_by_service (before recording) | latency max | ms | 10.715 | 10.715 | 10.715 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.2 | 1.2 | 1.2 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.937 | 1.937 | 1.937 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 10.715 | 10.715 | 10.715 | 1 |
| programs_by_service (recording) | latency max | ms | 10.276 | 10.276 | 10.276 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.563 | 1.563 | 1.563 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.152 | 2.152 | 2.152 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.685 | 2.685 | 2.685 | 1 |
| record_by_id (after stop) | latency max | ms | 165.812 | 165.812 | 165.812 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.802 | 7.802 | 7.802 | 1 |
| record_by_id (after stop) | latency p95 | ms | 11.645 | 11.645 | 11.645 | 1 |
| record_by_id (after stop) | latency p99 | ms | 165.812 | 165.812 | 165.812 | 1 |
| record_by_id (before recording) | latency max | ms | 205.992 | 205.992 | 205.992 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.585 | 2.585 | 2.585 | 1 |
| record_by_id (before recording) | latency p95 | ms | 26.535 | 26.535 | 26.535 | 1 |
| record_by_id (before recording) | latency p99 | ms | 205.992 | 205.992 | 205.992 | 1 |
| record_by_id (recording) | latency max | ms | 501.568 | 501.568 | 501.568 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.554 | 2.554 | 2.554 | 1 |
| record_by_id (recording) | latency p95 | ms | 15.194 | 15.194 | 15.194 | 1 |
| record_by_id (recording) | latency p99 | ms | 355.527 | 355.527 | 355.527 | 1 |
| record_delete (recording) | latency max | ms | 563.221 | 563.221 | 563.221 | 1 |
| record_delete (recording) | latency p50 | ms | 15.427 | 15.427 | 15.427 | 1 |
| record_delete (recording) | latency p95 | ms | 193.462 | 193.462 | 193.462 | 1 |
| record_delete (recording) | latency p99 | ms | 563.221 | 563.221 | 563.221 | 1 |
| recording | cgroup_current max | bytes | 1018818560 | 1018818560 | 1018818560 | 1 |
| recording | cgroup_current p50 | bytes | 991752192 | 991752192 | 991752192 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640718 | 640718 | 640718 | 1 |
| recording | packets p50 | packets | 639847 | 639847 | 639847 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 148.725 | 148.725 | 148.725 | 1 |
| recording | start_delay p50 | ms | 31.343 | 31.343 | 31.343 | 1 |
| recording | start_request max | ms | 144.062 | 144.062 | 144.062 | 1 |
| recording | start_request p50 | ms | 26.836 | 26.836 | 26.836 | 1 |
| recording | stop_delay max | ms | 74.347 | 74.347 | 74.347 | 1 |
| recording | stop_delay p50 | ms | -4.291 | -4.291 | -4.291 | 1 |
| recording | stop_request max | ms | 90.331 | 90.331 | 90.331 | 1 |
| recording | stop_request p50 | ms | 2.515 | 2.515 | 2.515 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 396.851 | 396.851 | 396.851 | 1 |
| records_list (after stop) | latency p50 | ms | 165.473 | 165.473 | 165.473 | 1 |
| records_list (after stop) | latency p95 | ms | 306.379 | 306.379 | 306.379 | 1 |
| records_list (after stop) | latency p99 | ms | 396.851 | 396.851 | 396.851 | 1 |
| records_list (before recording) | latency max | ms | 235.845 | 235.845 | 235.845 | 1 |
| records_list (before recording) | latency p50 | ms | 149.378 | 149.378 | 149.378 | 1 |
| records_list (before recording) | latency p95 | ms | 162.914 | 162.914 | 162.914 | 1 |
| records_list (before recording) | latency p99 | ms | 235.845 | 235.845 | 235.845 | 1 |
| records_list (recording) | latency max | ms | 512.637 | 512.637 | 512.637 | 1 |
| records_list (recording) | latency p50 | ms | 151.327 | 151.327 | 151.327 | 1 |
| records_list (recording) | latency p95 | ms | 158.698 | 158.698 | 158.698 | 1 |
| records_list (recording) | latency p99 | ms | 269.069 | 269.069 | 269.069 | 1 |
| whole_run | cgroup_peak | bytes | 1080680448 | 1080680448 | 1080680448 | 1 |
| whole_run | cpu_ms | ms | 170780 | 170780 | 170780 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 484909056 | 484909056 | 484909056 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
