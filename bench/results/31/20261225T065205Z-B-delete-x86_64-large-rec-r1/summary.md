# B-delete (x86_64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:52:05+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 8.443 | 8.443 | 8.443 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.027 | 3.027 | 3.027 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 8.399 | 8.399 | 8.399 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 8.443 | 8.443 | 8.443 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.884 | 1.884 | 1.884 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.031 | 1.031 | 1.031 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.492 | 1.492 | 1.492 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.884 | 1.884 | 1.884 | 1 |
| programs_by_service (recording) | latency max | ms | 6.836 | 6.836 | 6.836 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.236 | 1.236 | 1.236 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.727 | 1.727 | 1.727 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.196 | 2.196 | 2.196 | 1 |
| record_by_id (after stop) | latency max | ms | 307.454 | 307.454 | 307.454 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.006 | 6.006 | 6.006 | 1 |
| record_by_id (after stop) | latency p95 | ms | 148.189 | 148.189 | 148.189 | 1 |
| record_by_id (after stop) | latency p99 | ms | 307.454 | 307.454 | 307.454 | 1 |
| record_by_id (before recording) | latency max | ms | 100.99 | 100.99 | 100.99 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.057 | 2.057 | 2.057 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.449 | 3.449 | 3.449 | 1 |
| record_by_id (before recording) | latency p99 | ms | 100.99 | 100.99 | 100.99 | 1 |
| record_by_id (recording) | latency max | ms | 735.639 | 735.639 | 735.639 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.214 | 2.214 | 2.214 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.087 | 3.087 | 3.087 | 1 |
| record_by_id (recording) | latency p99 | ms | 46.699 | 46.699 | 46.699 | 1 |
| record_delete (recording) | latency max | ms | 191.351 | 191.351 | 191.351 | 1 |
| record_delete (recording) | latency p50 | ms | 3.787 | 3.787 | 3.787 | 1 |
| record_delete (recording) | latency p95 | ms | 129.916 | 129.916 | 129.916 | 1 |
| record_delete (recording) | latency p99 | ms | 191.351 | 191.351 | 191.351 | 1 |
| recording | cgroup_current max | bytes | 854454272 | 854454272 | 854454272 | 1 |
| recording | cgroup_current p50 | bytes | 811225088 | 811225088 | 811225088 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640370 | 640370 | 640370 | 1 |
| recording | packets p50 | packets | 638452.5 | 638452.5 | 638452.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 109.399 | 109.399 | 109.399 | 1 |
| recording | start_delay p50 | ms | 26.104 | 26.104 | 26.104 | 1 |
| recording | start_request max | ms | 191.219 | 191.219 | 191.219 | 1 |
| recording | start_request p50 | ms | 6.364 | 6.364 | 6.364 | 1 |
| recording | stop_delay max | ms | 38.154 | 38.154 | 38.154 | 1 |
| recording | stop_delay p50 | ms | -1.21 | -1.21 | -1.21 | 1 |
| recording | stop_request max | ms | 48.374 | 48.374 | 48.374 | 1 |
| recording | stop_request p50 | ms | 0.464 | 0.464 | 0.464 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 317.071 | 317.071 | 317.071 | 1 |
| records_list (after stop) | latency p50 | ms | 129.839 | 129.839 | 129.839 | 1 |
| records_list (after stop) | latency p95 | ms | 219.742 | 219.742 | 219.742 | 1 |
| records_list (after stop) | latency p99 | ms | 317.071 | 317.071 | 317.071 | 1 |
| records_list (before recording) | latency max | ms | 228.766 | 228.766 | 228.766 | 1 |
| records_list (before recording) | latency p50 | ms | 109.274 | 109.274 | 109.274 | 1 |
| records_list (before recording) | latency p95 | ms | 121.715 | 121.715 | 121.715 | 1 |
| records_list (before recording) | latency p99 | ms | 228.766 | 228.766 | 228.766 | 1 |
| records_list (recording) | latency max | ms | 391.51 | 391.51 | 391.51 | 1 |
| records_list (recording) | latency p50 | ms | 111.585 | 111.585 | 111.585 | 1 |
| records_list (recording) | latency p95 | ms | 120.127 | 120.127 | 120.127 | 1 |
| records_list (recording) | latency p99 | ms | 158.031 | 158.031 | 158.031 | 1 |
| whole_run | cgroup_peak | bytes | 896323584 | 896323584 | 896323584 | 1 |
| whole_run | cpu_ms | ms | 140350 | 140350 | 140350 | 1 |
| whole_run | database_file_updates | count | 234 | 234 | 234 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 341397504 | 341397504 | 341397504 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
