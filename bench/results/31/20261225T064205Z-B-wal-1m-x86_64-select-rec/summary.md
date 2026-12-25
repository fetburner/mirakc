# B-wal-1m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:42:05+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 23.954 | 23.954 | 23.954 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 9.026 | 9.026 | 9.026 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 16.604 | 16.604 | 16.604 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 23.954 | 23.954 | 23.954 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.962 | 3.962 | 3.962 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.576 | 1.576 | 1.576 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.752 | 2.752 | 2.752 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.962 | 3.962 | 3.962 | 1 |
| programs_by_service (recording) | latency max | ms | 10.579 | 10.579 | 10.579 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.32 | 2.32 | 2.32 | 1 |
| programs_by_service (recording) | latency p95 | ms | 4.611 | 4.611 | 4.611 | 1 |
| programs_by_service (recording) | latency p99 | ms | 5.96 | 5.96 | 5.96 | 1 |
| record_by_id (after stop) | latency max | ms | 20.956 | 20.956 | 20.956 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.452 | 10.452 | 10.452 | 1 |
| record_by_id (after stop) | latency p95 | ms | 16.758 | 16.758 | 16.758 | 1 |
| record_by_id (after stop) | latency p99 | ms | 20.956 | 20.956 | 20.956 | 1 |
| record_by_id (before recording) | latency max | ms | 29.564 | 29.564 | 29.564 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.985 | 3.985 | 3.985 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.967 | 5.967 | 5.967 | 1 |
| record_by_id (before recording) | latency p99 | ms | 29.564 | 29.564 | 29.564 | 1 |
| record_by_id (recording) | latency max | ms | 66.652 | 66.652 | 66.652 | 1 |
| record_by_id (recording) | latency p50 | ms | 4.631 | 4.631 | 4.631 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.806 | 6.806 | 6.806 | 1 |
| record_by_id (recording) | latency p99 | ms | 22.841 | 22.841 | 22.841 | 1 |
| record_delete (recording) | latency max | ms | 192.893 | 192.893 | 192.893 | 1 |
| record_delete (recording) | latency p50 | ms | 7.642 | 7.642 | 7.642 | 1 |
| record_delete (recording) | latency p95 | ms | 86.614 | 86.614 | 86.614 | 1 |
| record_delete (recording) | latency p99 | ms | 192.893 | 192.893 | 192.893 | 1 |
| recording | cgroup_current max | bytes | 842649600 | 842649600 | 842649600 | 1 |
| recording | cgroup_current p50 | bytes | 828305408 | 828305408 | 828305408 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641764 | 641764 | 641764 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 51.991 | 51.991 | 51.991 | 1 |
| recording | start_delay p50 | ms | 36.928 | 36.928 | 36.928 | 1 |
| recording | start_request max | ms | 195.183 | 195.183 | 195.183 | 1 |
| recording | start_request p50 | ms | 5.402 | 5.402 | 5.402 | 1 |
| recording | stop_delay max | ms | 50.135 | 50.135 | 50.135 | 1 |
| recording | stop_delay p50 | ms | -5.742 | -5.742 | -5.742 | 1 |
| recording | stop_request max | ms | 63 | 63 | 63 | 1 |
| recording | stop_request p50 | ms | 1.403 | 1.403 | 1.403 | 1 |
| recording | truncated_bytes max | bytes | 144 | 144 | 144 | 1 |
| recording | truncated_bytes p50 | bytes | 40 | 40 | 40 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 394.43 | 394.43 | 394.43 | 1 |
| records_list (after stop) | latency p50 | ms | 169.095 | 169.095 | 169.095 | 1 |
| records_list (after stop) | latency p95 | ms | 363.114 | 363.114 | 363.114 | 1 |
| records_list (after stop) | latency p99 | ms | 394.43 | 394.43 | 394.43 | 1 |
| records_list (before recording) | latency max | ms | 301.756 | 301.756 | 301.756 | 1 |
| records_list (before recording) | latency p50 | ms | 136.965 | 136.965 | 136.965 | 1 |
| records_list (before recording) | latency p95 | ms | 146.716 | 146.716 | 146.716 | 1 |
| records_list (before recording) | latency p99 | ms | 301.756 | 301.756 | 301.756 | 1 |
| records_list (recording) | latency max | ms | 295.335 | 295.335 | 295.335 | 1 |
| records_list (recording) | latency p50 | ms | 140.201 | 140.201 | 140.201 | 1 |
| records_list (recording) | latency p95 | ms | 148.571 | 148.571 | 148.571 | 1 |
| records_list (recording) | latency p99 | ms | 196.094 | 196.094 | 196.094 | 1 |
| schedule_add (after stop) | latency max | ms | 272.354 | 272.354 | 272.354 | 1 |
| schedule_add (after stop) | latency p50 | ms | 19.93 | 19.93 | 19.93 | 1 |
| schedule_add (after stop) | latency p95 | ms | 117.412 | 117.412 | 117.412 | 1 |
| schedule_add (after stop) | latency p99 | ms | 272.354 | 272.354 | 272.354 | 1 |
| schedule_add (before recording) | latency max | ms | 218.867 | 218.867 | 218.867 | 1 |
| schedule_add (before recording) | latency p50 | ms | 1.553 | 1.553 | 1.553 | 1 |
| schedule_add (before recording) | latency p95 | ms | 6.233 | 6.233 | 6.233 | 1 |
| schedule_add (before recording) | latency p99 | ms | 161.58 | 161.58 | 161.58 | 1 |
| schedule_add (recording) | latency max | ms | 284.829 | 284.829 | 284.829 | 1 |
| schedule_add (recording) | latency p50 | ms | 5.706 | 5.706 | 5.706 | 1 |
| schedule_add (recording) | latency p95 | ms | 33.059 | 33.059 | 33.059 | 1 |
| schedule_add (recording) | latency p99 | ms | 67.232 | 67.232 | 67.232 | 1 |
| whole_run | cgroup_peak | bytes | 899960832 | 899960832 | 899960832 | 1 |
| whole_run | cpu_ms | ms | 154550 | 154550 | 154550 | 1 |
| whole_run | database_file_updates | count | 33 | 33 | 33 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 324141056 | 324141056 | 324141056 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
