# A-prime (x86_64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T06:36:29+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 112.031 | 112.031 | 112.031 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.502 | 2.502 | 2.502 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.394 | 5.394 | 5.394 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 112.031 | 112.031 | 112.031 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.66 | 4.66 | 4.66 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.965 | 0.965 | 0.965 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.428 | 1.428 | 1.428 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.66 | 4.66 | 4.66 | 1 |
| programs_by_service (recording) | latency max | ms | 10.375 | 10.375 | 10.375 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.132 | 1.132 | 1.132 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.459 | 1.459 | 1.459 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.915 | 1.915 | 1.915 | 1 |
| record_by_id (after stop) | latency max | ms | 7.326 | 7.326 | 7.326 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.449 | 3.449 | 3.449 | 1 |
| record_by_id (after stop) | latency p95 | ms | 6.98 | 6.98 | 6.98 | 1 |
| record_by_id (after stop) | latency p99 | ms | 7.326 | 7.326 | 7.326 | 1 |
| record_by_id (before recording) | latency max | ms | 21.324 | 21.324 | 21.324 | 1 |
| record_by_id (before recording) | latency p50 | ms | 0.972 | 0.972 | 0.972 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.577 | 2.577 | 2.577 | 1 |
| record_by_id (before recording) | latency p99 | ms | 21.324 | 21.324 | 21.324 | 1 |
| record_by_id (recording) | latency max | ms | 75.917 | 75.917 | 75.917 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.026 | 1.026 | 1.026 | 1 |
| record_by_id (recording) | latency p95 | ms | 1.818 | 1.818 | 1.818 | 1 |
| record_by_id (recording) | latency p99 | ms | 27.817 | 27.817 | 27.817 | 1 |
| record_delete (recording) | latency max | ms | 176.306 | 176.306 | 176.306 | 1 |
| record_delete (recording) | latency p50 | ms | 1.598 | 1.598 | 1.598 | 1 |
| record_delete (recording) | latency p95 | ms | 82.772 | 82.772 | 82.772 | 1 |
| record_delete (recording) | latency p99 | ms | 176.306 | 176.306 | 176.306 | 1 |
| recording | cgroup_current max | bytes | 1038991360 | 1038991360 | 1038991360 | 1 |
| recording | cgroup_current p50 | bytes | 998780928 | 998780928 | 998780928 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 114.621 | 114.621 | 114.621 | 1 |
| recording | start_delay p50 | ms | 25.526 | 25.526 | 25.526 | 1 |
| recording | start_request max | ms | 105.074 | 105.074 | 105.074 | 1 |
| recording | start_request p50 | ms | 12.596 | 12.596 | 12.596 | 1 |
| recording | stop_delay max | ms | 62.016 | 62.016 | 62.016 | 1 |
| recording | stop_delay p50 | ms | -8.985 | -8.985 | -8.985 | 1 |
| recording | stop_request max | ms | 70.785 | 70.785 | 70.785 | 1 |
| recording | stop_request p50 | ms | 0.585 | 0.585 | 0.585 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 56 | 56 | 56 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 234.215 | 234.215 | 234.215 | 1 |
| records_list (after stop) | latency p50 | ms | 128.735 | 128.735 | 128.735 | 1 |
| records_list (after stop) | latency p95 | ms | 178.399 | 178.399 | 178.399 | 1 |
| records_list (after stop) | latency p99 | ms | 234.215 | 234.215 | 234.215 | 1 |
| records_list (before recording) | latency max | ms | 173.422 | 173.422 | 173.422 | 1 |
| records_list (before recording) | latency p50 | ms | 115.079 | 115.079 | 115.079 | 1 |
| records_list (before recording) | latency p95 | ms | 121.664 | 121.664 | 121.664 | 1 |
| records_list (before recording) | latency p99 | ms | 173.422 | 173.422 | 173.422 | 1 |
| records_list (recording) | latency max | ms | 192.502 | 192.502 | 192.502 | 1 |
| records_list (recording) | latency p50 | ms | 116.695 | 116.695 | 116.695 | 1 |
| records_list (recording) | latency p95 | ms | 123.739 | 123.739 | 123.739 | 1 |
| records_list (recording) | latency p99 | ms | 162.606 | 162.606 | 162.606 | 1 |
| whole_run | cgroup_peak | bytes | 1084116992 | 1084116992 | 1084116992 | 1 |
| whole_run | cpu_ms | ms | 158040 | 158040 | 158040 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 485519360 | 485519360 | 485519360 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
