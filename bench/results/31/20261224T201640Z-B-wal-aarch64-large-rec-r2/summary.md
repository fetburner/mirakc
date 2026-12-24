# B-wal (aarch64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:16:40+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 141.211 | 141.211 | 141.211 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.361 | 6.361 | 6.361 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.702 | 12.702 | 12.702 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 141.211 | 141.211 | 141.211 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.195 | 2.195 | 2.195 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.38 | 1.38 | 1.38 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.781 | 1.781 | 1.781 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.195 | 2.195 | 2.195 | 1 |
| programs_by_service (recording) | latency max | ms | 6.678 | 6.678 | 6.678 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.691 | 1.691 | 1.691 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.307 | 2.307 | 2.307 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.745 | 2.745 | 2.745 | 1 |
| record_by_id (after stop) | latency max | ms | 18.264 | 18.264 | 18.264 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.136 | 8.136 | 8.136 | 1 |
| record_by_id (after stop) | latency p95 | ms | 11.8 | 11.8 | 11.8 | 1 |
| record_by_id (after stop) | latency p99 | ms | 18.264 | 18.264 | 18.264 | 1 |
| record_by_id (before recording) | latency max | ms | 99.783 | 99.783 | 99.783 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.611 | 2.611 | 2.611 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.669 | 3.669 | 3.669 | 1 |
| record_by_id (before recording) | latency p99 | ms | 99.783 | 99.783 | 99.783 | 1 |
| record_by_id (recording) | latency max | ms | 116.789 | 116.789 | 116.789 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.708 | 2.708 | 2.708 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.438 | 3.438 | 3.438 | 1 |
| record_by_id (recording) | latency p99 | ms | 33.615 | 33.615 | 33.615 | 1 |
| record_delete (recording) | latency max | ms | 141.568 | 141.568 | 141.568 | 1 |
| record_delete (recording) | latency p50 | ms | 12.397 | 12.397 | 12.397 | 1 |
| record_delete (recording) | latency p95 | ms | 133.794 | 133.794 | 133.794 | 1 |
| record_delete (recording) | latency p99 | ms | 141.568 | 141.568 | 141.568 | 1 |
| recording | cgroup_current max | bytes | 856641536 | 856641536 | 856641536 | 1 |
| recording | cgroup_current p50 | bytes | 837603328 | 837603328 | 837603328 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 60.287 | 60.287 | 60.287 | 1 |
| recording | start_delay p50 | ms | 26.754 | 26.754 | 26.754 | 1 |
| recording | start_request max | ms | 153.264 | 153.264 | 153.264 | 1 |
| recording | start_request p50 | ms | 8.858 | 8.858 | 8.858 | 1 |
| recording | stop_delay max | ms | 21.449 | 21.449 | 21.449 | 1 |
| recording | stop_delay p50 | ms | -4.861 | -4.861 | -4.861 | 1 |
| recording | stop_request max | ms | 37.261 | 37.261 | 37.261 | 1 |
| recording | stop_request p50 | ms | 0.63 | 0.63 | 0.63 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 124 | 124 | 124 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 232.031 | 232.031 | 232.031 | 1 |
| records_list (after stop) | latency p50 | ms | 114.646 | 114.646 | 114.646 | 1 |
| records_list (after stop) | latency p95 | ms | 211.494 | 211.494 | 211.494 | 1 |
| records_list (after stop) | latency p99 | ms | 232.031 | 232.031 | 232.031 | 1 |
| records_list (before recording) | latency max | ms | 106.107 | 106.107 | 106.107 | 1 |
| records_list (before recording) | latency p50 | ms | 96.811 | 96.811 | 96.811 | 1 |
| records_list (before recording) | latency p95 | ms | 99.885 | 99.885 | 99.885 | 1 |
| records_list (before recording) | latency p99 | ms | 106.107 | 106.107 | 106.107 | 1 |
| records_list (recording) | latency max | ms | 218.535 | 218.535 | 218.535 | 1 |
| records_list (recording) | latency p50 | ms | 96.454 | 96.454 | 96.454 | 1 |
| records_list (recording) | latency p95 | ms | 100.496 | 100.496 | 100.496 | 1 |
| records_list (recording) | latency p99 | ms | 131.697 | 131.697 | 131.697 | 1 |
| whole_run | cgroup_peak | bytes | 915820544 | 915820544 | 915820544 | 1 |
| whole_run | cpu_ms | ms | 132720 | 132720 | 132720 | 1 |
| whole_run | database_file_updates | count | 9 | 9 | 9 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 335355904 | 335355904 | 335355904 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
