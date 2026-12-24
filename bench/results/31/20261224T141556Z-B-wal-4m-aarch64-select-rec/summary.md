# B-wal-4m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:15:56+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 136.684 | 136.684 | 136.684 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.832 | 6.832 | 6.832 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 16.073 | 16.073 | 16.073 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 136.684 | 136.684 | 136.684 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.66 | 4.66 | 4.66 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.45 | 1.45 | 1.45 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.39 | 2.39 | 2.39 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.66 | 4.66 | 4.66 | 1 |
| programs_by_service (recording) | latency max | ms | 4.612 | 4.612 | 4.612 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.721 | 1.721 | 1.721 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.451 | 2.451 | 2.451 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.869 | 3.869 | 3.869 | 1 |
| record_by_id (after stop) | latency max | ms | 329.264 | 329.264 | 329.264 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.497 | 8.497 | 8.497 | 1 |
| record_by_id (after stop) | latency p95 | ms | 18.16 | 18.16 | 18.16 | 1 |
| record_by_id (after stop) | latency p99 | ms | 329.264 | 329.264 | 329.264 | 1 |
| record_by_id (before recording) | latency max | ms | 43.848 | 43.848 | 43.848 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.13 | 3.13 | 3.13 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.72 | 4.72 | 4.72 | 1 |
| record_by_id (before recording) | latency p99 | ms | 43.848 | 43.848 | 43.848 | 1 |
| record_by_id (recording) | latency max | ms | 644.603 | 644.603 | 644.603 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.343 | 3.343 | 3.343 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.045 | 5.045 | 5.045 | 1 |
| record_by_id (recording) | latency p99 | ms | 25.549 | 25.549 | 25.549 | 1 |
| record_delete (recording) | latency max | ms | 157.311 | 157.311 | 157.311 | 1 |
| record_delete (recording) | latency p50 | ms | 4.403 | 4.403 | 4.403 | 1 |
| record_delete (recording) | latency p95 | ms | 128.445 | 128.445 | 128.445 | 1 |
| record_delete (recording) | latency p99 | ms | 157.311 | 157.311 | 157.311 | 1 |
| recording | cgroup_current max | bytes | 1009455104 | 1009455104 | 1009455104 | 1 |
| recording | cgroup_current p50 | bytes | 988729344 | 988729344 | 988729344 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639847 | 639847 | 639847 | 1 |
| recording | packets p50 | packets | 639063 | 639063 | 639063 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 160.593 | 160.593 | 160.593 | 1 |
| recording | start_delay p50 | ms | 25.379 | 25.379 | 25.379 | 1 |
| recording | start_request max | ms | 142.378 | 142.378 | 142.378 | 1 |
| recording | start_request p50 | ms | 6.196 | 6.196 | 6.196 | 1 |
| recording | stop_delay max | ms | 7.641 | 7.641 | 7.641 | 1 |
| recording | stop_delay p50 | ms | -5.695 | -5.695 | -5.695 | 1 |
| recording | stop_request max | ms | 15.492 | 15.492 | 15.492 | 1 |
| recording | stop_request p50 | ms | 1.089 | 1.089 | 1.089 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 239.396 | 239.396 | 239.396 | 1 |
| records_list (after stop) | latency p50 | ms | 116.725 | 116.725 | 116.725 | 1 |
| records_list (after stop) | latency p95 | ms | 167.465 | 167.465 | 167.465 | 1 |
| records_list (after stop) | latency p99 | ms | 239.396 | 239.396 | 239.396 | 1 |
| records_list (before recording) | latency max | ms | 214.951 | 214.951 | 214.951 | 1 |
| records_list (before recording) | latency p50 | ms | 99.124 | 99.124 | 99.124 | 1 |
| records_list (before recording) | latency p95 | ms | 116.664 | 116.664 | 116.664 | 1 |
| records_list (before recording) | latency p99 | ms | 214.951 | 214.951 | 214.951 | 1 |
| records_list (recording) | latency max | ms | 922.582 | 922.582 | 922.582 | 1 |
| records_list (recording) | latency p50 | ms | 98.563 | 98.563 | 98.563 | 1 |
| records_list (recording) | latency p95 | ms | 110.966 | 110.966 | 110.966 | 1 |
| records_list (recording) | latency p99 | ms | 133.24 | 133.24 | 133.24 | 1 |
| schedule_add (after stop) | latency max | ms | 482.115 | 482.115 | 482.115 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.682 | 6.682 | 6.682 | 1 |
| schedule_add (after stop) | latency p95 | ms | 134.067 | 134.067 | 134.067 | 1 |
| schedule_add (after stop) | latency p99 | ms | 482.115 | 482.115 | 482.115 | 1 |
| schedule_add (before recording) | latency max | ms | 133.506 | 133.506 | 133.506 | 1 |
| schedule_add (before recording) | latency p50 | ms | 4.267 | 4.267 | 4.267 | 1 |
| schedule_add (before recording) | latency p95 | ms | 126.064 | 126.064 | 126.064 | 1 |
| schedule_add (before recording) | latency p99 | ms | 133.128 | 133.128 | 133.128 | 1 |
| schedule_add (recording) | latency max | ms | 788.613 | 788.613 | 788.613 | 1 |
| schedule_add (recording) | latency p50 | ms | 4.899 | 4.899 | 4.899 | 1 |
| schedule_add (recording) | latency p95 | ms | 131.28 | 131.28 | 131.28 | 1 |
| schedule_add (recording) | latency p99 | ms | 152.827 | 152.827 | 152.827 | 1 |
| whole_run | cgroup_peak | bytes | 1069006848 | 1069006848 | 1069006848 | 1 |
| whole_run | cpu_ms | ms | 137800 | 137800 | 137800 | 1 |
| whole_run | database_file_updates | count | 26 | 26 | 26 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 499822592 | 499822592 | 499822592 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
