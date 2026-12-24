# B-wal-1m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T19:57:16+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 135.345 | 135.345 | 135.345 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.05 | 7.05 | 7.05 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 134.433 | 134.433 | 134.433 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 135.345 | 135.345 | 135.345 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.288 | 3.288 | 3.288 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.479 | 1.479 | 1.479 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.287 | 2.287 | 2.287 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.288 | 3.288 | 3.288 | 1 |
| programs_by_service (recording) | latency max | ms | 117.769 | 117.769 | 117.769 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.798 | 1.798 | 1.798 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.711 | 2.711 | 2.711 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.299 | 3.299 | 3.299 | 1 |
| record_by_id (after stop) | latency max | ms | 90.55 | 90.55 | 90.55 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.364 | 8.364 | 8.364 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.76 | 14.76 | 14.76 | 1 |
| record_by_id (after stop) | latency p99 | ms | 90.55 | 90.55 | 90.55 | 1 |
| record_by_id (before recording) | latency max | ms | 80.011 | 80.011 | 80.011 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.889 | 2.889 | 2.889 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.665 | 3.665 | 3.665 | 1 |
| record_by_id (before recording) | latency p99 | ms | 80.011 | 80.011 | 80.011 | 1 |
| record_by_id (recording) | latency max | ms | 578.255 | 578.255 | 578.255 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.977 | 2.977 | 2.977 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.064 | 4.064 | 4.064 | 1 |
| record_by_id (recording) | latency p99 | ms | 58.741 | 58.741 | 58.741 | 1 |
| record_delete (recording) | latency max | ms | 204.107 | 204.107 | 204.107 | 1 |
| record_delete (recording) | latency p50 | ms | 14.457 | 14.457 | 14.457 | 1 |
| record_delete (recording) | latency p95 | ms | 128.83 | 128.83 | 128.83 | 1 |
| record_delete (recording) | latency p99 | ms | 204.107 | 204.107 | 204.107 | 1 |
| recording | cgroup_current max | bytes | 827695104 | 827695104 | 827695104 | 1 |
| recording | cgroup_current p50 | bytes | 819961856 | 819961856 | 819961856 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642287 | 642287 | 642287 | 1 |
| recording | packets p50 | packets | 638888.5 | 638888.5 | 638888.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 238.501 | 238.501 | 238.501 | 1 |
| recording | start_delay p50 | ms | 28.923 | 28.923 | 28.923 | 1 |
| recording | start_request max | ms | 242.085 | 242.085 | 242.085 | 1 |
| recording | start_request p50 | ms | 12.565 | 12.565 | 12.565 | 1 |
| recording | stop_delay max | ms | 65.67 | 65.67 | 65.67 | 1 |
| recording | stop_delay p50 | ms | -5.724 | -5.724 | -5.724 | 1 |
| recording | stop_request max | ms | 67.697 | 67.697 | 67.697 | 1 |
| recording | stop_request p50 | ms | 1.44 | 1.44 | 1.44 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 110 | 110 | 110 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 213.393 | 213.393 | 213.393 | 1 |
| records_list (after stop) | latency p50 | ms | 111.856 | 111.856 | 111.856 | 1 |
| records_list (after stop) | latency p95 | ms | 139.806 | 139.806 | 139.806 | 1 |
| records_list (after stop) | latency p99 | ms | 213.393 | 213.393 | 213.393 | 1 |
| records_list (before recording) | latency max | ms | 210.635 | 210.635 | 210.635 | 1 |
| records_list (before recording) | latency p50 | ms | 93.897 | 93.897 | 93.897 | 1 |
| records_list (before recording) | latency p95 | ms | 97.74 | 97.74 | 97.74 | 1 |
| records_list (before recording) | latency p99 | ms | 210.635 | 210.635 | 210.635 | 1 |
| records_list (recording) | latency max | ms | 379.552 | 379.552 | 379.552 | 1 |
| records_list (recording) | latency p50 | ms | 94.313 | 94.313 | 94.313 | 1 |
| records_list (recording) | latency p95 | ms | 97.406 | 97.406 | 97.406 | 1 |
| records_list (recording) | latency p99 | ms | 132.625 | 132.625 | 132.625 | 1 |
| schedule_add (after stop) | latency max | ms | 132.556 | 132.556 | 132.556 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.867 | 6.867 | 6.867 | 1 |
| schedule_add (after stop) | latency p95 | ms | 32.291 | 32.291 | 32.291 | 1 |
| schedule_add (after stop) | latency p99 | ms | 132.556 | 132.556 | 132.556 | 1 |
| schedule_add (before recording) | latency max | ms | 238.937 | 238.937 | 238.937 | 1 |
| schedule_add (before recording) | latency p50 | ms | 14.803 | 14.803 | 14.803 | 1 |
| schedule_add (before recording) | latency p95 | ms | 126.259 | 126.259 | 126.259 | 1 |
| schedule_add (before recording) | latency p99 | ms | 238.937 | 238.937 | 238.937 | 1 |
| schedule_add (recording) | latency max | ms | 577.727 | 577.727 | 577.727 | 1 |
| schedule_add (recording) | latency p50 | ms | 15.52 | 15.52 | 15.52 | 1 |
| schedule_add (recording) | latency p95 | ms | 128.834 | 128.834 | 128.834 | 1 |
| schedule_add (recording) | latency p99 | ms | 137.099 | 137.099 | 137.099 | 1 |
| whole_run | cgroup_peak | bytes | 887939072 | 887939072 | 887939072 | 1 |
| whole_run | cpu_ms | ms | 131430 | 131430 | 131430 | 1 |
| whole_run | database_file_updates | count | 22 | 22 | 22 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 322482176 | 322482176 | 322482176 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
