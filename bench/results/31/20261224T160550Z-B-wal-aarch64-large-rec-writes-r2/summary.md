# B-wal (aarch64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T16:05:50+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 14.792 | 14.792 | 14.792 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.472 | 6.472 | 6.472 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 14.056 | 14.056 | 14.056 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 14.792 | 14.792 | 14.792 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.691 | 2.691 | 2.691 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.458 | 1.458 | 1.458 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.275 | 2.275 | 2.275 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.691 | 2.691 | 2.691 | 1 |
| programs_by_service (recording) | latency max | ms | 8.143 | 8.143 | 8.143 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.668 | 1.668 | 1.668 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.354 | 2.354 | 2.354 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.237 | 3.237 | 3.237 | 1 |
| record_by_id (after stop) | latency max | ms | 138.554 | 138.554 | 138.554 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.566 | 8.566 | 8.566 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.834 | 14.834 | 14.834 | 1 |
| record_by_id (after stop) | latency p99 | ms | 138.554 | 138.554 | 138.554 | 1 |
| record_by_id (before recording) | latency max | ms | 7.314 | 7.314 | 7.314 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.153 | 3.153 | 3.153 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.556 | 4.556 | 4.556 | 1 |
| record_by_id (before recording) | latency p99 | ms | 7.314 | 7.314 | 7.314 | 1 |
| record_by_id (recording) | latency max | ms | 577.804 | 577.804 | 577.804 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.375 | 3.375 | 3.375 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.899 | 4.899 | 4.899 | 1 |
| record_by_id (recording) | latency p99 | ms | 13.633 | 13.633 | 13.633 | 1 |
| record_delete (recording) | latency max | ms | 486.575 | 486.575 | 486.575 | 1 |
| record_delete (recording) | latency p50 | ms | 11.408 | 11.408 | 11.408 | 1 |
| record_delete (recording) | latency p95 | ms | 132.211 | 132.211 | 132.211 | 1 |
| record_delete (recording) | latency p99 | ms | 486.575 | 486.575 | 486.575 | 1 |
| recording | cgroup_current max | bytes | 1003827200 | 1003827200 | 1003827200 | 1 |
| recording | cgroup_current p50 | bytes | 970149888 | 970149888 | 970149888 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644727 | 644727 | 644727 | 1 |
| recording | packets p50 | packets | 638627 | 638627 | 638627 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 494.092 | 494.092 | 494.092 | 1 |
| recording | start_delay p50 | ms | 24.589 | 24.589 | 24.589 | 1 |
| recording | start_request max | ms | 473.824 | 473.824 | 473.824 | 1 |
| recording | start_request p50 | ms | 5.249 | 5.249 | 5.249 | 1 |
| recording | stop_delay max | ms | 44.265 | 44.265 | 44.265 | 1 |
| recording | stop_delay p50 | ms | -2.813 | -2.813 | -2.813 | 1 |
| recording | stop_request max | ms | 51.366 | 51.366 | 51.366 | 1 |
| recording | stop_request p50 | ms | 1.184 | 1.184 | 1.184 | 1 |
| recording | truncated_bytes max | bytes | 156 | 156 | 156 | 1 |
| recording | truncated_bytes p50 | bytes | 114 | 114 | 114 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 214.664 | 214.664 | 214.664 | 1 |
| records_list (after stop) | latency p50 | ms | 115.318 | 115.318 | 115.318 | 1 |
| records_list (after stop) | latency p95 | ms | 145.249 | 145.249 | 145.249 | 1 |
| records_list (after stop) | latency p99 | ms | 214.664 | 214.664 | 214.664 | 1 |
| records_list (before recording) | latency max | ms | 212.797 | 212.797 | 212.797 | 1 |
| records_list (before recording) | latency p50 | ms | 97.37 | 97.37 | 97.37 | 1 |
| records_list (before recording) | latency p95 | ms | 108.187 | 108.187 | 108.187 | 1 |
| records_list (before recording) | latency p99 | ms | 212.797 | 212.797 | 212.797 | 1 |
| records_list (recording) | latency max | ms | 709.221 | 709.221 | 709.221 | 1 |
| records_list (recording) | latency p50 | ms | 97.982 | 97.982 | 97.982 | 1 |
| records_list (recording) | latency p95 | ms | 106.438 | 106.438 | 106.438 | 1 |
| records_list (recording) | latency p99 | ms | 182.478 | 182.478 | 182.478 | 1 |
| schedule_add (after stop) | latency max | ms | 317.216 | 317.216 | 317.216 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.786 | 6.786 | 6.786 | 1 |
| schedule_add (after stop) | latency p95 | ms | 141.506 | 141.506 | 141.506 | 1 |
| schedule_add (after stop) | latency p99 | ms | 317.216 | 317.216 | 317.216 | 1 |
| schedule_add (before recording) | latency max | ms | 150.238 | 150.238 | 150.238 | 1 |
| schedule_add (before recording) | latency p50 | ms | 13.55 | 13.55 | 13.55 | 1 |
| schedule_add (before recording) | latency p95 | ms | 119.131 | 119.131 | 119.131 | 1 |
| schedule_add (before recording) | latency p99 | ms | 131.652 | 131.652 | 131.652 | 1 |
| schedule_add (recording) | latency max | ms | 728.841 | 728.841 | 728.841 | 1 |
| schedule_add (recording) | latency p50 | ms | 15.631 | 15.631 | 15.631 | 1 |
| schedule_add (recording) | latency p95 | ms | 133.677 | 133.677 | 133.677 | 1 |
| schedule_add (recording) | latency p99 | ms | 158.646 | 158.646 | 158.646 | 1 |
| whole_run | cgroup_peak | bytes | 1068634112 | 1068634112 | 1068634112 | 1 |
| whole_run | cpu_ms | ms | 138030 | 138030 | 138030 | 1 |
| whole_run | database_file_updates | count | 25 | 25 | 25 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 487424000 | 487424000 | 487424000 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
