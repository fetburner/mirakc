# B-wal-4m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:25:32+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 21.615 | 21.615 | 21.615 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 9.098 | 9.098 | 9.098 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 16.482 | 16.482 | 16.482 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 21.615 | 21.615 | 21.615 | 1 |
| programs_by_service (before recording) | latency max | ms | 7.118 | 7.118 | 7.118 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.616 | 1.616 | 1.616 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.291 | 3.291 | 3.291 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 7.118 | 7.118 | 7.118 | 1 |
| programs_by_service (recording) | latency max | ms | 63.627 | 63.627 | 63.627 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.192 | 2.192 | 2.192 | 1 |
| programs_by_service (recording) | latency p95 | ms | 4.089 | 4.089 | 4.089 | 1 |
| programs_by_service (recording) | latency p99 | ms | 5.768 | 5.768 | 5.768 | 1 |
| record_by_id (after stop) | latency max | ms | 81.602 | 81.602 | 81.602 | 1 |
| record_by_id (after stop) | latency p50 | ms | 9.829 | 9.829 | 9.829 | 1 |
| record_by_id (after stop) | latency p95 | ms | 18.545 | 18.545 | 18.545 | 1 |
| record_by_id (after stop) | latency p99 | ms | 81.602 | 81.602 | 81.602 | 1 |
| record_by_id (before recording) | latency max | ms | 9.37 | 9.37 | 9.37 | 1 |
| record_by_id (before recording) | latency p50 | ms | 4.039 | 4.039 | 4.039 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.911 | 5.911 | 5.911 | 1 |
| record_by_id (before recording) | latency p99 | ms | 9.37 | 9.37 | 9.37 | 1 |
| record_by_id (recording) | latency max | ms | 64.756 | 64.756 | 64.756 | 1 |
| record_by_id (recording) | latency p50 | ms | 4.525 | 4.525 | 4.525 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.247 | 6.247 | 6.247 | 1 |
| record_by_id (recording) | latency p99 | ms | 20.123 | 20.123 | 20.123 | 1 |
| record_delete (recording) | latency max | ms | 165.42 | 165.42 | 165.42 | 1 |
| record_delete (recording) | latency p50 | ms | 7.085 | 7.085 | 7.085 | 1 |
| record_delete (recording) | latency p95 | ms | 33.279 | 33.279 | 33.279 | 1 |
| record_delete (recording) | latency p99 | ms | 165.42 | 165.42 | 165.42 | 1 |
| recording | cgroup_current max | bytes | 868638720 | 868638720 | 868638720 | 1 |
| recording | cgroup_current p50 | bytes | 857305088 | 857305088 | 857305088 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641241 | 641241 | 641241 | 1 |
| recording | packets p50 | packets | 638801.5 | 638801.5 | 638801.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 180.802 | 180.802 | 180.802 | 1 |
| recording | start_delay p50 | ms | 39.428 | 39.428 | 39.428 | 1 |
| recording | start_request max | ms | 182.21 | 182.21 | 182.21 | 1 |
| recording | start_request p50 | ms | 14.04 | 14.04 | 14.04 | 1 |
| recording | stop_delay max | ms | 90.607 | 90.607 | 90.607 | 1 |
| recording | stop_delay p50 | ms | -4.624 | -4.624 | -4.624 | 1 |
| recording | stop_request max | ms | 103.654 | 103.654 | 103.654 | 1 |
| recording | stop_request p50 | ms | 1.832 | 1.832 | 1.832 | 1 |
| recording | truncated_bytes max | bytes | 164 | 164 | 164 | 1 |
| recording | truncated_bytes p50 | bytes | 94 | 94 | 94 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 385.925 | 385.925 | 385.925 | 1 |
| records_list (after stop) | latency p50 | ms | 165.93 | 165.93 | 165.93 | 1 |
| records_list (after stop) | latency p95 | ms | 343.513 | 343.513 | 343.513 | 1 |
| records_list (after stop) | latency p99 | ms | 385.925 | 385.925 | 385.925 | 1 |
| records_list (before recording) | latency max | ms | 267.795 | 267.795 | 267.795 | 1 |
| records_list (before recording) | latency p50 | ms | 139.595 | 139.595 | 139.595 | 1 |
| records_list (before recording) | latency p95 | ms | 160.035 | 160.035 | 160.035 | 1 |
| records_list (before recording) | latency p99 | ms | 267.795 | 267.795 | 267.795 | 1 |
| records_list (recording) | latency max | ms | 399.884 | 399.884 | 399.884 | 1 |
| records_list (recording) | latency p50 | ms | 141.131 | 141.131 | 141.131 | 1 |
| records_list (recording) | latency p95 | ms | 149.148 | 149.148 | 149.148 | 1 |
| records_list (recording) | latency p99 | ms | 190.898 | 190.898 | 190.898 | 1 |
| schedule_add (after stop) | latency max | ms | 378.818 | 378.818 | 378.818 | 1 |
| schedule_add (after stop) | latency p50 | ms | 13.244 | 13.244 | 13.244 | 1 |
| schedule_add (after stop) | latency p95 | ms | 101.129 | 101.129 | 101.129 | 1 |
| schedule_add (after stop) | latency p99 | ms | 378.818 | 378.818 | 378.818 | 1 |
| schedule_add (before recording) | latency max | ms | 183.396 | 183.396 | 183.396 | 1 |
| schedule_add (before recording) | latency p50 | ms | 2.866 | 2.866 | 2.866 | 1 |
| schedule_add (before recording) | latency p95 | ms | 9.248 | 9.248 | 9.248 | 1 |
| schedule_add (before recording) | latency p99 | ms | 53.167 | 53.167 | 53.167 | 1 |
| schedule_add (recording) | latency max | ms | 278.194 | 278.194 | 278.194 | 1 |
| schedule_add (recording) | latency p50 | ms | 5.555 | 5.555 | 5.555 | 1 |
| schedule_add (recording) | latency p95 | ms | 13.771 | 13.771 | 13.771 | 1 |
| schedule_add (recording) | latency p99 | ms | 83.51 | 83.51 | 83.51 | 1 |
| whole_run | cgroup_peak | bytes | 906203136 | 906203136 | 906203136 | 1 |
| whole_run | cpu_ms | ms | 155450 | 155450 | 155450 | 1 |
| whole_run | database_file_updates | count | 33 | 33 | 33 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 337596416 | 337596416 | 337596416 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
