# B-delete-16m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:09:37+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.635 | 4.635 | 4.635 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.303 | 2.303 | 2.303 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.447 | 4.447 | 4.447 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.635 | 4.635 | 4.635 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.084 | 2.084 | 2.084 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.894 | 0.894 | 0.894 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.166 | 1.166 | 1.166 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.395 | 1.395 | 1.395 | 1 |
| programs_by_service (recording) | latency max | ms | 101.338 | 101.338 | 101.338 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.074 | 1.074 | 1.074 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.413 | 1.413 | 1.413 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.778 | 1.778 | 1.778 | 1 |
| record_by_id (after stop) | latency max | ms | 133.358 | 133.358 | 133.358 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.811 | 4.811 | 4.811 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.692 | 7.692 | 7.692 | 1 |
| record_by_id (after stop) | latency p99 | ms | 133.358 | 133.358 | 133.358 | 1 |
| record_by_id (before recording) | latency max | ms | 105.936 | 105.936 | 105.936 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.158 | 2.158 | 2.158 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.136 | 4.136 | 4.136 | 1 |
| record_by_id (before recording) | latency p99 | ms | 97.956 | 97.956 | 97.956 | 1 |
| record_by_id (recording) | latency max | ms | 243.06 | 243.06 | 243.06 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.039 | 2.039 | 2.039 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.615 | 4.615 | 4.615 | 1 |
| record_by_id (recording) | latency p99 | ms | 63.193 | 63.193 | 63.193 | 1 |
| record_delete (recording) | latency max | ms | 172.366 | 172.366 | 172.366 | 1 |
| record_delete (recording) | latency p50 | ms | 10.994 | 10.994 | 10.994 | 1 |
| record_delete (recording) | latency p95 | ms | 61.65 | 61.65 | 61.65 | 1 |
| record_delete (recording) | latency p99 | ms | 172.366 | 172.366 | 172.366 | 1 |
| recording | cgroup_current max | bytes | 845316096 | 845316096 | 845316096 | 1 |
| recording | cgroup_current p50 | bytes | 826601472 | 826601472 | 826601472 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 638888.5 | 638888.5 | 638888.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 77.24 | 77.24 | 77.24 | 1 |
| recording | start_delay p50 | ms | 17.889 | 17.889 | 17.889 | 1 |
| recording | start_request max | ms | 100.462 | 100.462 | 100.462 | 1 |
| recording | start_request p50 | ms | 5.899 | 5.899 | 5.899 | 1 |
| recording | stop_delay max | ms | 36.55 | 36.55 | 36.55 | 1 |
| recording | stop_delay p50 | ms | -3.19 | -3.19 | -3.19 | 1 |
| recording | stop_request max | ms | 44.043 | 44.043 | 44.043 | 1 |
| recording | stop_request p50 | ms | 1.674 | 1.674 | 1.674 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 94 | 94 | 94 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 226.918 | 226.918 | 226.918 | 1 |
| records_list (after stop) | latency p50 | ms | 90.286 | 90.286 | 90.286 | 1 |
| records_list (after stop) | latency p95 | ms | 144.81 | 144.81 | 144.81 | 1 |
| records_list (after stop) | latency p99 | ms | 226.918 | 226.918 | 226.918 | 1 |
| records_list (before recording) | latency max | ms | 165.603 | 165.603 | 165.603 | 1 |
| records_list (before recording) | latency p50 | ms | 83.994 | 83.994 | 83.994 | 1 |
| records_list (before recording) | latency p95 | ms | 87.188 | 87.188 | 87.188 | 1 |
| records_list (before recording) | latency p99 | ms | 89.963 | 89.963 | 89.963 | 1 |
| records_list (recording) | latency max | ms | 291.075 | 291.075 | 291.075 | 1 |
| records_list (recording) | latency p50 | ms | 83.98 | 83.98 | 83.98 | 1 |
| records_list (recording) | latency p95 | ms | 87.164 | 87.164 | 87.164 | 1 |
| records_list (recording) | latency p99 | ms | 148.817 | 148.817 | 148.817 | 1 |
| schedule_add (after stop) | latency max | ms | 133.512 | 133.512 | 133.512 | 1 |
| schedule_add (after stop) | latency p50 | ms | 12.983 | 12.983 | 12.983 | 1 |
| schedule_add (after stop) | latency p95 | ms | 43.853 | 43.853 | 43.853 | 1 |
| schedule_add (after stop) | latency p99 | ms | 133.512 | 133.512 | 133.512 | 1 |
| schedule_add (before recording) | latency max | ms | 117.417 | 117.417 | 117.417 | 1 |
| schedule_add (before recording) | latency p50 | ms | 10.556 | 10.556 | 10.556 | 1 |
| schedule_add (before recording) | latency p95 | ms | 13.121 | 13.121 | 13.121 | 1 |
| schedule_add (before recording) | latency p99 | ms | 99.348 | 99.348 | 99.348 | 1 |
| schedule_add (recording) | latency max | ms | 310.051 | 310.051 | 310.051 | 1 |
| schedule_add (recording) | latency p50 | ms | 10.799 | 10.799 | 10.799 | 1 |
| schedule_add (recording) | latency p95 | ms | 15.104 | 15.104 | 15.104 | 1 |
| schedule_add (recording) | latency p99 | ms | 78.653 | 78.653 | 78.653 | 1 |
| whole_run | cgroup_peak | bytes | 894103552 | 894103552 | 894103552 | 1 |
| whole_run | cpu_ms | ms | 126800 | 126800 | 126800 | 1 |
| whole_run | database_file_updates | count | 1399 | 1399 | 1399 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 329244672 | 329244672 | 329244672 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
