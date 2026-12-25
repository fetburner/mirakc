# B-wal (aarch64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:36:33+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.442 | 4.442 | 4.442 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.225 | 2.225 | 2.225 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.318 | 4.318 | 4.318 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.442 | 4.442 | 4.442 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.384 | 2.384 | 2.384 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.896 | 0.896 | 0.896 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.177 | 1.177 | 1.177 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.255 | 1.255 | 1.255 | 1 |
| programs_by_service (recording) | latency max | ms | 4.462 | 4.462 | 4.462 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.019 | 1.019 | 1.019 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.254 | 1.254 | 1.254 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.46 | 1.46 | 1.46 | 1 |
| record_by_id (after stop) | latency max | ms | 5.251 | 5.251 | 5.251 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.369 | 3.369 | 3.369 | 1 |
| record_by_id (after stop) | latency p95 | ms | 5.209 | 5.209 | 5.209 | 1 |
| record_by_id (after stop) | latency p99 | ms | 5.251 | 5.251 | 5.251 | 1 |
| record_by_id (before recording) | latency max | ms | 2.57 | 2.57 | 2.57 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.339 | 1.339 | 1.339 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.926 | 1.926 | 1.926 | 1 |
| record_by_id (before recording) | latency p99 | ms | 2 | 2 | 2 | 1 |
| record_by_id (recording) | latency max | ms | 152.91 | 152.91 | 152.91 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.544 | 1.544 | 1.544 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.057 | 2.057 | 2.057 | 1 |
| record_by_id (recording) | latency p99 | ms | 30.188 | 30.188 | 30.188 | 1 |
| record_delete (recording) | latency max | ms | 189.297 | 189.297 | 189.297 | 1 |
| record_delete (recording) | latency p50 | ms | 2.255 | 2.255 | 2.255 | 1 |
| record_delete (recording) | latency p95 | ms | 130.006 | 130.006 | 130.006 | 1 |
| record_delete (recording) | latency p99 | ms | 189.297 | 189.297 | 189.297 | 1 |
| recording | cgroup_current max | bytes | 843104256 | 843104256 | 843104256 | 1 |
| recording | cgroup_current p50 | bytes | 837898240 | 837898240 | 837898240 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640021 | 640021 | 640021 | 1 |
| recording | packets p50 | packets | 638714 | 638714 | 638714 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 253.798 | 253.798 | 253.798 | 1 |
| recording | start_delay p50 | ms | 17.479 | 17.479 | 17.479 | 1 |
| recording | start_request max | ms | 290.052 | 290.052 | 290.052 | 1 |
| recording | start_request p50 | ms | 7.305 | 7.305 | 7.305 | 1 |
| recording | stop_delay max | ms | 37.786 | 37.786 | 37.786 | 1 |
| recording | stop_delay p50 | ms | -5.791 | -5.791 | -5.791 | 1 |
| recording | stop_request max | ms | 46.735 | 46.735 | 46.735 | 1 |
| recording | stop_request p50 | ms | 0.49 | 0.49 | 0.49 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 175.083 | 175.083 | 175.083 | 1 |
| records_list (after stop) | latency p50 | ms | 87.83 | 87.83 | 87.83 | 1 |
| records_list (after stop) | latency p95 | ms | 162.197 | 162.197 | 162.197 | 1 |
| records_list (after stop) | latency p99 | ms | 175.083 | 175.083 | 175.083 | 1 |
| records_list (before recording) | latency max | ms | 169.67 | 169.67 | 169.67 | 1 |
| records_list (before recording) | latency p50 | ms | 81.214 | 81.214 | 81.214 | 1 |
| records_list (before recording) | latency p95 | ms | 86.509 | 86.509 | 86.509 | 1 |
| records_list (before recording) | latency p99 | ms | 141.559 | 141.559 | 141.559 | 1 |
| records_list (recording) | latency max | ms | 180.545 | 180.545 | 180.545 | 1 |
| records_list (recording) | latency p50 | ms | 81.236 | 81.236 | 81.236 | 1 |
| records_list (recording) | latency p95 | ms | 84.469 | 84.469 | 84.469 | 1 |
| records_list (recording) | latency p99 | ms | 93.263 | 93.263 | 93.263 | 1 |
| whole_run | cgroup_peak | bytes | 895746048 | 895746048 | 895746048 | 1 |
| whole_run | cpu_ms | ms | 123310 | 123310 | 123310 | 1 |
| whole_run | database_file_updates | count | 8 | 8 | 8 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 333172736 | 333172736 | 333172736 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
