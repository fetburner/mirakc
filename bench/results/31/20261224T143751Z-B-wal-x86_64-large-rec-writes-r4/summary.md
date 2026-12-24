# B-wal (x86_64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:37:51+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 5.466 | 5.466 | 5.466 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.837 | 2.837 | 2.837 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.14 | 5.14 | 5.14 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 5.466 | 5.466 | 5.466 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.23 | 5.23 | 5.23 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.167 | 1.167 | 1.167 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.895 | 1.895 | 1.895 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.984 | 3.984 | 3.984 | 1 |
| programs_by_service (recording) | latency max | ms | 10.241 | 10.241 | 10.241 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.341 | 1.341 | 1.341 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.785 | 1.785 | 1.785 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.016 | 3.016 | 3.016 | 1 |
| record_by_id (after stop) | latency max | ms | 128.216 | 128.216 | 128.216 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.699 | 5.699 | 5.699 | 1 |
| record_by_id (after stop) | latency p95 | ms | 10.911 | 10.911 | 10.911 | 1 |
| record_by_id (after stop) | latency p99 | ms | 128.216 | 128.216 | 128.216 | 1 |
| record_by_id (before recording) | latency max | ms | 10.365 | 10.365 | 10.365 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.58 | 2.58 | 2.58 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.541 | 4.541 | 4.541 | 1 |
| record_by_id (before recording) | latency p99 | ms | 7.829 | 7.829 | 7.829 | 1 |
| record_by_id (recording) | latency max | ms | 36.998 | 36.998 | 36.998 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.712 | 2.712 | 2.712 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.827 | 3.827 | 3.827 | 1 |
| record_by_id (recording) | latency p99 | ms | 10.1 | 10.1 | 10.1 | 1 |
| record_delete (recording) | latency max | ms | 54.373 | 54.373 | 54.373 | 1 |
| record_delete (recording) | latency p50 | ms | 8.763 | 8.763 | 8.763 | 1 |
| record_delete (recording) | latency p95 | ms | 34.251 | 34.251 | 34.251 | 1 |
| record_delete (recording) | latency p99 | ms | 54.373 | 54.373 | 54.373 | 1 |
| recording | cgroup_current max | bytes | 971087872 | 971087872 | 971087872 | 1 |
| recording | cgroup_current p50 | bytes | 959643648 | 959643648 | 959643648 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640370 | 640370 | 640370 | 1 |
| recording | packets p50 | packets | 638191 | 638191 | 638191 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 69.407 | 69.407 | 69.407 | 1 |
| recording | start_delay p50 | ms | 25.44 | 25.44 | 25.44 | 1 |
| recording | start_request max | ms | 35.678 | 35.678 | 35.678 | 1 |
| recording | start_request p50 | ms | 5.268 | 5.268 | 5.268 | 1 |
| recording | stop_delay max | ms | -0.551 | -0.551 | -0.551 | 1 |
| recording | stop_delay p50 | ms | -5.286 | -5.286 | -5.286 | 1 |
| recording | stop_request max | ms | 9.115 | 9.115 | 9.115 | 1 |
| recording | stop_request p50 | ms | 0.397 | 0.397 | 0.397 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 226.902 | 226.902 | 226.902 | 1 |
| records_list (after stop) | latency p50 | ms | 95.569 | 95.569 | 95.569 | 1 |
| records_list (after stop) | latency p95 | ms | 166.852 | 166.852 | 166.852 | 1 |
| records_list (after stop) | latency p99 | ms | 226.902 | 226.902 | 226.902 | 1 |
| records_list (before recording) | latency max | ms | 192.145 | 192.145 | 192.145 | 1 |
| records_list (before recording) | latency p50 | ms | 81.298 | 81.298 | 81.298 | 1 |
| records_list (before recording) | latency p95 | ms | 88.902 | 88.902 | 88.902 | 1 |
| records_list (before recording) | latency p99 | ms | 108.777 | 108.777 | 108.777 | 1 |
| records_list (recording) | latency max | ms | 124.512 | 124.512 | 124.512 | 1 |
| records_list (recording) | latency p50 | ms | 82.377 | 82.377 | 82.377 | 1 |
| records_list (recording) | latency p95 | ms | 87.094 | 87.094 | 87.094 | 1 |
| records_list (recording) | latency p99 | ms | 107.743 | 107.743 | 107.743 | 1 |
| schedule_add (after stop) | latency max | ms | 112.02 | 112.02 | 112.02 | 1 |
| schedule_add (after stop) | latency p50 | ms | 12.573 | 12.573 | 12.573 | 1 |
| schedule_add (after stop) | latency p95 | ms | 103.641 | 103.641 | 103.641 | 1 |
| schedule_add (after stop) | latency p99 | ms | 112.02 | 112.02 | 112.02 | 1 |
| schedule_add (before recording) | latency max | ms | 105.933 | 105.933 | 105.933 | 1 |
| schedule_add (before recording) | latency p50 | ms | 8.531 | 8.531 | 8.531 | 1 |
| schedule_add (before recording) | latency p95 | ms | 11.833 | 11.833 | 11.833 | 1 |
| schedule_add (before recording) | latency p99 | ms | 17.136 | 17.136 | 17.136 | 1 |
| schedule_add (recording) | latency max | ms | 141.674 | 141.674 | 141.674 | 1 |
| schedule_add (recording) | latency p50 | ms | 9.348 | 9.348 | 9.348 | 1 |
| schedule_add (recording) | latency p95 | ms | 12.164 | 12.164 | 12.164 | 1 |
| schedule_add (recording) | latency p99 | ms | 19.23 | 19.23 | 19.23 | 1 |
| whole_run | cgroup_peak | bytes | 1062264832 | 1062264832 | 1062264832 | 1 |
| whole_run | cpu_ms | ms | 128220 | 128220 | 128220 | 1 |
| whole_run | database_file_updates | count | 24 | 24 | 24 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 480137216 | 480137216 | 480137216 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
