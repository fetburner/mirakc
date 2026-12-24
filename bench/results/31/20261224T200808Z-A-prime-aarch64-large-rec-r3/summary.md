# A-prime (aarch64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:08:08+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.852 | 10.852 | 10.852 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.659 | 6.659 | 6.659 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.642 | 9.642 | 9.642 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.852 | 10.852 | 10.852 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.3 | 2.3 | 2.3 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.339 | 1.339 | 1.339 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.829 | 1.829 | 1.829 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.3 | 2.3 | 2.3 | 1 |
| programs_by_service (recording) | latency max | ms | 118.393 | 118.393 | 118.393 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.744 | 1.744 | 1.744 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.535 | 2.535 | 2.535 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.486 | 3.486 | 3.486 | 1 |
| record_by_id (after stop) | latency max | ms | 368.63 | 368.63 | 368.63 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.026 | 8.026 | 8.026 | 1 |
| record_by_id (after stop) | latency p95 | ms | 30.819 | 30.819 | 30.819 | 1 |
| record_by_id (after stop) | latency p99 | ms | 368.63 | 368.63 | 368.63 | 1 |
| record_by_id (before recording) | latency max | ms | 443.216 | 443.216 | 443.216 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.602 | 2.602 | 2.602 | 1 |
| record_by_id (before recording) | latency p95 | ms | 103.542 | 103.542 | 103.542 | 1 |
| record_by_id (before recording) | latency p99 | ms | 443.216 | 443.216 | 443.216 | 1 |
| record_by_id (recording) | latency max | ms | 789.791 | 789.791 | 789.791 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.544 | 2.544 | 2.544 | 1 |
| record_by_id (recording) | latency p95 | ms | 30.068 | 30.068 | 30.068 | 1 |
| record_by_id (recording) | latency p99 | ms | 401.939 | 401.939 | 401.939 | 1 |
| record_delete (recording) | latency max | ms | 247.701 | 247.701 | 247.701 | 1 |
| record_delete (recording) | latency p50 | ms | 22.312 | 22.312 | 22.312 | 1 |
| record_delete (recording) | latency p95 | ms | 133.637 | 133.637 | 133.637 | 1 |
| record_delete (recording) | latency p99 | ms | 247.701 | 247.701 | 247.701 | 1 |
| recording | cgroup_current max | bytes | 1184985088 | 1184985088 | 1184985088 | 1 |
| recording | cgroup_current p50 | bytes | 1113206784 | 1113206784 | 1113206784 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641764 | 641764 | 641764 | 1 |
| recording | packets p50 | packets | 639585.5 | 639585.5 | 639585.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 113.829 | 113.829 | 113.829 | 1 |
| recording | start_delay p50 | ms | 33.597 | 33.597 | 33.597 | 1 |
| recording | start_request max | ms | 218.891 | 218.891 | 218.891 | 1 |
| recording | start_request p50 | ms | 29.85 | 29.85 | 29.85 | 1 |
| recording | stop_delay max | ms | 102.48 | 102.48 | 102.48 | 1 |
| recording | stop_delay p50 | ms | -5.481 | -5.481 | -5.481 | 1 |
| recording | stop_request max | ms | 115.985 | 115.985 | 115.985 | 1 |
| recording | stop_request p50 | ms | 3.032 | 3.032 | 3.032 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 102 | 102 | 102 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 303.917 | 303.917 | 303.917 | 1 |
| records_list (after stop) | latency p50 | ms | 174.228 | 174.228 | 174.228 | 1 |
| records_list (after stop) | latency p95 | ms | 248.562 | 248.562 | 248.562 | 1 |
| records_list (after stop) | latency p99 | ms | 303.917 | 303.917 | 303.917 | 1 |
| records_list (before recording) | latency max | ms | 244.328 | 244.328 | 244.328 | 1 |
| records_list (before recording) | latency p50 | ms | 154.164 | 154.164 | 154.164 | 1 |
| records_list (before recording) | latency p95 | ms | 174.45 | 174.45 | 174.45 | 1 |
| records_list (before recording) | latency p99 | ms | 244.328 | 244.328 | 244.328 | 1 |
| records_list (recording) | latency max | ms | 563.636 | 563.636 | 563.636 | 1 |
| records_list (recording) | latency p50 | ms | 156.611 | 156.611 | 156.611 | 1 |
| records_list (recording) | latency p95 | ms | 166.414 | 166.414 | 166.414 | 1 |
| records_list (recording) | latency p99 | ms | 342.285 | 342.285 | 342.285 | 1 |
| whole_run | cgroup_peak | bytes | 1239584768 | 1239584768 | 1239584768 | 1 |
| whole_run | cpu_ms | ms | 177030 | 177030 | 177030 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 638283776 | 638283776 | 638283776 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
