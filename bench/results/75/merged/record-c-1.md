# c (x86_64)

- binary: mirakc 4.0.0-dev.0 b3d59e6ac87e29535b22e3eca19cfb1e327b63c1
- started at: 2026-12-26T11:45:02+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 7.129 | 7.129 | 7.129 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.301 | 3.301 | 3.301 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 6.602 | 6.602 | 6.602 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 7.129 | 7.129 | 7.129 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.735 | 2.735 | 2.735 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.636 | 1.636 | 1.636 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.249 | 2.249 | 2.249 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.693 | 2.693 | 2.693 | 1 |
| programs_by_service (recording) | latency max | ms | 3.267 | 3.267 | 3.267 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.663 | 1.663 | 1.663 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.314 | 2.314 | 2.314 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.631 | 2.631 | 2.631 | 1 |
| record_by_id (after stop) | latency max | ms | 6.451 | 6.451 | 6.451 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.106 | 3.106 | 3.106 | 1 |
| record_by_id (after stop) | latency p95 | ms | 6.303 | 6.303 | 6.303 | 1 |
| record_by_id (after stop) | latency p99 | ms | 6.451 | 6.451 | 6.451 | 1 |
| record_by_id (before recording) | latency max | ms | 3.362 | 3.362 | 3.362 | 1 |
| record_by_id (before recording) | latency p50 | ms | 0.826 | 0.826 | 0.826 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.164 | 1.164 | 1.164 | 1 |
| record_by_id (before recording) | latency p99 | ms | 1.284 | 1.284 | 1.284 | 1 |
| record_by_id (recording) | latency max | ms | 18.071 | 18.071 | 18.071 | 1 |
| record_by_id (recording) | latency p50 | ms | 0.781 | 0.781 | 0.781 | 1 |
| record_by_id (recording) | latency p95 | ms | 1.084 | 1.084 | 1.084 | 1 |
| record_by_id (recording) | latency p99 | ms | 1.338 | 1.338 | 1.338 | 1 |
| record_delete (recording) | latency max | ms | 20.723 | 20.723 | 20.723 | 1 |
| record_delete (recording) | latency p50 | ms | 2.028 | 2.028 | 2.028 | 1 |
| record_delete (recording) | latency p95 | ms | 20.146 | 20.146 | 20.146 | 1 |
| record_delete (recording) | latency p99 | ms | 20.723 | 20.723 | 20.723 | 1 |
| recording | cgroup_current max | bytes | 561500160 | 561500160 | 561500160 | 1 |
| recording | cgroup_current p50 | bytes | 560087040 | 560087040 | 560087040 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 425635 | 425635 | 425635 | 1 |
| recording | packets p50 | packets | 425461 | 425461 | 425461 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 44.874 | 44.874 | 44.874 | 1 |
| recording | start_delay p50 | ms | 28.556 | 28.556 | 28.556 | 1 |
| recording | start_request max | ms | 21.574 | 21.574 | 21.574 | 1 |
| recording | start_request p50 | ms | 8.065 | 8.065 | 8.065 | 1 |
| recording | stop_delay max | ms | -0.214 | -0.214 | -0.214 | 1 |
| recording | stop_delay p50 | ms | -6.752 | -6.752 | -6.752 | 1 |
| recording | stop_request max | ms | 1.834 | 1.834 | 1.834 | 1 |
| recording | stop_request p50 | ms | 0.584 | 0.584 | 0.584 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 11.855 | 11.855 | 11.855 | 1 |
| records_list (after stop) | latency p50 | ms | 3.476 | 3.476 | 3.476 | 1 |
| records_list (after stop) | latency p95 | ms | 6.459 | 6.459 | 6.459 | 1 |
| records_list (after stop) | latency p99 | ms | 11.855 | 11.855 | 11.855 | 1 |
| records_list (before recording) | latency max | ms | 5.439 | 5.439 | 5.439 | 1 |
| records_list (before recording) | latency p50 | ms | 2.424 | 2.424 | 2.424 | 1 |
| records_list (before recording) | latency p95 | ms | 3.039 | 3.039 | 3.039 | 1 |
| records_list (before recording) | latency p99 | ms | 3.611 | 3.611 | 3.611 | 1 |
| records_list (recording) | latency max | ms | 16.896 | 16.896 | 16.896 | 1 |
| records_list (recording) | latency p50 | ms | 2.132 | 2.132 | 2.132 | 1 |
| records_list (recording) | latency p95 | ms | 2.672 | 2.672 | 2.672 | 1 |
| records_list (recording) | latency p99 | ms | 3.139 | 3.139 | 3.139 | 1 |
| whole_run | cgroup_peak | bytes | 584392704 | 584392704 | 584392704 | 1 |
| whole_run | cpu_ms | ms | 18510 | 18510 | 18510 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 16 | 16 | 16 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 205418496 | 205418496 | 205418496 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
