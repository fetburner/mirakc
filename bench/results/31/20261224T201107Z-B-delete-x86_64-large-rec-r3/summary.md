# B-delete (x86_64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:11:07+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 115.937 | 115.937 | 115.937 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.91 | 2.91 | 2.91 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.369 | 5.369 | 5.369 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 115.937 | 115.937 | 115.937 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.792 | 1.792 | 1.792 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.119 | 1.119 | 1.119 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.579 | 1.579 | 1.579 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.686 | 1.686 | 1.686 | 1 |
| programs_by_service (recording) | latency max | ms | 5.193 | 5.193 | 5.193 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.279 | 1.279 | 1.279 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.661 | 1.661 | 1.661 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.984 | 1.984 | 1.984 | 1 |
| record_by_id (after stop) | latency max | ms | 9.59 | 9.59 | 9.59 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.61 | 5.61 | 5.61 | 1 |
| record_by_id (after stop) | latency p95 | ms | 8.315 | 8.315 | 8.315 | 1 |
| record_by_id (after stop) | latency p99 | ms | 9.59 | 9.59 | 9.59 | 1 |
| record_by_id (before recording) | latency max | ms | 4.399 | 4.399 | 4.399 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.947 | 1.947 | 1.947 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.588 | 2.588 | 2.588 | 1 |
| record_by_id (before recording) | latency p99 | ms | 3.096 | 3.096 | 3.096 | 1 |
| record_by_id (recording) | latency max | ms | 64.543 | 64.543 | 64.543 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.766 | 1.766 | 1.766 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.431 | 2.431 | 2.431 | 1 |
| record_by_id (recording) | latency p99 | ms | 4.585 | 4.585 | 4.585 | 1 |
| record_delete (recording) | latency max | ms | 113.016 | 113.016 | 113.016 | 1 |
| record_delete (recording) | latency p50 | ms | 9.998 | 9.998 | 9.998 | 1 |
| record_delete (recording) | latency p95 | ms | 56.03 | 56.03 | 56.03 | 1 |
| record_delete (recording) | latency p99 | ms | 113.016 | 113.016 | 113.016 | 1 |
| recording | cgroup_current max | bytes | 842973184 | 842973184 | 842973184 | 1 |
| recording | cgroup_current p50 | bytes | 818012160 | 818012160 | 818012160 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638976 | 638976 | 638976 | 1 |
| recording | packets p50 | packets | 638540 | 638540 | 638540 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 79.494 | 79.494 | 79.494 | 1 |
| recording | start_delay p50 | ms | 26.288 | 26.288 | 26.288 | 1 |
| recording | start_request max | ms | 62.573 | 62.573 | 62.573 | 1 |
| recording | start_request p50 | ms | 7.756 | 7.756 | 7.756 | 1 |
| recording | stop_delay max | ms | 31.64 | 31.64 | 31.64 | 1 |
| recording | stop_delay p50 | ms | -4.757 | -4.757 | -4.757 | 1 |
| recording | stop_request max | ms | 40.772 | 40.772 | 40.772 | 1 |
| recording | stop_request p50 | ms | 0.482 | 0.482 | 0.482 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 173.275 | 173.275 | 173.275 | 1 |
| records_list (after stop) | latency p50 | ms | 96.067 | 96.067 | 96.067 | 1 |
| records_list (after stop) | latency p95 | ms | 114.708 | 114.708 | 114.708 | 1 |
| records_list (after stop) | latency p99 | ms | 173.275 | 173.275 | 173.275 | 1 |
| records_list (before recording) | latency max | ms | 131.82 | 131.82 | 131.82 | 1 |
| records_list (before recording) | latency p50 | ms | 83.162 | 83.162 | 83.162 | 1 |
| records_list (before recording) | latency p95 | ms | 89.638 | 89.638 | 89.638 | 1 |
| records_list (before recording) | latency p99 | ms | 112.855 | 112.855 | 112.855 | 1 |
| records_list (recording) | latency max | ms | 136.961 | 136.961 | 136.961 | 1 |
| records_list (recording) | latency p50 | ms | 81.924 | 81.924 | 81.924 | 1 |
| records_list (recording) | latency p95 | ms | 88.744 | 88.744 | 88.744 | 1 |
| records_list (recording) | latency p99 | ms | 109.109 | 109.109 | 109.109 | 1 |
| whole_run | cgroup_peak | bytes | 887517184 | 887517184 | 887517184 | 1 |
| whole_run | cpu_ms | ms | 124670 | 124670 | 124670 | 1 |
| whole_run | database_file_updates | count | 219 | 219 | 219 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 339460096 | 339460096 | 339460096 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
