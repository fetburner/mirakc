# B-delete (aarch64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:41:06+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.233 | 4.233 | 4.233 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.134 | 2.134 | 2.134 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.109 | 4.109 | 4.109 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.233 | 4.233 | 4.233 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.374 | 1.374 | 1.374 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.811 | 0.811 | 0.811 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.127 | 1.127 | 1.127 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.207 | 1.207 | 1.207 | 1 |
| programs_by_service (recording) | latency max | ms | 2.37 | 2.37 | 2.37 | 1 |
| programs_by_service (recording) | latency p50 | ms | 0.969 | 0.969 | 0.969 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.183 | 1.183 | 1.183 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.509 | 1.509 | 1.509 | 1 |
| record_by_id (after stop) | latency max | ms | 57.15 | 57.15 | 57.15 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.32 | 4.32 | 4.32 | 1 |
| record_by_id (after stop) | latency p95 | ms | 6.793 | 6.793 | 6.793 | 1 |
| record_by_id (after stop) | latency p99 | ms | 57.15 | 57.15 | 57.15 | 1 |
| record_by_id (before recording) | latency max | ms | 17.701 | 17.701 | 17.701 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.334 | 1.334 | 1.334 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.188 | 2.188 | 2.188 | 1 |
| record_by_id (before recording) | latency p99 | ms | 3.364 | 3.364 | 3.364 | 1 |
| record_by_id (recording) | latency max | ms | 487.035 | 487.035 | 487.035 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.475 | 1.475 | 1.475 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.127 | 2.127 | 2.127 | 1 |
| record_by_id (recording) | latency p99 | ms | 8.207 | 8.207 | 8.207 | 1 |
| record_delete (recording) | latency max | ms | 402.152 | 402.152 | 402.152 | 1 |
| record_delete (recording) | latency p50 | ms | 10.106 | 10.106 | 10.106 | 1 |
| record_delete (recording) | latency p95 | ms | 62.181 | 62.181 | 62.181 | 1 |
| record_delete (recording) | latency p99 | ms | 402.152 | 402.152 | 402.152 | 1 |
| recording | cgroup_current max | bytes | 844050432 | 844050432 | 844050432 | 1 |
| recording | cgroup_current p50 | bytes | 818278400 | 818278400 | 818278400 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639498 | 639498 | 639498 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 563.665 | 563.665 | 563.665 | 1 |
| recording | start_delay p50 | ms | 15.509 | 15.509 | 15.509 | 1 |
| recording | start_request max | ms | 659.862 | 659.862 | 659.862 | 1 |
| recording | start_request p50 | ms | 4.73 | 4.73 | 4.73 | 1 |
| recording | stop_delay max | ms | -0.061 | -0.061 | -0.061 | 1 |
| recording | stop_delay p50 | ms | -7.883 | -7.883 | -7.883 | 1 |
| recording | stop_request max | ms | 76.052 | 76.052 | 76.052 | 1 |
| recording | stop_request p50 | ms | 0.368 | 0.368 | 0.368 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 152 | 152 | 152 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 134.641 | 134.641 | 134.641 | 1 |
| records_list (after stop) | latency p50 | ms | 85.05 | 85.05 | 85.05 | 1 |
| records_list (after stop) | latency p95 | ms | 94.84 | 94.84 | 94.84 | 1 |
| records_list (after stop) | latency p99 | ms | 134.641 | 134.641 | 134.641 | 1 |
| records_list (before recording) | latency max | ms | 167.892 | 167.892 | 167.892 | 1 |
| records_list (before recording) | latency p50 | ms | 77.751 | 77.751 | 77.751 | 1 |
| records_list (before recording) | latency p95 | ms | 80.722 | 80.722 | 80.722 | 1 |
| records_list (before recording) | latency p99 | ms | 122.721 | 122.721 | 122.721 | 1 |
| records_list (recording) | latency max | ms | 160.892 | 160.892 | 160.892 | 1 |
| records_list (recording) | latency p50 | ms | 78.275 | 78.275 | 78.275 | 1 |
| records_list (recording) | latency p95 | ms | 80.787 | 80.787 | 80.787 | 1 |
| records_list (recording) | latency p99 | ms | 103.154 | 103.154 | 103.154 | 1 |
| whole_run | cgroup_peak | bytes | 894693376 | 894693376 | 894693376 | 1 |
| whole_run | cpu_ms | ms | 120080 | 120080 | 120080 | 1 |
| whole_run | database_file_updates | count | 190 | 190 | 190 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 328560640 | 328560640 | 328560640 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
