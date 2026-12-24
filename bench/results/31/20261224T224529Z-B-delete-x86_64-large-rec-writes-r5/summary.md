# B-delete (x86_64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T22:45:29+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 275.654 | 275.654 | 275.654 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.669 | 7.669 | 7.669 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.345 | 13.345 | 13.345 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 275.654 | 275.654 | 275.654 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.554 | 3.554 | 3.554 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.42 | 1.42 | 1.42 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.996 | 2.996 | 2.996 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.554 | 3.554 | 3.554 | 1 |
| programs_by_service (recording) | latency max | ms | 66.928 | 66.928 | 66.928 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.707 | 1.707 | 1.707 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.052 | 3.052 | 3.052 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.044 | 4.044 | 4.044 | 1 |
| record_by_id (after stop) | latency max | ms | 17.682 | 17.682 | 17.682 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.256 | 10.256 | 10.256 | 1 |
| record_by_id (after stop) | latency p95 | ms | 16.688 | 16.688 | 16.688 | 1 |
| record_by_id (after stop) | latency p99 | ms | 17.682 | 17.682 | 17.682 | 1 |
| record_by_id (before recording) | latency max | ms | 9.28 | 9.28 | 9.28 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.45 | 3.45 | 3.45 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.195 | 5.195 | 5.195 | 1 |
| record_by_id (before recording) | latency p99 | ms | 9.28 | 9.28 | 9.28 | 1 |
| record_by_id (recording) | latency max | ms | 63.478 | 63.478 | 63.478 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.662 | 3.662 | 3.662 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.513 | 5.513 | 5.513 | 1 |
| record_by_id (recording) | latency p99 | ms | 12.623 | 12.623 | 12.623 | 1 |
| record_delete (recording) | latency max | ms | 167.926 | 167.926 | 167.926 | 1 |
| record_delete (recording) | latency p50 | ms | 8.246 | 8.246 | 8.246 | 1 |
| record_delete (recording) | latency p95 | ms | 99.99 | 99.99 | 99.99 | 1 |
| record_delete (recording) | latency p99 | ms | 167.926 | 167.926 | 167.926 | 1 |
| recording | cgroup_current max | bytes | 830390272 | 830390272 | 830390272 | 1 |
| recording | cgroup_current p50 | bytes | 820953088 | 820953088 | 820953088 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640370 | 640370 | 640370 | 1 |
| recording | packets p50 | packets | 639237 | 639237 | 639237 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 93.379 | 93.379 | 93.379 | 1 |
| recording | start_delay p50 | ms | 37.411 | 37.411 | 37.411 | 1 |
| recording | start_request max | ms | 168.153 | 168.153 | 168.153 | 1 |
| recording | start_request p50 | ms | 8.251 | 8.251 | 8.251 | 1 |
| recording | stop_delay max | ms | 38.447 | 38.447 | 38.447 | 1 |
| recording | stop_delay p50 | ms | -4.659 | -4.659 | -4.659 | 1 |
| recording | stop_request max | ms | 210.258 | 210.258 | 210.258 | 1 |
| recording | stop_request p50 | ms | 2.61 | 2.61 | 2.61 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 84 | 84 | 84 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 464.307 | 464.307 | 464.307 | 1 |
| records_list (after stop) | latency p50 | ms | 165.055 | 165.055 | 165.055 | 1 |
| records_list (after stop) | latency p95 | ms | 301.239 | 301.239 | 301.239 | 1 |
| records_list (after stop) | latency p99 | ms | 464.307 | 464.307 | 464.307 | 1 |
| records_list (before recording) | latency max | ms | 265.934 | 265.934 | 265.934 | 1 |
| records_list (before recording) | latency p50 | ms | 136.242 | 136.242 | 136.242 | 1 |
| records_list (before recording) | latency p95 | ms | 179.172 | 179.172 | 179.172 | 1 |
| records_list (before recording) | latency p99 | ms | 265.934 | 265.934 | 265.934 | 1 |
| records_list (recording) | latency max | ms | 362.011 | 362.011 | 362.011 | 1 |
| records_list (recording) | latency p50 | ms | 139.549 | 139.549 | 139.549 | 1 |
| records_list (recording) | latency p95 | ms | 145.744 | 145.744 | 145.744 | 1 |
| records_list (recording) | latency p99 | ms | 201.255 | 201.255 | 201.255 | 1 |
| schedule_add (after stop) | latency max | ms | 318.134 | 318.134 | 318.134 | 1 |
| schedule_add (after stop) | latency p50 | ms | 11.566 | 11.566 | 11.566 | 1 |
| schedule_add (after stop) | latency p95 | ms | 190.315 | 190.315 | 190.315 | 1 |
| schedule_add (after stop) | latency p99 | ms | 318.134 | 318.134 | 318.134 | 1 |
| schedule_add (before recording) | latency max | ms | 148.083 | 148.083 | 148.083 | 1 |
| schedule_add (before recording) | latency p50 | ms | 2.648 | 2.648 | 2.648 | 1 |
| schedule_add (before recording) | latency p95 | ms | 27.435 | 27.435 | 27.435 | 1 |
| schedule_add (before recording) | latency p99 | ms | 147.301 | 147.301 | 147.301 | 1 |
| schedule_add (recording) | latency max | ms | 311.466 | 311.466 | 311.466 | 1 |
| schedule_add (recording) | latency p50 | ms | 2.407 | 2.407 | 2.407 | 1 |
| schedule_add (recording) | latency p95 | ms | 24.572 | 24.572 | 24.572 | 1 |
| schedule_add (recording) | latency p99 | ms | 238.227 | 238.227 | 238.227 | 1 |
| whole_run | cgroup_peak | bytes | 869888000 | 869888000 | 869888000 | 1 |
| whole_run | cpu_ms | ms | 158610 | 158610 | 158610 | 1 |
| whole_run | database_file_updates | count | 1762 | 1762 | 1762 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 324653056 | 324653056 | 324653056 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
