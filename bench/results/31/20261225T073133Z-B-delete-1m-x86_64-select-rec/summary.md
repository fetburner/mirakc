# B-delete-1m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:31:33+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 16.956 | 16.956 | 16.956 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 8.921 | 8.921 | 8.921 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 14.57 | 14.57 | 14.57 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 16.956 | 16.956 | 16.956 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.281 | 4.281 | 4.281 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.639 | 1.639 | 1.639 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.024 | 3.024 | 3.024 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.281 | 4.281 | 4.281 | 1 |
| programs_by_service (recording) | latency max | ms | 11.215 | 11.215 | 11.215 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.351 | 2.351 | 2.351 | 1 |
| programs_by_service (recording) | latency p95 | ms | 4.526 | 4.526 | 4.526 | 1 |
| programs_by_service (recording) | latency p99 | ms | 5.217 | 5.217 | 5.217 | 1 |
| record_by_id (after stop) | latency max | ms | 107.048 | 107.048 | 107.048 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.149 | 10.149 | 10.149 | 1 |
| record_by_id (after stop) | latency p95 | ms | 17.781 | 17.781 | 17.781 | 1 |
| record_by_id (after stop) | latency p99 | ms | 107.048 | 107.048 | 107.048 | 1 |
| record_by_id (before recording) | latency max | ms | 9.646 | 9.646 | 9.646 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.947 | 3.947 | 3.947 | 1 |
| record_by_id (before recording) | latency p95 | ms | 8.014 | 8.014 | 8.014 | 1 |
| record_by_id (before recording) | latency p99 | ms | 9.646 | 9.646 | 9.646 | 1 |
| record_by_id (recording) | latency max | ms | 282.898 | 282.898 | 282.898 | 1 |
| record_by_id (recording) | latency p50 | ms | 4.795 | 4.795 | 4.795 | 1 |
| record_by_id (recording) | latency p95 | ms | 7.05 | 7.05 | 7.05 | 1 |
| record_by_id (recording) | latency p99 | ms | 21.936 | 21.936 | 21.936 | 1 |
| record_delete (recording) | latency max | ms | 191.739 | 191.739 | 191.739 | 1 |
| record_delete (recording) | latency p50 | ms | 7.625 | 7.625 | 7.625 | 1 |
| record_delete (recording) | latency p95 | ms | 109.938 | 109.938 | 109.938 | 1 |
| record_delete (recording) | latency p99 | ms | 191.739 | 191.739 | 191.739 | 1 |
| recording | cgroup_current max | bytes | 851730432 | 851730432 | 851730432 | 1 |
| recording | cgroup_current p50 | bytes | 836812800 | 836812800 | 836812800 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640021 | 640021 | 640021 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 102.239 | 102.239 | 102.239 | 1 |
| recording | start_delay p50 | ms | 38.533 | 38.533 | 38.533 | 1 |
| recording | start_request max | ms | 191.597 | 191.597 | 191.597 | 1 |
| recording | start_request p50 | ms | 8.765 | 8.765 | 8.765 | 1 |
| recording | stop_delay max | ms | 18.612 | 18.612 | 18.612 | 1 |
| recording | stop_delay p50 | ms | -5.373 | -5.373 | -5.373 | 1 |
| recording | stop_request max | ms | 31.684 | 31.684 | 31.684 | 1 |
| recording | stop_request p50 | ms | 0.784 | 0.784 | 0.784 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 94 | 94 | 94 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 468.759 | 468.759 | 468.759 | 1 |
| records_list (after stop) | latency p50 | ms | 164.671 | 164.671 | 164.671 | 1 |
| records_list (after stop) | latency p95 | ms | 396.708 | 396.708 | 396.708 | 1 |
| records_list (after stop) | latency p99 | ms | 468.759 | 468.759 | 468.759 | 1 |
| records_list (before recording) | latency max | ms | 301.101 | 301.101 | 301.101 | 1 |
| records_list (before recording) | latency p50 | ms | 135.709 | 135.709 | 135.709 | 1 |
| records_list (before recording) | latency p95 | ms | 150.878 | 150.878 | 150.878 | 1 |
| records_list (before recording) | latency p99 | ms | 301.101 | 301.101 | 301.101 | 1 |
| records_list (recording) | latency max | ms | 388.694 | 388.694 | 388.694 | 1 |
| records_list (recording) | latency p50 | ms | 140.518 | 140.518 | 140.518 | 1 |
| records_list (recording) | latency p95 | ms | 151.974 | 151.974 | 151.974 | 1 |
| records_list (recording) | latency p99 | ms | 197.446 | 197.446 | 197.446 | 1 |
| schedule_add (after stop) | latency max | ms | 356.551 | 356.551 | 356.551 | 1 |
| schedule_add (after stop) | latency p50 | ms | 14.923 | 14.923 | 14.923 | 1 |
| schedule_add (after stop) | latency p95 | ms | 232.11 | 232.11 | 232.11 | 1 |
| schedule_add (after stop) | latency p99 | ms | 356.551 | 356.551 | 356.551 | 1 |
| schedule_add (before recording) | latency max | ms | 225.606 | 225.606 | 225.606 | 1 |
| schedule_add (before recording) | latency p50 | ms | 3.105 | 3.105 | 3.105 | 1 |
| schedule_add (before recording) | latency p95 | ms | 12.065 | 12.065 | 12.065 | 1 |
| schedule_add (before recording) | latency p99 | ms | 224.05 | 224.05 | 224.05 | 1 |
| schedule_add (recording) | latency max | ms | 361.287 | 361.287 | 361.287 | 1 |
| schedule_add (recording) | latency p50 | ms | 5.99 | 5.99 | 5.99 | 1 |
| schedule_add (recording) | latency p95 | ms | 28.099 | 28.099 | 28.099 | 1 |
| schedule_add (recording) | latency p99 | ms | 105.711 | 105.711 | 105.711 | 1 |
| whole_run | cgroup_peak | bytes | 890187776 | 890187776 | 890187776 | 1 |
| whole_run | cpu_ms | ms | 156570 | 156570 | 156570 | 1 |
| whole_run | database_file_updates | count | 1720 | 1720 | 1720 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 336998400 | 336998400 | 336998400 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
