# B-wal (x86_64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:38:26+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 8.866 | 8.866 | 8.866 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.677 | 4.677 | 4.677 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.326 | 7.326 | 7.326 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 8.866 | 8.866 | 8.866 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.383 | 3.383 | 3.383 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.451 | 1.451 | 1.451 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.312 | 2.312 | 2.312 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.383 | 3.383 | 3.383 | 1 |
| programs_by_service (recording) | latency max | ms | 4.958 | 4.958 | 4.958 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.67 | 1.67 | 1.67 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.488 | 2.488 | 2.488 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.123 | 3.123 | 3.123 | 1 |
| record_by_id (after stop) | latency max | ms | 100.369 | 100.369 | 100.369 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.845 | 8.845 | 8.845 | 1 |
| record_by_id (after stop) | latency p95 | ms | 15.332 | 15.332 | 15.332 | 1 |
| record_by_id (after stop) | latency p99 | ms | 100.369 | 100.369 | 100.369 | 1 |
| record_by_id (before recording) | latency max | ms | 135.043 | 135.043 | 135.043 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.175 | 3.175 | 3.175 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.222 | 5.222 | 5.222 | 1 |
| record_by_id (before recording) | latency p99 | ms | 135.043 | 135.043 | 135.043 | 1 |
| record_by_id (recording) | latency max | ms | 934.636 | 934.636 | 934.636 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.076 | 3.076 | 3.076 | 1 |
| record_by_id (recording) | latency p95 | ms | 8.321 | 8.321 | 8.321 | 1 |
| record_by_id (recording) | latency p99 | ms | 89.746 | 89.746 | 89.746 | 1 |
| record_delete (recording) | latency max | ms | 272.131 | 272.131 | 272.131 | 1 |
| record_delete (recording) | latency p50 | ms | 8.023 | 8.023 | 8.023 | 1 |
| record_delete (recording) | latency p95 | ms | 141.758 | 141.758 | 141.758 | 1 |
| record_delete (recording) | latency p99 | ms | 272.131 | 272.131 | 272.131 | 1 |
| recording | cgroup_current max | bytes | 852258816 | 852258816 | 852258816 | 1 |
| recording | cgroup_current p50 | bytes | 831795200 | 831795200 | 831795200 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640893 | 640893 | 640893 | 1 |
| recording | packets p50 | packets | 638627 | 638627 | 638627 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 387.351 | 387.351 | 387.351 | 1 |
| recording | start_delay p50 | ms | 36.023 | 36.023 | 36.023 | 1 |
| recording | start_request max | ms | 399.712 | 399.712 | 399.712 | 1 |
| recording | start_request p50 | ms | 9.586 | 9.586 | 9.586 | 1 |
| recording | stop_delay max | ms | 46.295 | 46.295 | 46.295 | 1 |
| recording | stop_delay p50 | ms | -3.592 | -3.592 | -3.592 | 1 |
| recording | stop_request max | ms | 53.099 | 53.099 | 53.099 | 1 |
| recording | stop_request p50 | ms | 1.533 | 1.533 | 1.533 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 259.922 | 259.922 | 259.922 | 1 |
| records_list (after stop) | latency p50 | ms | 124.309 | 124.309 | 124.309 | 1 |
| records_list (after stop) | latency p95 | ms | 235.485 | 235.485 | 235.485 | 1 |
| records_list (after stop) | latency p99 | ms | 259.922 | 259.922 | 259.922 | 1 |
| records_list (before recording) | latency max | ms | 144.102 | 144.102 | 144.102 | 1 |
| records_list (before recording) | latency p50 | ms | 103.599 | 103.599 | 103.599 | 1 |
| records_list (before recording) | latency p95 | ms | 126.221 | 126.221 | 126.221 | 1 |
| records_list (before recording) | latency p99 | ms | 144.102 | 144.102 | 144.102 | 1 |
| records_list (recording) | latency max | ms | 399.576 | 399.576 | 399.576 | 1 |
| records_list (recording) | latency p50 | ms | 104.365 | 104.365 | 104.365 | 1 |
| records_list (recording) | latency p95 | ms | 111.869 | 111.869 | 111.869 | 1 |
| records_list (recording) | latency p99 | ms | 189.258 | 189.258 | 189.258 | 1 |
| schedule_add (after stop) | latency max | ms | 224.279 | 224.279 | 224.279 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.563 | 6.563 | 6.563 | 1 |
| schedule_add (after stop) | latency p95 | ms | 213.263 | 213.263 | 213.263 | 1 |
| schedule_add (after stop) | latency p99 | ms | 224.279 | 224.279 | 224.279 | 1 |
| schedule_add (before recording) | latency max | ms | 193.06 | 193.06 | 193.06 | 1 |
| schedule_add (before recording) | latency p50 | ms | 4.222 | 4.222 | 4.222 | 1 |
| schedule_add (before recording) | latency p95 | ms | 134.391 | 134.391 | 134.391 | 1 |
| schedule_add (before recording) | latency p99 | ms | 145.907 | 145.907 | 145.907 | 1 |
| schedule_add (recording) | latency max | ms | 1183.372 | 1183.372 | 1183.372 | 1 |
| schedule_add (recording) | latency p50 | ms | 3.428 | 3.428 | 3.428 | 1 |
| schedule_add (recording) | latency p95 | ms | 138.734 | 138.734 | 138.734 | 1 |
| schedule_add (recording) | latency p99 | ms | 172.792 | 172.792 | 172.792 | 1 |
| whole_run | cgroup_peak | bytes | 904937472 | 904937472 | 904937472 | 1 |
| whole_run | cpu_ms | ms | 141300 | 141300 | 141300 | 1 |
| whole_run | database_file_updates | count | 27 | 27 | 27 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 358150144 | 358150144 | 358150144 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
