# B-wal (aarch64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T16:23:04+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 129.363 | 129.363 | 129.363 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.675 | 6.675 | 6.675 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.75 | 13.75 | 13.75 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 129.363 | 129.363 | 129.363 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.763 | 4.763 | 4.763 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.319 | 1.319 | 1.319 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.513 | 2.513 | 2.513 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.763 | 4.763 | 4.763 | 1 |
| programs_by_service (recording) | latency max | ms | 7.028 | 7.028 | 7.028 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.626 | 1.626 | 1.626 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.516 | 2.516 | 2.516 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.166 | 4.166 | 4.166 | 1 |
| record_by_id (after stop) | latency max | ms | 292.164 | 292.164 | 292.164 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.524 | 8.524 | 8.524 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.914 | 14.914 | 14.914 | 1 |
| record_by_id (after stop) | latency p99 | ms | 292.164 | 292.164 | 292.164 | 1 |
| record_by_id (before recording) | latency max | ms | 19.16 | 19.16 | 19.16 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.304 | 3.304 | 3.304 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.785 | 4.785 | 4.785 | 1 |
| record_by_id (before recording) | latency p99 | ms | 19.16 | 19.16 | 19.16 | 1 |
| record_by_id (recording) | latency max | ms | 762.009 | 762.009 | 762.009 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.218 | 3.218 | 3.218 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.688 | 4.688 | 4.688 | 1 |
| record_by_id (recording) | latency p99 | ms | 47.603 | 47.603 | 47.603 | 1 |
| record_delete (recording) | latency max | ms | 142.932 | 142.932 | 142.932 | 1 |
| record_delete (recording) | latency p50 | ms | 3.822 | 3.822 | 3.822 | 1 |
| record_delete (recording) | latency p95 | ms | 128.73 | 128.73 | 128.73 | 1 |
| record_delete (recording) | latency p99 | ms | 142.932 | 142.932 | 142.932 | 1 |
| recording | cgroup_current max | bytes | 985731072 | 985731072 | 985731072 | 1 |
| recording | cgroup_current p50 | bytes | 965103616 | 965103616 | 965103616 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640718 | 640718 | 640718 | 1 |
| recording | packets p50 | packets | 639498.5 | 639498.5 | 639498.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 102.676 | 102.676 | 102.676 | 1 |
| recording | start_delay p50 | ms | 26.528 | 26.528 | 26.528 | 1 |
| recording | start_request max | ms | 139.678 | 139.678 | 139.678 | 1 |
| recording | start_request p50 | ms | 13.99 | 13.99 | 13.99 | 1 |
| recording | stop_delay max | ms | 9.411 | 9.411 | 9.411 | 1 |
| recording | stop_delay p50 | ms | -8.249 | -8.249 | -8.249 | 1 |
| recording | stop_request max | ms | 14.766 | 14.766 | 14.766 | 1 |
| recording | stop_request p50 | ms | 1.882 | 1.882 | 1.882 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 140.807 | 140.807 | 140.807 | 1 |
| records_list (after stop) | latency p50 | ms | 112.856 | 112.856 | 112.856 | 1 |
| records_list (after stop) | latency p95 | ms | 136.735 | 136.735 | 136.735 | 1 |
| records_list (after stop) | latency p99 | ms | 140.807 | 140.807 | 140.807 | 1 |
| records_list (before recording) | latency max | ms | 209.343 | 209.343 | 209.343 | 1 |
| records_list (before recording) | latency p50 | ms | 96.15 | 96.15 | 96.15 | 1 |
| records_list (before recording) | latency p95 | ms | 111.561 | 111.561 | 111.561 | 1 |
| records_list (before recording) | latency p99 | ms | 209.343 | 209.343 | 209.343 | 1 |
| records_list (recording) | latency max | ms | 754.59 | 754.59 | 754.59 | 1 |
| records_list (recording) | latency p50 | ms | 97.989 | 97.989 | 97.989 | 1 |
| records_list (recording) | latency p95 | ms | 105.945 | 105.945 | 105.945 | 1 |
| records_list (recording) | latency p99 | ms | 169.136 | 169.136 | 169.136 | 1 |
| schedule_add (after stop) | latency max | ms | 306.094 | 306.094 | 306.094 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.596 | 6.596 | 6.596 | 1 |
| schedule_add (after stop) | latency p95 | ms | 86.183 | 86.183 | 86.183 | 1 |
| schedule_add (after stop) | latency p99 | ms | 306.094 | 306.094 | 306.094 | 1 |
| schedule_add (before recording) | latency max | ms | 130.202 | 130.202 | 130.202 | 1 |
| schedule_add (before recording) | latency p50 | ms | 13.273 | 13.273 | 13.273 | 1 |
| schedule_add (before recording) | latency p95 | ms | 126.441 | 126.441 | 126.441 | 1 |
| schedule_add (before recording) | latency p99 | ms | 128.858 | 128.858 | 128.858 | 1 |
| schedule_add (recording) | latency max | ms | 695.286 | 695.286 | 695.286 | 1 |
| schedule_add (recording) | latency p50 | ms | 14.352 | 14.352 | 14.352 | 1 |
| schedule_add (recording) | latency p95 | ms | 130.641 | 130.641 | 130.641 | 1 |
| schedule_add (recording) | latency p99 | ms | 143.224 | 143.224 | 143.224 | 1 |
| whole_run | cgroup_peak | bytes | 1023897600 | 1023897600 | 1023897600 | 1 |
| whole_run | cpu_ms | ms | 135380 | 135380 | 135380 | 1 |
| whole_run | database_file_updates | count | 25 | 25 | 25 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 467685376 | 467685376 | 467685376 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
