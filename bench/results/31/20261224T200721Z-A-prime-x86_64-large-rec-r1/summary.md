# A-prime (x86_64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:07:21+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 122.229 | 122.229 | 122.229 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.923 | 2.923 | 2.923 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.634 | 7.634 | 7.634 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 122.229 | 122.229 | 122.229 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.211 | 2.211 | 2.211 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.998 | 0.998 | 0.998 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.271 | 1.271 | 1.271 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.211 | 2.211 | 2.211 | 1 |
| programs_by_service (recording) | latency max | ms | 126.21 | 126.21 | 126.21 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.273 | 1.273 | 1.273 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.742 | 1.742 | 1.742 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.346 | 2.346 | 2.346 | 1 |
| record_by_id (after stop) | latency max | ms | 566.383 | 566.383 | 566.383 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.678 | 5.678 | 5.678 | 1 |
| record_by_id (after stop) | latency p95 | ms | 188.003 | 188.003 | 188.003 | 1 |
| record_by_id (after stop) | latency p99 | ms | 566.383 | 566.383 | 566.383 | 1 |
| record_by_id (before recording) | latency max | ms | 421.402 | 421.402 | 421.402 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.71 | 1.71 | 1.71 | 1 |
| record_by_id (before recording) | latency p95 | ms | 16.569 | 16.569 | 16.569 | 1 |
| record_by_id (before recording) | latency p99 | ms | 421.402 | 421.402 | 421.402 | 1 |
| record_by_id (recording) | latency max | ms | 1516.536 | 1516.536 | 1516.536 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.904 | 1.904 | 1.904 | 1 |
| record_by_id (recording) | latency p95 | ms | 68.409 | 68.409 | 68.409 | 1 |
| record_by_id (recording) | latency p99 | ms | 517.924 | 517.924 | 517.924 | 1 |
| record_delete (recording) | latency max | ms | 591.83 | 591.83 | 591.83 | 1 |
| record_delete (recording) | latency p50 | ms | 42.358 | 42.358 | 42.358 | 1 |
| record_delete (recording) | latency p95 | ms | 328.067 | 328.067 | 328.067 | 1 |
| record_delete (recording) | latency p99 | ms | 591.83 | 591.83 | 591.83 | 1 |
| recording | cgroup_current max | bytes | 1275166720 | 1275166720 | 1275166720 | 1 |
| recording | cgroup_current p50 | bytes | 1229709312 | 1229709312 | 1229709312 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 650653 | 650653 | 650653 | 1 |
| recording | packets p50 | packets | 639237 | 639237 | 639237 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 553.166 | 553.166 | 553.166 | 1 |
| recording | start_delay p50 | ms | 44.878 | 44.878 | 44.878 | 1 |
| recording | start_request max | ms | 659.276 | 659.276 | 659.276 | 1 |
| recording | start_request p50 | ms | 47.465 | 47.465 | 47.465 | 1 |
| recording | stop_delay max | ms | 61.154 | 61.154 | 61.154 | 1 |
| recording | stop_delay p50 | ms | -9.574 | -9.574 | -9.574 | 1 |
| recording | stop_request max | ms | 76.267 | 76.267 | 76.267 | 1 |
| recording | stop_request p50 | ms | 0.296 | 0.296 | 0.296 | 1 |
| recording | truncated_bytes max | bytes | 180 | 180 | 180 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 431.491 | 431.491 | 431.491 | 1 |
| records_list (after stop) | latency p50 | ms | 199.391 | 199.391 | 199.391 | 1 |
| records_list (after stop) | latency p95 | ms | 350.955 | 350.955 | 350.955 | 1 |
| records_list (after stop) | latency p99 | ms | 431.491 | 431.491 | 431.491 | 1 |
| records_list (before recording) | latency max | ms | 284.644 | 284.644 | 284.644 | 1 |
| records_list (before recording) | latency p50 | ms | 173.5 | 173.5 | 173.5 | 1 |
| records_list (before recording) | latency p95 | ms | 212.546 | 212.546 | 212.546 | 1 |
| records_list (before recording) | latency p99 | ms | 284.644 | 284.644 | 284.644 | 1 |
| records_list (recording) | latency max | ms | 788.262 | 788.262 | 788.262 | 1 |
| records_list (recording) | latency p50 | ms | 184.198 | 184.198 | 184.198 | 1 |
| records_list (recording) | latency p95 | ms | 214.919 | 214.919 | 214.919 | 1 |
| records_list (recording) | latency p99 | ms | 463.56 | 463.56 | 463.56 | 1 |
| whole_run | cgroup_peak | bytes | 1333288960 | 1333288960 | 1333288960 | 1 |
| whole_run | cpu_ms | ms | 182210 | 182210 | 182210 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 731811840 | 731811840 | 731811840 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
