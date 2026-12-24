# A-prime (aarch64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T14:43:30+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 133.398 | 133.398 | 133.398 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.326 | 6.326 | 6.326 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.461 | 10.461 | 10.461 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 133.398 | 133.398 | 133.398 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.295 | 4.295 | 4.295 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.391 | 1.391 | 1.391 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.356 | 2.356 | 2.356 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.295 | 4.295 | 4.295 | 1 |
| programs_by_service (recording) | latency max | ms | 12.065 | 12.065 | 12.065 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.643 | 1.643 | 1.643 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.187 | 2.187 | 2.187 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.658 | 2.658 | 2.658 | 1 |
| record_by_id (after stop) | latency max | ms | 84.687 | 84.687 | 84.687 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.391 | 7.391 | 7.391 | 1 |
| record_by_id (after stop) | latency p95 | ms | 11.852 | 11.852 | 11.852 | 1 |
| record_by_id (after stop) | latency p99 | ms | 84.687 | 84.687 | 84.687 | 1 |
| record_by_id (before recording) | latency max | ms | 408.011 | 408.011 | 408.011 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.587 | 2.587 | 2.587 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.318 | 4.318 | 4.318 | 1 |
| record_by_id (before recording) | latency p99 | ms | 408.011 | 408.011 | 408.011 | 1 |
| record_by_id (recording) | latency max | ms | 1007.474 | 1007.474 | 1007.474 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.582 | 2.582 | 2.582 | 1 |
| record_by_id (recording) | latency p95 | ms | 20.415 | 20.415 | 20.415 | 1 |
| record_by_id (recording) | latency p99 | ms | 346.327 | 346.327 | 346.327 | 1 |
| record_delete (recording) | latency max | ms | 334.946 | 334.946 | 334.946 | 1 |
| record_delete (recording) | latency p50 | ms | 15.912 | 15.912 | 15.912 | 1 |
| record_delete (recording) | latency p95 | ms | 131.814 | 131.814 | 131.814 | 1 |
| record_delete (recording) | latency p99 | ms | 334.946 | 334.946 | 334.946 | 1 |
| recording | cgroup_current max | bytes | 1178775552 | 1178775552 | 1178775552 | 1 |
| recording | cgroup_current p50 | bytes | 1040756736 | 1040756736 | 1040756736 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642113 | 642113 | 642113 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 192.619 | 192.619 | 192.619 | 1 |
| recording | start_delay p50 | ms | 31.566 | 31.566 | 31.566 | 1 |
| recording | start_request max | ms | 302.902 | 302.902 | 302.902 | 1 |
| recording | start_request p50 | ms | 25.672 | 25.672 | 25.672 | 1 |
| recording | stop_delay max | ms | 123.745 | 123.745 | 123.745 | 1 |
| recording | stop_delay p50 | ms | -5.914 | -5.914 | -5.914 | 1 |
| recording | stop_request max | ms | 131.884 | 131.884 | 131.884 | 1 |
| recording | stop_request p50 | ms | 0.664 | 0.664 | 0.664 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 46 | 46 | 46 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 280.852 | 280.852 | 280.852 | 1 |
| records_list (after stop) | latency p50 | ms | 171.045 | 171.045 | 171.045 | 1 |
| records_list (after stop) | latency p95 | ms | 226.829 | 226.829 | 226.829 | 1 |
| records_list (after stop) | latency p99 | ms | 280.852 | 280.852 | 280.852 | 1 |
| records_list (before recording) | latency max | ms | 243.046 | 243.046 | 243.046 | 1 |
| records_list (before recording) | latency p50 | ms | 154.79 | 154.79 | 154.79 | 1 |
| records_list (before recording) | latency p95 | ms | 163.829 | 163.829 | 163.829 | 1 |
| records_list (before recording) | latency p99 | ms | 243.046 | 243.046 | 243.046 | 1 |
| records_list (recording) | latency max | ms | 1052.671 | 1052.671 | 1052.671 | 1 |
| records_list (recording) | latency p50 | ms | 154.043 | 154.043 | 154.043 | 1 |
| records_list (recording) | latency p95 | ms | 160.495 | 160.495 | 160.495 | 1 |
| records_list (recording) | latency p99 | ms | 290.776 | 290.776 | 290.776 | 1 |
| whole_run | cgroup_peak | bytes | 1220591616 | 1220591616 | 1220591616 | 1 |
| whole_run | cpu_ms | ms | 174330 | 174330 | 174330 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 622940160 | 622940160 | 622940160 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
