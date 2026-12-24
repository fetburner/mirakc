# B-delete (aarch64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:53:14+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.031 | 11.031 | 11.031 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.311 | 6.311 | 6.311 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.963 | 9.963 | 9.963 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.031 | 11.031 | 11.031 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.588 | 5.588 | 5.588 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.246 | 1.246 | 1.246 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 4.049 | 4.049 | 4.049 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.588 | 5.588 | 5.588 | 1 |
| programs_by_service (recording) | latency max | ms | 4.855 | 4.855 | 4.855 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.534 | 1.534 | 1.534 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.074 | 2.074 | 2.074 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.706 | 3.706 | 3.706 | 1 |
| record_by_id (after stop) | latency max | ms | 14.766 | 14.766 | 14.766 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.392 | 8.392 | 8.392 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.598 | 14.598 | 14.598 | 1 |
| record_by_id (after stop) | latency p99 | ms | 14.766 | 14.766 | 14.766 | 1 |
| record_by_id (before recording) | latency max | ms | 4.513 | 4.513 | 4.513 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.761 | 2.761 | 2.761 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.688 | 3.688 | 3.688 | 1 |
| record_by_id (before recording) | latency p99 | ms | 4.513 | 4.513 | 4.513 | 1 |
| record_by_id (recording) | latency max | ms | 111.178 | 111.178 | 111.178 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.899 | 2.899 | 2.899 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.867 | 3.867 | 3.867 | 1 |
| record_by_id (recording) | latency p99 | ms | 12.15 | 12.15 | 12.15 | 1 |
| record_delete (recording) | latency max | ms | 145.205 | 145.205 | 145.205 | 1 |
| record_delete (recording) | latency p50 | ms | 12.94 | 12.94 | 12.94 | 1 |
| record_delete (recording) | latency p95 | ms | 119.987 | 119.987 | 119.987 | 1 |
| record_delete (recording) | latency p99 | ms | 145.205 | 145.205 | 145.205 | 1 |
| recording | cgroup_current max | bytes | 993677312 | 993677312 | 993677312 | 1 |
| recording | cgroup_current p50 | bytes | 936378368 | 936378368 | 936378368 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 97.151 | 97.151 | 97.151 | 1 |
| recording | start_delay p50 | ms | 25.329 | 25.329 | 25.329 | 1 |
| recording | start_request max | ms | 77.664 | 77.664 | 77.664 | 1 |
| recording | start_request p50 | ms | 7.919 | 7.919 | 7.919 | 1 |
| recording | stop_delay max | ms | 8.843 | 8.843 | 8.843 | 1 |
| recording | stop_delay p50 | ms | -7.561 | -7.561 | -7.561 | 1 |
| recording | stop_request max | ms | 13.639 | 13.639 | 13.639 | 1 |
| recording | stop_request p50 | ms | 1.128 | 1.128 | 1.128 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 152 | 152 | 152 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 239.198 | 239.198 | 239.198 | 1 |
| records_list (after stop) | latency p50 | ms | 112.881 | 112.881 | 112.881 | 1 |
| records_list (after stop) | latency p95 | ms | 178.145 | 178.145 | 178.145 | 1 |
| records_list (after stop) | latency p99 | ms | 239.198 | 239.198 | 239.198 | 1 |
| records_list (before recording) | latency max | ms | 162.181 | 162.181 | 162.181 | 1 |
| records_list (before recording) | latency p50 | ms | 96.448 | 96.448 | 96.448 | 1 |
| records_list (before recording) | latency p95 | ms | 113.337 | 113.337 | 113.337 | 1 |
| records_list (before recording) | latency p99 | ms | 162.181 | 162.181 | 162.181 | 1 |
| records_list (recording) | latency max | ms | 202.446 | 202.446 | 202.446 | 1 |
| records_list (recording) | latency p50 | ms | 97.159 | 97.159 | 97.159 | 1 |
| records_list (recording) | latency p95 | ms | 106.589 | 106.589 | 106.589 | 1 |
| records_list (recording) | latency p99 | ms | 164.319 | 164.319 | 164.319 | 1 |
| whole_run | cgroup_peak | bytes | 1040273408 | 1040273408 | 1040273408 | 1 |
| whole_run | cpu_ms | ms | 135160 | 135160 | 135160 | 1 |
| whole_run | database_file_updates | count | 238 | 238 | 238 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 466628608 | 466628608 | 466628608 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
