# A-prime (x86_64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:56:47+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 105.483 | 105.483 | 105.483 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.072 | 3.072 | 3.072 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.201 | 7.201 | 7.201 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 105.483 | 105.483 | 105.483 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.057 | 4.057 | 4.057 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.037 | 1.037 | 1.037 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.757 | 1.757 | 1.757 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.057 | 4.057 | 4.057 | 1 |
| programs_by_service (recording) | latency max | ms | 49.362 | 49.362 | 49.362 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.19 | 1.19 | 1.19 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.089 | 2.089 | 2.089 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.789 | 4.789 | 4.789 | 1 |
| record_by_id (after stop) | latency max | ms | 23.84 | 23.84 | 23.84 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.563 | 4.563 | 4.563 | 1 |
| record_by_id (after stop) | latency p95 | ms | 8.384 | 8.384 | 8.384 | 1 |
| record_by_id (after stop) | latency p99 | ms | 23.84 | 23.84 | 23.84 | 1 |
| record_by_id (before recording) | latency max | ms | 19.078 | 19.078 | 19.078 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.388 | 1.388 | 1.388 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.3 | 5.3 | 5.3 | 1 |
| record_by_id (before recording) | latency p99 | ms | 19.078 | 19.078 | 19.078 | 1 |
| record_by_id (recording) | latency max | ms | 83.596 | 83.596 | 83.596 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.392 | 1.392 | 1.392 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.423 | 5.423 | 5.423 | 1 |
| record_by_id (recording) | latency p99 | ms | 27.302 | 27.302 | 27.302 | 1 |
| record_delete (recording) | latency max | ms | 95.492 | 95.492 | 95.492 | 1 |
| record_delete (recording) | latency p50 | ms | 2.345 | 2.345 | 2.345 | 1 |
| record_delete (recording) | latency p95 | ms | 82.423 | 82.423 | 82.423 | 1 |
| record_delete (recording) | latency p99 | ms | 95.492 | 95.492 | 95.492 | 1 |
| recording | cgroup_current max | bytes | 967413760 | 967413760 | 967413760 | 1 |
| recording | cgroup_current p50 | bytes | 912035840 | 912035840 | 912035840 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640544 | 640544 | 640544 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 112.689 | 112.689 | 112.689 | 1 |
| recording | start_delay p50 | ms | 25.669 | 25.669 | 25.669 | 1 |
| recording | start_request max | ms | 111.943 | 111.943 | 111.943 | 1 |
| recording | start_request p50 | ms | 11.538 | 11.538 | 11.538 | 1 |
| recording | stop_delay max | ms | 41.812 | 41.812 | 41.812 | 1 |
| recording | stop_delay p50 | ms | -3.181 | -3.181 | -3.181 | 1 |
| recording | stop_request max | ms | 59.499 | 59.499 | 59.499 | 1 |
| recording | stop_request p50 | ms | 0.45 | 0.45 | 0.45 | 1 |
| recording | truncated_bytes max | bytes | 132 | 132 | 132 | 1 |
| recording | truncated_bytes p50 | bytes | 120 | 120 | 120 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 188.972 | 188.972 | 188.972 | 1 |
| records_list (after stop) | latency p50 | ms | 128.084 | 128.084 | 128.084 | 1 |
| records_list (after stop) | latency p95 | ms | 170.073 | 170.073 | 170.073 | 1 |
| records_list (after stop) | latency p99 | ms | 188.972 | 188.972 | 188.972 | 1 |
| records_list (before recording) | latency max | ms | 196.375 | 196.375 | 196.375 | 1 |
| records_list (before recording) | latency p50 | ms | 117.956 | 117.956 | 117.956 | 1 |
| records_list (before recording) | latency p95 | ms | 132.661 | 132.661 | 132.661 | 1 |
| records_list (before recording) | latency p99 | ms | 196.375 | 196.375 | 196.375 | 1 |
| records_list (recording) | latency max | ms | 202.714 | 202.714 | 202.714 | 1 |
| records_list (recording) | latency p50 | ms | 118.795 | 118.795 | 118.795 | 1 |
| records_list (recording) | latency p95 | ms | 124.529 | 124.529 | 124.529 | 1 |
| records_list (recording) | latency p99 | ms | 156.024 | 156.024 | 156.024 | 1 |
| schedule_add (after stop) | latency max | ms | 123.55 | 123.55 | 123.55 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.164 | 6.164 | 6.164 | 1 |
| schedule_add (after stop) | latency p95 | ms | 100.253 | 100.253 | 100.253 | 1 |
| schedule_add (after stop) | latency p99 | ms | 123.55 | 123.55 | 123.55 | 1 |
| schedule_add (before recording) | latency max | ms | 146.868 | 146.868 | 146.868 | 1 |
| schedule_add (before recording) | latency p50 | ms | 3.943 | 3.943 | 3.943 | 1 |
| schedule_add (before recording) | latency p95 | ms | 21.747 | 21.747 | 21.747 | 1 |
| schedule_add (before recording) | latency p99 | ms | 93.542 | 93.542 | 93.542 | 1 |
| schedule_add (recording) | latency max | ms | 190.9 | 190.9 | 190.9 | 1 |
| schedule_add (recording) | latency p50 | ms | 4.327 | 4.327 | 4.327 | 1 |
| schedule_add (recording) | latency p95 | ms | 90.025 | 90.025 | 90.025 | 1 |
| schedule_add (recording) | latency p99 | ms | 97.189 | 97.189 | 97.189 | 1 |
| whole_run | cgroup_peak | bytes | 1027895296 | 1027895296 | 1027895296 | 1 |
| whole_run | cpu_ms | ms | 166890 | 166890 | 166890 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 416808960 | 416808960 | 416808960 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
