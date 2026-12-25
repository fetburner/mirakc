# A-prime (aarch64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T06:48:13+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 142.044 | 142.044 | 142.044 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.442 | 6.442 | 6.442 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.073 | 11.073 | 11.073 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 142.044 | 142.044 | 142.044 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.294 | 2.294 | 2.294 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.426 | 1.426 | 1.426 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.158 | 2.158 | 2.158 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.294 | 2.294 | 2.294 | 1 |
| programs_by_service (recording) | latency max | ms | 110.372 | 110.372 | 110.372 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.782 | 1.782 | 1.782 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.576 | 2.576 | 2.576 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.219 | 3.219 | 3.219 | 1 |
| record_by_id (after stop) | latency max | ms | 509.012 | 509.012 | 509.012 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.615 | 8.615 | 8.615 | 1 |
| record_by_id (after stop) | latency p95 | ms | 56.762 | 56.762 | 56.762 | 1 |
| record_by_id (after stop) | latency p99 | ms | 509.012 | 509.012 | 509.012 | 1 |
| record_by_id (before recording) | latency max | ms | 197.584 | 197.584 | 197.584 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.662 | 2.662 | 2.662 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.76 | 3.76 | 3.76 | 1 |
| record_by_id (before recording) | latency p99 | ms | 197.584 | 197.584 | 197.584 | 1 |
| record_by_id (recording) | latency max | ms | 399.094 | 399.094 | 399.094 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.696 | 2.696 | 2.696 | 1 |
| record_by_id (recording) | latency p95 | ms | 23.614 | 23.614 | 23.614 | 1 |
| record_by_id (recording) | latency p99 | ms | 126.474 | 126.474 | 126.474 | 1 |
| record_delete (recording) | latency max | ms | 514.686 | 514.686 | 514.686 | 1 |
| record_delete (recording) | latency p50 | ms | 16.754 | 16.754 | 16.754 | 1 |
| record_delete (recording) | latency p95 | ms | 134.103 | 134.103 | 134.103 | 1 |
| record_delete (recording) | latency p99 | ms | 514.686 | 514.686 | 514.686 | 1 |
| recording | cgroup_current max | bytes | 1063342080 | 1063342080 | 1063342080 | 1 |
| recording | cgroup_current p50 | bytes | 1032470528 | 1032470528 | 1032470528 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641241 | 641241 | 641241 | 1 |
| recording | packets p50 | packets | 639324 | 639324 | 639324 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 372.066 | 372.066 | 372.066 | 1 |
| recording | start_delay p50 | ms | 30.388 | 30.388 | 30.388 | 1 |
| recording | start_request max | ms | 514.352 | 514.352 | 514.352 | 1 |
| recording | start_request p50 | ms | 21.001 | 21.001 | 21.001 | 1 |
| recording | stop_delay max | ms | 100.865 | 100.865 | 100.865 | 1 |
| recording | stop_delay p50 | ms | -4.948 | -4.948 | -4.948 | 1 |
| recording | stop_request max | ms | 106.205 | 106.205 | 106.205 | 1 |
| recording | stop_request p50 | ms | 4.857 | 4.857 | 4.857 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 94 | 94 | 94 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 439.658 | 439.658 | 439.658 | 1 |
| records_list (after stop) | latency p50 | ms | 177.742 | 177.742 | 177.742 | 1 |
| records_list (after stop) | latency p95 | ms | 221.673 | 221.673 | 221.673 | 1 |
| records_list (after stop) | latency p99 | ms | 439.658 | 439.658 | 439.658 | 1 |
| records_list (before recording) | latency max | ms | 311.612 | 311.612 | 311.612 | 1 |
| records_list (before recording) | latency p50 | ms | 159.346 | 159.346 | 159.346 | 1 |
| records_list (before recording) | latency p95 | ms | 172.194 | 172.194 | 172.194 | 1 |
| records_list (before recording) | latency p99 | ms | 311.612 | 311.612 | 311.612 | 1 |
| records_list (recording) | latency max | ms | 439.258 | 439.258 | 439.258 | 1 |
| records_list (recording) | latency p50 | ms | 159.337 | 159.337 | 159.337 | 1 |
| records_list (recording) | latency p95 | ms | 165.427 | 165.427 | 165.427 | 1 |
| records_list (recording) | latency p99 | ms | 238.394 | 238.394 | 238.394 | 1 |
| whole_run | cgroup_peak | bytes | 1105010688 | 1105010688 | 1105010688 | 1 |
| whole_run | cpu_ms | ms | 183300 | 183300 | 183300 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 518250496 | 518250496 | 518250496 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
