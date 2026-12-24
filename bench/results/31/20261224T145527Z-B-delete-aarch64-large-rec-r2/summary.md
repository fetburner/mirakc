# B-delete (aarch64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:55:27+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 13.03 | 13.03 | 13.03 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.349 | 6.349 | 6.349 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.269 | 10.269 | 10.269 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 13.03 | 13.03 | 13.03 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.115 | 2.115 | 2.115 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.321 | 1.321 | 1.321 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.775 | 1.775 | 1.775 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.115 | 2.115 | 2.115 | 1 |
| programs_by_service (recording) | latency max | ms | 5.695 | 5.695 | 5.695 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.62 | 1.62 | 1.62 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.139 | 2.139 | 2.139 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.031 | 3.031 | 3.031 | 1 |
| record_by_id (after stop) | latency max | ms | 625.831 | 625.831 | 625.831 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.64 | 8.64 | 8.64 | 1 |
| record_by_id (after stop) | latency p95 | ms | 36.412 | 36.412 | 36.412 | 1 |
| record_by_id (after stop) | latency p99 | ms | 625.831 | 625.831 | 625.831 | 1 |
| record_by_id (before recording) | latency max | ms | 196.231 | 196.231 | 196.231 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.942 | 2.942 | 2.942 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.079 | 4.079 | 4.079 | 1 |
| record_by_id (before recording) | latency p99 | ms | 196.231 | 196.231 | 196.231 | 1 |
| record_by_id (recording) | latency max | ms | 128.768 | 128.768 | 128.768 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.99 | 2.99 | 2.99 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.204 | 4.204 | 4.204 | 1 |
| record_by_id (recording) | latency p99 | ms | 16.728 | 16.728 | 16.728 | 1 |
| record_delete (recording) | latency max | ms | 352.924 | 352.924 | 352.924 | 1 |
| record_delete (recording) | latency p50 | ms | 9.478 | 9.478 | 9.478 | 1 |
| record_delete (recording) | latency p95 | ms | 135.126 | 135.126 | 135.126 | 1 |
| record_delete (recording) | latency p99 | ms | 352.924 | 352.924 | 352.924 | 1 |
| recording | cgroup_current max | bytes | 1018261504 | 1018261504 | 1018261504 | 1 |
| recording | cgroup_current p50 | bytes | 988356608 | 988356608 | 988356608 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 638627 | 638627 | 638627 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 359.754 | 359.754 | 359.754 | 1 |
| recording | start_delay p50 | ms | 27.246 | 27.246 | 27.246 | 1 |
| recording | start_request max | ms | 341.198 | 341.198 | 341.198 | 1 |
| recording | start_request p50 | ms | 9.895 | 9.895 | 9.895 | 1 |
| recording | stop_delay max | ms | -1.185 | -1.185 | -1.185 | 1 |
| recording | stop_delay p50 | ms | -4.405 | -4.405 | -4.405 | 1 |
| recording | stop_request max | ms | 116.958 | 116.958 | 116.958 | 1 |
| recording | stop_request p50 | ms | 0.981 | 0.981 | 0.981 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 239.692 | 239.692 | 239.692 | 1 |
| records_list (after stop) | latency p50 | ms | 115.755 | 115.755 | 115.755 | 1 |
| records_list (after stop) | latency p95 | ms | 185.501 | 185.501 | 185.501 | 1 |
| records_list (after stop) | latency p99 | ms | 239.692 | 239.692 | 239.692 | 1 |
| records_list (before recording) | latency max | ms | 132.067 | 132.067 | 132.067 | 1 |
| records_list (before recording) | latency p50 | ms | 97.03 | 97.03 | 97.03 | 1 |
| records_list (before recording) | latency p95 | ms | 111.944 | 111.944 | 111.944 | 1 |
| records_list (before recording) | latency p99 | ms | 132.067 | 132.067 | 132.067 | 1 |
| records_list (recording) | latency max | ms | 423.815 | 423.815 | 423.815 | 1 |
| records_list (recording) | latency p50 | ms | 98.688 | 98.688 | 98.688 | 1 |
| records_list (recording) | latency p95 | ms | 106.689 | 106.689 | 106.689 | 1 |
| records_list (recording) | latency p99 | ms | 203.663 | 203.663 | 203.663 | 1 |
| whole_run | cgroup_peak | bytes | 1078407168 | 1078407168 | 1078407168 | 1 |
| whole_run | cpu_ms | ms | 136730 | 136730 | 136730 | 1 |
| whole_run | database_file_updates | count | 247 | 247 | 247 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 502161408 | 502161408 | 502161408 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
