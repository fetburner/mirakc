# B-wal (aarch64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:05:44+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 6.235 | 6.235 | 6.235 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.223 | 2.223 | 2.223 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.461 | 4.461 | 4.461 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 6.235 | 6.235 | 6.235 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.983 | 2.983 | 2.983 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.894 | 0.894 | 0.894 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.232 | 1.232 | 1.232 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.85 | 1.85 | 1.85 | 1 |
| programs_by_service (recording) | latency max | ms | 94.66 | 94.66 | 94.66 | 1 |
| programs_by_service (recording) | latency p50 | ms | 0.985 | 0.985 | 0.985 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.248 | 1.248 | 1.248 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.493 | 1.493 | 1.493 | 1 |
| record_by_id (after stop) | latency max | ms | 13.548 | 13.548 | 13.548 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.417 | 3.417 | 3.417 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.319 | 7.319 | 7.319 | 1 |
| record_by_id (after stop) | latency p99 | ms | 13.548 | 13.548 | 13.548 | 1 |
| record_by_id (before recording) | latency max | ms | 3.135 | 3.135 | 3.135 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.603 | 1.603 | 1.603 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.596 | 2.596 | 2.596 | 1 |
| record_by_id (before recording) | latency p99 | ms | 2.798 | 2.798 | 2.798 | 1 |
| record_by_id (recording) | latency max | ms | 132.331 | 132.331 | 132.331 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.605 | 1.605 | 1.605 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.522 | 2.522 | 2.522 | 1 |
| record_by_id (recording) | latency p99 | ms | 7.703 | 7.703 | 7.703 | 1 |
| record_delete (recording) | latency max | ms | 222.856 | 222.856 | 222.856 | 1 |
| record_delete (recording) | latency p50 | ms | 2.259 | 2.259 | 2.259 | 1 |
| record_delete (recording) | latency p95 | ms | 57.987 | 57.987 | 57.987 | 1 |
| record_delete (recording) | latency p99 | ms | 222.856 | 222.856 | 222.856 | 1 |
| recording | cgroup_current max | bytes | 839925760 | 839925760 | 839925760 | 1 |
| recording | cgroup_current p50 | bytes | 836968448 | 836968448 | 836968448 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639498 | 639498 | 639498 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 125.192 | 125.192 | 125.192 | 1 |
| recording | start_delay p50 | ms | 15.15 | 15.15 | 15.15 | 1 |
| recording | start_request max | ms | 192.233 | 192.233 | 192.233 | 1 |
| recording | start_request p50 | ms | 4.213 | 4.213 | 4.213 | 1 |
| recording | stop_delay max | ms | 4.565 | 4.565 | 4.565 | 1 |
| recording | stop_delay p50 | ms | -3.886 | -3.886 | -3.886 | 1 |
| recording | stop_request max | ms | 14.765 | 14.765 | 14.765 | 1 |
| recording | stop_request p50 | ms | 0.253 | 0.253 | 0.253 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 152 | 152 | 152 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 160.048 | 160.048 | 160.048 | 1 |
| records_list (after stop) | latency p50 | ms | 85.075 | 85.075 | 85.075 | 1 |
| records_list (after stop) | latency p95 | ms | 120.924 | 120.924 | 120.924 | 1 |
| records_list (after stop) | latency p99 | ms | 160.048 | 160.048 | 160.048 | 1 |
| records_list (before recording) | latency max | ms | 154.881 | 154.881 | 154.881 | 1 |
| records_list (before recording) | latency p50 | ms | 78.057 | 78.057 | 78.057 | 1 |
| records_list (before recording) | latency p95 | ms | 80.781 | 80.781 | 80.781 | 1 |
| records_list (before recording) | latency p99 | ms | 153.265 | 153.265 | 153.265 | 1 |
| records_list (recording) | latency max | ms | 162.041 | 162.041 | 162.041 | 1 |
| records_list (recording) | latency p50 | ms | 78.466 | 78.466 | 78.466 | 1 |
| records_list (recording) | latency p95 | ms | 80.261 | 80.261 | 80.261 | 1 |
| records_list (recording) | latency p99 | ms | 86.973 | 86.973 | 86.973 | 1 |
| schedule_add (after stop) | latency max | ms | 70.437 | 70.437 | 70.437 | 1 |
| schedule_add (after stop) | latency p50 | ms | 4.993 | 4.993 | 4.993 | 1 |
| schedule_add (after stop) | latency p95 | ms | 41.55 | 41.55 | 41.55 | 1 |
| schedule_add (after stop) | latency p99 | ms | 70.437 | 70.437 | 70.437 | 1 |
| schedule_add (before recording) | latency max | ms | 90.401 | 90.401 | 90.401 | 1 |
| schedule_add (before recording) | latency p50 | ms | 8.656 | 8.656 | 8.656 | 1 |
| schedule_add (before recording) | latency p95 | ms | 10.49 | 10.49 | 10.49 | 1 |
| schedule_add (before recording) | latency p99 | ms | 51.023 | 51.023 | 51.023 | 1 |
| schedule_add (recording) | latency max | ms | 158.399 | 158.399 | 158.399 | 1 |
| schedule_add (recording) | latency p50 | ms | 8.86 | 8.86 | 8.86 | 1 |
| schedule_add (recording) | latency p95 | ms | 9.643 | 9.643 | 9.643 | 1 |
| schedule_add (recording) | latency p99 | ms | 51.737 | 51.737 | 51.737 | 1 |
| whole_run | cgroup_peak | bytes | 902017024 | 902017024 | 902017024 | 1 |
| whole_run | cpu_ms | ms | 121910 | 121910 | 121910 | 1 |
| whole_run | database_file_updates | count | 27 | 27 | 27 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 323411968 | 323411968 | 323411968 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
