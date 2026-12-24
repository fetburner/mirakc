# B-delete (x86_64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:34:39+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 7.127 | 7.127 | 7.127 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.456 | 2.456 | 2.456 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.714 | 5.714 | 5.714 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 7.127 | 7.127 | 7.127 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.675 | 4.675 | 4.675 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.013 | 1.013 | 1.013 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.776 | 1.776 | 1.776 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.603 | 3.603 | 3.603 | 1 |
| programs_by_service (recording) | latency max | ms | 54.478 | 54.478 | 54.478 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.225 | 1.225 | 1.225 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.575 | 1.575 | 1.575 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.042 | 3.042 | 3.042 | 1 |
| record_by_id (after stop) | latency max | ms | 11.978 | 11.978 | 11.978 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.363 | 5.363 | 5.363 | 1 |
| record_by_id (after stop) | latency p95 | ms | 8.796 | 8.796 | 8.796 | 1 |
| record_by_id (after stop) | latency p99 | ms | 11.978 | 11.978 | 11.978 | 1 |
| record_by_id (before recording) | latency max | ms | 3.827 | 3.827 | 3.827 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.45 | 2.45 | 2.45 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.424 | 3.424 | 3.424 | 1 |
| record_by_id (before recording) | latency p99 | ms | 3.577 | 3.577 | 3.577 | 1 |
| record_by_id (recording) | latency max | ms | 47.48 | 47.48 | 47.48 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.513 | 2.513 | 2.513 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.344 | 3.344 | 3.344 | 1 |
| record_by_id (recording) | latency p99 | ms | 7.932 | 7.932 | 7.932 | 1 |
| record_delete (recording) | latency max | ms | 98.784 | 98.784 | 98.784 | 1 |
| record_delete (recording) | latency p50 | ms | 4.684 | 4.684 | 4.684 | 1 |
| record_delete (recording) | latency p95 | ms | 55.906 | 55.906 | 55.906 | 1 |
| record_delete (recording) | latency p99 | ms | 98.784 | 98.784 | 98.784 | 1 |
| recording | cgroup_current max | bytes | 1043070976 | 1043070976 | 1043070976 | 1 |
| recording | cgroup_current p50 | bytes | 990621696 | 990621696 | 990621696 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639150 | 639150 | 639150 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 40.195 | 40.195 | 40.195 | 1 |
| recording | start_delay p50 | ms | 25.337 | 25.337 | 25.337 | 1 |
| recording | start_request max | ms | 98.969 | 98.969 | 98.969 | 1 |
| recording | start_request p50 | ms | 5.767 | 5.767 | 5.767 | 1 |
| recording | stop_delay max | ms | 44.509 | 44.509 | 44.509 | 1 |
| recording | stop_delay p50 | ms | -4.39 | -4.39 | -4.39 | 1 |
| recording | stop_request max | ms | 50.532 | 50.532 | 50.532 | 1 |
| recording | stop_request p50 | ms | 0.346 | 0.346 | 0.346 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 233.462 | 233.462 | 233.462 | 1 |
| records_list (after stop) | latency p50 | ms | 95.332 | 95.332 | 95.332 | 1 |
| records_list (after stop) | latency p95 | ms | 141.239 | 141.239 | 141.239 | 1 |
| records_list (after stop) | latency p99 | ms | 233.462 | 233.462 | 233.462 | 1 |
| records_list (before recording) | latency max | ms | 124.013 | 124.013 | 124.013 | 1 |
| records_list (before recording) | latency p50 | ms | 82.124 | 82.124 | 82.124 | 1 |
| records_list (before recording) | latency p95 | ms | 97.865 | 97.865 | 97.865 | 1 |
| records_list (before recording) | latency p99 | ms | 109.484 | 109.484 | 109.484 | 1 |
| records_list (recording) | latency max | ms | 138.105 | 138.105 | 138.105 | 1 |
| records_list (recording) | latency p50 | ms | 82.983 | 82.983 | 82.983 | 1 |
| records_list (recording) | latency p95 | ms | 90.753 | 90.753 | 90.753 | 1 |
| records_list (recording) | latency p99 | ms | 119.371 | 119.371 | 119.371 | 1 |
| whole_run | cgroup_peak | bytes | 1091932160 | 1091932160 | 1091932160 | 1 |
| whole_run | cpu_ms | ms | 126940 | 126940 | 126940 | 1 |
| whole_run | database_file_updates | count | 222 | 222 | 222 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 547635200 | 547635200 | 547635200 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
