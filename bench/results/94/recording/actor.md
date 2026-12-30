# actor (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T18:36:07+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 3 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 3 |
| programs_by_service (after stop) | latency max | ms | 14.386 | 9.488 | 15.043 | 3 |
| programs_by_service (after stop) | latency p50 | ms | 2.932 | 2.88 | 3.124 | 3 |
| programs_by_service (after stop) | latency p95 | ms | 6.643 | 5.248 | 8.554 | 3 |
| programs_by_service (after stop) | latency p99 | ms | 14.386 | 9.488 | 15.043 | 3 |
| programs_by_service (before recording) | latency max | ms | 12.194 | 8.717 | 23.9 | 3 |
| programs_by_service (before recording) | latency p50 | ms | 1.438 | 1.41 | 1.491 | 3 |
| programs_by_service (before recording) | latency p95 | ms | 1.899 | 1.788 | 2.146 | 3 |
| programs_by_service (before recording) | latency p99 | ms | 4.699 | 3.127 | 14.891 | 3 |
| programs_by_service (recording) | latency max | ms | 13.971 | 10.01 | 433.128 | 3 |
| programs_by_service (recording) | latency p50 | ms | 1.451 | 1.426 | 1.499 | 3 |
| programs_by_service (recording) | latency p95 | ms | 1.941 | 1.839 | 1.947 | 3 |
| programs_by_service (recording) | latency p99 | ms | 8.442 | 6.823 | 10.256 | 3 |
| record_by_id (after stop) | latency max | ms | 8.783 | 7.855 | 25.293 | 3 |
| record_by_id (after stop) | latency p50 | ms | 3.382 | 3.126 | 5.382 | 3 |
| record_by_id (after stop) | latency p95 | ms | 7.705 | 7.396 | 7.967 | 3 |
| record_by_id (after stop) | latency p99 | ms | 8.783 | 7.855 | 25.293 | 3 |
| record_by_id (before recording) | latency max | ms | 26.315 | 21.346 | 39.152 | 3 |
| record_by_id (before recording) | latency p50 | ms | 1.289 | 1.191 | 1.346 | 3 |
| record_by_id (before recording) | latency p95 | ms | 1.974 | 1.707 | 2.085 | 3 |
| record_by_id (before recording) | latency p99 | ms | 6.821 | 2.398 | 25.107 | 3 |
| record_by_id (recording) | latency max | ms | 31.147 | 19.403 | 140.733 | 3 |
| record_by_id (recording) | latency p50 | ms | 1.324 | 1.269 | 1.375 | 3 |
| record_by_id (recording) | latency p95 | ms | 2.023 | 2.014 | 2.035 | 3 |
| record_by_id (recording) | latency p99 | ms | 13.927 | 11.677 | 19.644 | 3 |
| record_delete (recording) | latency max | ms | 42.218 | 19.309 | 462.997 | 3 |
| record_delete (recording) | latency p50 | ms | 2.18 | 2.022 | 2.331 | 3 |
| record_delete (recording) | latency p95 | ms | 19.936 | 14.916 | 24.763 | 3 |
| record_delete (recording) | latency p99 | ms | 42.218 | 19.309 | 462.997 | 3 |
| recording | cgroup_current max | bytes | 279752704 | 274812928 | 294076416 | 3 |
| recording | cgroup_current p50 | bytes | 279105536 | 273440768 | 293048320 | 3 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 3 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 3 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 3 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 3 |
| recording | packets max | packets | 213166 | 212992 | 213166 | 3 |
| recording | packets p50 | packets | 212643 | 212643 | 212817 | 3 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 3 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 3 |
| recording | start_delay max | ms | 50.878 | 39.295 | 83.58 | 3 |
| recording | start_delay p50 | ms | 28.066 | 27.5 | 32.942 | 3 |
| recording | start_request max | ms | 30.278 | 28.326 | 60.778 | 3 |
| recording | start_request p50 | ms | 8.499 | 7.483 | 8.836 | 3 |
| recording | stop_delay max | ms | 0.793 | -0.222 | 8.082 | 3 |
| recording | stop_delay p50 | ms | -7.216 | -10.868 | -5.607 | 3 |
| recording | stop_request max | ms | 2.357 | 2.098 | 14.628 | 3 |
| recording | stop_request p50 | ms | 1.02 | 0.439 | 1.444 | 3 |
| recording | truncated_bytes max | bytes | 132 | 76 | 132 | 3 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 3 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 3 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 3 |
| records_list (after stop) | latency max | ms | 28.877 | 21.642 | 34.501 | 3 |
| records_list (after stop) | latency p50 | ms | 14.869 | 14.82 | 15.448 | 3 |
| records_list (after stop) | latency p95 | ms | 18.375 | 18.231 | 19.081 | 3 |
| records_list (after stop) | latency p99 | ms | 28.877 | 21.642 | 34.501 | 3 |
| records_list (before recording) | latency max | ms | 28.793 | 24.045 | 37.26 | 3 |
| records_list (before recording) | latency p50 | ms | 11.257 | 10.939 | 11.494 | 3 |
| records_list (before recording) | latency p95 | ms | 14.954 | 14.164 | 15.493 | 3 |
| records_list (before recording) | latency p99 | ms | 19.279 | 15.849 | 21.477 | 3 |
| records_list (recording) | latency max | ms | 46.286 | 33.056 | 368.745 | 3 |
| records_list (recording) | latency p50 | ms | 11.542 | 10.759 | 11.884 | 3 |
| records_list (recording) | latency p95 | ms | 14.64 | 14.127 | 15.473 | 3 |
| records_list (recording) | latency p99 | ms | 23.197 | 19.209 | 25.712 | 3 |
| whole_run | cgroup_peak | bytes | 307118080 | 299524096 | 317669376 | 3 |
| whole_run | cpu_ms | ms | 18720 | 18520 | 19150 | 3 |
| whole_run | database_file_updates | count | 1 | 0 | 1 | 3 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 3 |
| whole_run | epg_updates | count | 11 | 10 | 11 | 3 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 3 |
| whole_run | peak_rss | bytes | 99446784 | 95207424 | 113938432 | 3 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
