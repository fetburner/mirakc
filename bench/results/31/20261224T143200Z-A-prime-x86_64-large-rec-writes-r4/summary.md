# A-prime (x86_64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T14:32:01+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 8.584 | 8.584 | 8.584 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.014 | 3.014 | 3.014 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.856 | 7.856 | 7.856 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 8.584 | 8.584 | 8.584 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.882 | 4.882 | 4.882 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.106 | 1.106 | 1.106 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.113 | 2.113 | 2.113 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.882 | 4.882 | 4.882 | 1 |
| programs_by_service (recording) | latency max | ms | 10.213 | 10.213 | 10.213 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.312 | 1.312 | 1.312 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.198 | 2.198 | 2.198 | 1 |
| programs_by_service (recording) | latency p99 | ms | 5.301 | 5.301 | 5.301 | 1 |
| record_by_id (after stop) | latency max | ms | 130.676 | 130.676 | 130.676 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.977 | 5.977 | 5.977 | 1 |
| record_by_id (after stop) | latency p95 | ms | 32.257 | 32.257 | 32.257 | 1 |
| record_by_id (after stop) | latency p99 | ms | 130.676 | 130.676 | 130.676 | 1 |
| record_by_id (before recording) | latency max | ms | 99.645 | 99.645 | 99.645 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.826 | 1.826 | 1.826 | 1 |
| record_by_id (before recording) | latency p95 | ms | 6.259 | 6.259 | 6.259 | 1 |
| record_by_id (before recording) | latency p99 | ms | 99.645 | 99.645 | 99.645 | 1 |
| record_by_id (recording) | latency max | ms | 104.151 | 104.151 | 104.151 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.694 | 1.694 | 1.694 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.582 | 6.582 | 6.582 | 1 |
| record_by_id (recording) | latency p99 | ms | 64.83 | 64.83 | 64.83 | 1 |
| record_delete (recording) | latency max | ms | 229.798 | 229.798 | 229.798 | 1 |
| record_delete (recording) | latency p50 | ms | 6.627 | 6.627 | 6.627 | 1 |
| record_delete (recording) | latency p95 | ms | 90.895 | 90.895 | 90.895 | 1 |
| record_delete (recording) | latency p99 | ms | 229.798 | 229.798 | 229.798 | 1 |
| recording | cgroup_current max | bytes | 949374976 | 949374976 | 949374976 | 1 |
| recording | cgroup_current p50 | bytes | 925712384 | 925712384 | 925712384 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640718 | 640718 | 640718 | 1 |
| recording | packets p50 | packets | 638888.5 | 638888.5 | 638888.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 67.494 | 67.494 | 67.494 | 1 |
| recording | start_delay p50 | ms | 26.688 | 26.688 | 26.688 | 1 |
| recording | start_request max | ms | 111.928 | 111.928 | 111.928 | 1 |
| recording | start_request p50 | ms | 15.031 | 15.031 | 15.031 | 1 |
| recording | stop_delay max | ms | 86.451 | 86.451 | 86.451 | 1 |
| recording | stop_delay p50 | ms | -3.523 | -3.523 | -3.523 | 1 |
| recording | stop_request max | ms | 114.972 | 114.972 | 114.972 | 1 |
| recording | stop_request p50 | ms | 0.886 | 0.886 | 0.886 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 94 | 94 | 94 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 216.453 | 216.453 | 216.453 | 1 |
| records_list (after stop) | latency p50 | ms | 134.843 | 134.843 | 134.843 | 1 |
| records_list (after stop) | latency p95 | ms | 205.822 | 205.822 | 205.822 | 1 |
| records_list (after stop) | latency p99 | ms | 216.453 | 216.453 | 216.453 | 1 |
| records_list (before recording) | latency max | ms | 196.971 | 196.971 | 196.971 | 1 |
| records_list (before recording) | latency p50 | ms | 120.827 | 120.827 | 120.827 | 1 |
| records_list (before recording) | latency p95 | ms | 131.74 | 131.74 | 131.74 | 1 |
| records_list (before recording) | latency p99 | ms | 196.971 | 196.971 | 196.971 | 1 |
| records_list (recording) | latency max | ms | 205.582 | 205.582 | 205.582 | 1 |
| records_list (recording) | latency p50 | ms | 122.464 | 122.464 | 122.464 | 1 |
| records_list (recording) | latency p95 | ms | 130.707 | 130.707 | 130.707 | 1 |
| records_list (recording) | latency p99 | ms | 171.324 | 171.324 | 171.324 | 1 |
| schedule_add (after stop) | latency max | ms | 152.627 | 152.627 | 152.627 | 1 |
| schedule_add (after stop) | latency p50 | ms | 8.105 | 8.105 | 8.105 | 1 |
| schedule_add (after stop) | latency p95 | ms | 128.532 | 128.532 | 128.532 | 1 |
| schedule_add (after stop) | latency p99 | ms | 152.627 | 152.627 | 152.627 | 1 |
| schedule_add (before recording) | latency max | ms | 93.683 | 93.683 | 93.683 | 1 |
| schedule_add (before recording) | latency p50 | ms | 5.529 | 5.529 | 5.529 | 1 |
| schedule_add (before recording) | latency p95 | ms | 15.958 | 15.958 | 15.958 | 1 |
| schedule_add (before recording) | latency p99 | ms | 36.94 | 36.94 | 36.94 | 1 |
| schedule_add (recording) | latency max | ms | 230.306 | 230.306 | 230.306 | 1 |
| schedule_add (recording) | latency p50 | ms | 5.77 | 5.77 | 5.77 | 1 |
| schedule_add (recording) | latency p95 | ms | 18.575 | 18.575 | 18.575 | 1 |
| schedule_add (recording) | latency p99 | ms | 157.199 | 157.199 | 157.199 | 1 |
| whole_run | cgroup_peak | bytes | 998273024 | 998273024 | 998273024 | 1 |
| whole_run | cpu_ms | ms | 172890 | 172890 | 172890 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 402800640 | 402800640 | 402800640 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
