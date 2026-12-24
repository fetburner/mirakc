# B-delete (x86_64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:49:25+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 180.063 | 180.063 | 180.063 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.768 | 7.768 | 7.768 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 16.535 | 16.535 | 16.535 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 180.063 | 180.063 | 180.063 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.535 | 5.535 | 5.535 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.47 | 1.47 | 1.47 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.913 | 2.913 | 2.913 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.535 | 5.535 | 5.535 | 1 |
| programs_by_service (recording) | latency max | ms | 8.195 | 8.195 | 8.195 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.689 | 1.689 | 1.689 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.023 | 3.023 | 3.023 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.916 | 4.916 | 4.916 | 1 |
| record_by_id (after stop) | latency max | ms | 21.505 | 21.505 | 21.505 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.621 | 10.621 | 10.621 | 1 |
| record_by_id (after stop) | latency p95 | ms | 19.18 | 19.18 | 19.18 | 1 |
| record_by_id (after stop) | latency p99 | ms | 21.505 | 21.505 | 21.505 | 1 |
| record_by_id (before recording) | latency max | ms | 14.048 | 14.048 | 14.048 | 1 |
| record_by_id (before recording) | latency p50 | ms | 4.453 | 4.453 | 4.453 | 1 |
| record_by_id (before recording) | latency p95 | ms | 6.129 | 6.129 | 6.129 | 1 |
| record_by_id (before recording) | latency p99 | ms | 14.048 | 14.048 | 14.048 | 1 |
| record_by_id (recording) | latency max | ms | 58.468 | 58.468 | 58.468 | 1 |
| record_by_id (recording) | latency p50 | ms | 4.722 | 4.722 | 4.722 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.742 | 6.742 | 6.742 | 1 |
| record_by_id (recording) | latency p99 | ms | 17.183 | 17.183 | 17.183 | 1 |
| record_delete (recording) | latency max | ms | 144.06 | 144.06 | 144.06 | 1 |
| record_delete (recording) | latency p50 | ms | 9.273 | 9.273 | 9.273 | 1 |
| record_delete (recording) | latency p95 | ms | 104.171 | 104.171 | 104.171 | 1 |
| record_delete (recording) | latency p99 | ms | 144.06 | 144.06 | 144.06 | 1 |
| recording | cgroup_current max | bytes | 991768576 | 991768576 | 991768576 | 1 |
| recording | cgroup_current p50 | bytes | 974372864 | 974372864 | 974372864 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640370 | 640370 | 640370 | 1 |
| recording | packets p50 | packets | 638888.5 | 638888.5 | 638888.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 153.98 | 153.98 | 153.98 | 1 |
| recording | start_delay p50 | ms | 41.991 | 41.991 | 41.991 | 1 |
| recording | start_request max | ms | 173.316 | 173.316 | 173.316 | 1 |
| recording | start_request p50 | ms | 12.463 | 12.463 | 12.463 | 1 |
| recording | stop_delay max | ms | 89.282 | 89.282 | 89.282 | 1 |
| recording | stop_delay p50 | ms | -5.653 | -5.653 | -5.653 | 1 |
| recording | stop_request max | ms | 96.303 | 96.303 | 96.303 | 1 |
| recording | stop_request p50 | ms | 0.573 | 0.573 | 0.573 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 56 | 56 | 56 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 417.474 | 417.474 | 417.474 | 1 |
| records_list (after stop) | latency p50 | ms | 166.761 | 166.761 | 166.761 | 1 |
| records_list (after stop) | latency p95 | ms | 278.402 | 278.402 | 278.402 | 1 |
| records_list (after stop) | latency p99 | ms | 417.474 | 417.474 | 417.474 | 1 |
| records_list (before recording) | latency max | ms | 206.48 | 206.48 | 206.48 | 1 |
| records_list (before recording) | latency p50 | ms | 142.72 | 142.72 | 142.72 | 1 |
| records_list (before recording) | latency p95 | ms | 164.38 | 164.38 | 164.38 | 1 |
| records_list (before recording) | latency p99 | ms | 206.48 | 206.48 | 206.48 | 1 |
| records_list (recording) | latency max | ms | 237.302 | 237.302 | 237.302 | 1 |
| records_list (recording) | latency p50 | ms | 143.227 | 143.227 | 143.227 | 1 |
| records_list (recording) | latency p95 | ms | 156.031 | 156.031 | 156.031 | 1 |
| records_list (recording) | latency p99 | ms | 208.248 | 208.248 | 208.248 | 1 |
| whole_run | cgroup_peak | bytes | 1057566720 | 1057566720 | 1057566720 | 1 |
| whole_run | cpu_ms | ms | 158720 | 158720 | 158720 | 1 |
| whole_run | database_file_updates | count | 223 | 223 | 223 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 503140352 | 503140352 | 503140352 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
