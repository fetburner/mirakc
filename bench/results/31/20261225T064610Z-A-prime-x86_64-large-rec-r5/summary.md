# A-prime (x86_64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T06:46:10+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.047 | 10.047 | 10.047 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 5.185 | 5.185 | 5.185 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.266 | 9.266 | 9.266 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.047 | 10.047 | 10.047 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.311 | 2.311 | 2.311 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.388 | 1.388 | 1.388 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.957 | 1.957 | 1.957 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.311 | 2.311 | 2.311 | 1 |
| programs_by_service (recording) | latency max | ms | 13.554 | 13.554 | 13.554 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.593 | 1.593 | 1.593 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.356 | 2.356 | 2.356 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.869 | 2.869 | 2.869 | 1 |
| record_by_id (after stop) | latency max | ms | 344.969 | 344.969 | 344.969 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.2 | 6.2 | 6.2 | 1 |
| record_by_id (after stop) | latency p95 | ms | 124.433 | 124.433 | 124.433 | 1 |
| record_by_id (after stop) | latency p99 | ms | 344.969 | 344.969 | 344.969 | 1 |
| record_by_id (before recording) | latency max | ms | 342.873 | 342.873 | 342.873 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.932 | 1.932 | 1.932 | 1 |
| record_by_id (before recording) | latency p95 | ms | 81.122 | 81.122 | 81.122 | 1 |
| record_by_id (before recording) | latency p99 | ms | 342.873 | 342.873 | 342.873 | 1 |
| record_by_id (recording) | latency max | ms | 1181.241 | 1181.241 | 1181.241 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.355 | 2.355 | 2.355 | 1 |
| record_by_id (recording) | latency p95 | ms | 85.019 | 85.019 | 85.019 | 1 |
| record_by_id (recording) | latency p99 | ms | 392.312 | 392.312 | 392.312 | 1 |
| record_delete (recording) | latency max | ms | 738.714 | 738.714 | 738.714 | 1 |
| record_delete (recording) | latency p50 | ms | 16.219 | 16.219 | 16.219 | 1 |
| record_delete (recording) | latency p95 | ms | 173.598 | 173.598 | 173.598 | 1 |
| record_delete (recording) | latency p99 | ms | 738.714 | 738.714 | 738.714 | 1 |
| recording | cgroup_current max | bytes | 1031933952 | 1031933952 | 1031933952 | 1 |
| recording | cgroup_current p50 | bytes | 1010061312 | 1010061312 | 1010061312 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 648562 | 648562 | 648562 | 1 |
| recording | packets p50 | packets | 640370 | 640370 | 640370 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 374.091 | 374.091 | 374.091 | 1 |
| recording | start_delay p50 | ms | 44.578 | 44.578 | 44.578 | 1 |
| recording | start_request max | ms | 770.811 | 770.811 | 770.811 | 1 |
| recording | start_request p50 | ms | 43.076 | 43.076 | 43.076 | 1 |
| recording | stop_delay max | ms | 177.943 | 177.943 | 177.943 | 1 |
| recording | stop_delay p50 | ms | -0.74 | -0.74 | -0.74 | 1 |
| recording | stop_request max | ms | 186.596 | 186.596 | 186.596 | 1 |
| recording | stop_request p50 | ms | 2.303 | 2.303 | 2.303 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 72 | 72 | 72 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 530.875 | 530.875 | 530.875 | 1 |
| records_list (after stop) | latency p50 | ms | 180.15 | 180.15 | 180.15 | 1 |
| records_list (after stop) | latency p95 | ms | 331.614 | 331.614 | 331.614 | 1 |
| records_list (after stop) | latency p99 | ms | 530.875 | 530.875 | 530.875 | 1 |
| records_list (before recording) | latency max | ms | 719.38 | 719.38 | 719.38 | 1 |
| records_list (before recording) | latency p50 | ms | 163.222 | 163.222 | 163.222 | 1 |
| records_list (before recording) | latency p95 | ms | 188.716 | 188.716 | 188.716 | 1 |
| records_list (before recording) | latency p99 | ms | 719.38 | 719.38 | 719.38 | 1 |
| records_list (recording) | latency max | ms | 554.328 | 554.328 | 554.328 | 1 |
| records_list (recording) | latency p50 | ms | 164.037 | 164.037 | 164.037 | 1 |
| records_list (recording) | latency p95 | ms | 197.839 | 197.839 | 197.839 | 1 |
| records_list (recording) | latency p99 | ms | 395.719 | 395.719 | 395.719 | 1 |
| whole_run | cgroup_peak | bytes | 1074966528 | 1074966528 | 1074966528 | 1 |
| whole_run | cpu_ms | ms | 178950 | 178950 | 178950 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 487403520 | 487403520 | 487403520 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
