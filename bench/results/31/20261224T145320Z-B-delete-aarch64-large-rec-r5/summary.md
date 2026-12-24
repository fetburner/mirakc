# B-delete (aarch64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:53:20+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 135.019 | 135.019 | 135.019 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.423 | 6.423 | 6.423 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.032 | 10.032 | 10.032 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 135.019 | 135.019 | 135.019 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.897 | 5.897 | 5.897 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.373 | 1.373 | 1.373 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.36 | 3.36 | 3.36 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.897 | 5.897 | 5.897 | 1 |
| programs_by_service (recording) | latency max | ms | 6.712 | 6.712 | 6.712 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.65 | 1.65 | 1.65 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.159 | 2.159 | 2.159 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.3 | 3.3 | 3.3 | 1 |
| record_by_id (after stop) | latency max | ms | 70.412 | 70.412 | 70.412 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.737 | 8.737 | 8.737 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.884 | 14.884 | 14.884 | 1 |
| record_by_id (after stop) | latency p99 | ms | 70.412 | 70.412 | 70.412 | 1 |
| record_by_id (before recording) | latency max | ms | 34.054 | 34.054 | 34.054 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.049 | 3.049 | 3.049 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.062 | 4.062 | 4.062 | 1 |
| record_by_id (before recording) | latency p99 | ms | 34.054 | 34.054 | 34.054 | 1 |
| record_by_id (recording) | latency max | ms | 576.02 | 576.02 | 576.02 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.16 | 3.16 | 3.16 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.175 | 4.175 | 4.175 | 1 |
| record_by_id (recording) | latency p99 | ms | 48.101 | 48.101 | 48.101 | 1 |
| record_delete (recording) | latency max | ms | 355.035 | 355.035 | 355.035 | 1 |
| record_delete (recording) | latency p50 | ms | 16.263 | 16.263 | 16.263 | 1 |
| record_delete (recording) | latency p95 | ms | 127.7 | 127.7 | 127.7 | 1 |
| record_delete (recording) | latency p99 | ms | 355.035 | 355.035 | 355.035 | 1 |
| recording | cgroup_current max | bytes | 993280000 | 993280000 | 993280000 | 1 |
| recording | cgroup_current p50 | bytes | 960331776 | 960331776 | 960331776 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 377.773 | 377.773 | 377.773 | 1 |
| recording | start_delay p50 | ms | 26.007 | 26.007 | 26.007 | 1 |
| recording | start_request max | ms | 359.256 | 359.256 | 359.256 | 1 |
| recording | start_request p50 | ms | 8.008 | 8.008 | 8.008 | 1 |
| recording | stop_delay max | ms | 53.124 | 53.124 | 53.124 | 1 |
| recording | stop_delay p50 | ms | -2.422 | -2.422 | -2.422 | 1 |
| recording | stop_request max | ms | 59.615 | 59.615 | 59.615 | 1 |
| recording | stop_request p50 | ms | 2.617 | 2.617 | 2.617 | 1 |
| recording | truncated_bytes max | bytes | 136 | 136 | 136 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 193.452 | 193.452 | 193.452 | 1 |
| records_list (after stop) | latency p50 | ms | 115.042 | 115.042 | 115.042 | 1 |
| records_list (after stop) | latency p95 | ms | 147.822 | 147.822 | 147.822 | 1 |
| records_list (after stop) | latency p99 | ms | 193.452 | 193.452 | 193.452 | 1 |
| records_list (before recording) | latency max | ms | 218.268 | 218.268 | 218.268 | 1 |
| records_list (before recording) | latency p50 | ms | 97.795 | 97.795 | 97.795 | 1 |
| records_list (before recording) | latency p95 | ms | 114.849 | 114.849 | 114.849 | 1 |
| records_list (before recording) | latency p99 | ms | 218.268 | 218.268 | 218.268 | 1 |
| records_list (recording) | latency max | ms | 796.251 | 796.251 | 796.251 | 1 |
| records_list (recording) | latency p50 | ms | 97.646 | 97.646 | 97.646 | 1 |
| records_list (recording) | latency p95 | ms | 105.563 | 105.563 | 105.563 | 1 |
| records_list (recording) | latency p99 | ms | 159.323 | 159.323 | 159.323 | 1 |
| whole_run | cgroup_peak | bytes | 1046200320 | 1046200320 | 1046200320 | 1 |
| whole_run | cpu_ms | ms | 137680 | 137680 | 137680 | 1 |
| whole_run | database_file_updates | count | 244 | 244 | 244 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 479473664 | 479473664 | 479473664 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
