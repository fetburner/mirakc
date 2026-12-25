# A (aarch64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:23:32+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 115.605 | 115.605 | 115.605 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.134 | 2.134 | 2.134 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.32 | 4.32 | 4.32 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 115.605 | 115.605 | 115.605 | 1 |
| programs_by_service (before recording) | latency max | ms | 7.016 | 7.016 | 7.016 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.93 | 0.93 | 0.93 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.185 | 1.185 | 1.185 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 7.016 | 7.016 | 7.016 | 1 |
| programs_by_service (recording) | latency max | ms | 3.107 | 3.107 | 3.107 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.07 | 1.07 | 1.07 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.303 | 1.303 | 1.303 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.55 | 2.55 | 2.55 | 1 |
| record_by_id (after stop) | latency max | ms | 283.972 | 283.972 | 283.972 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.786 | 4.786 | 4.786 | 1 |
| record_by_id (after stop) | latency p95 | ms | 239.08 | 239.08 | 239.08 | 1 |
| record_by_id (after stop) | latency p99 | ms | 283.972 | 283.972 | 283.972 | 1 |
| record_by_id (before recording) | latency max | ms | 153.345 | 153.345 | 153.345 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.259 | 1.259 | 1.259 | 1 |
| record_by_id (before recording) | latency p95 | ms | 42.199 | 42.199 | 42.199 | 1 |
| record_by_id (before recording) | latency p99 | ms | 153.345 | 153.345 | 153.345 | 1 |
| record_by_id (recording) | latency max | ms | 245.349 | 245.349 | 245.349 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.255 | 1.255 | 1.255 | 1 |
| record_by_id (recording) | latency p95 | ms | 92.73 | 92.73 | 92.73 | 1 |
| record_by_id (recording) | latency p99 | ms | 192.521 | 192.521 | 192.521 | 1 |
| record_delete (recording) | latency max | ms | 468.3 | 468.3 | 468.3 | 1 |
| record_delete (recording) | latency p50 | ms | 8.518 | 8.518 | 8.518 | 1 |
| record_delete (recording) | latency p95 | ms | 304.951 | 304.951 | 304.951 | 1 |
| record_delete (recording) | latency p99 | ms | 468.3 | 468.3 | 468.3 | 1 |
| recording | cgroup_current max | bytes | 802566144 | 802566144 | 802566144 | 1 |
| recording | cgroup_current p50 | bytes | 798449664 | 798449664 | 798449664 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641416 | 641416 | 641416 | 1 |
| recording | packets p50 | packets | 639150 | 639150 | 639150 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 23.144 | 23.144 | 23.144 | 1 |
| recording | start_delay p50 | ms | 14.215 | 14.215 | 14.215 | 1 |
| recording | start_request max | ms | 90.204 | 90.204 | 90.204 | 1 |
| recording | start_request p50 | ms | 6.655 | 6.655 | 6.655 | 1 |
| recording | stop_delay max | ms | 284.828 | 284.828 | 284.828 | 1 |
| recording | stop_delay p50 | ms | -7.611 | -7.611 | -7.611 | 1 |
| recording | stop_request max | ms | 285.574 | 285.574 | 285.574 | 1 |
| recording | stop_request p50 | ms | 0.234 | 0.234 | 0.234 | 1 |
| recording | truncated_bytes max | bytes | 164 | 164 | 164 | 1 |
| recording | truncated_bytes p50 | bytes | 152 | 152 | 152 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 745.118 | 745.118 | 745.118 | 1 |
| records_list (after stop) | latency p50 | ms | 331.987 | 331.987 | 331.987 | 1 |
| records_list (after stop) | latency p95 | ms | 649.264 | 649.264 | 649.264 | 1 |
| records_list (after stop) | latency p99 | ms | 745.118 | 745.118 | 745.118 | 1 |
| records_list (before recording) | latency max | ms | 381.762 | 381.762 | 381.762 | 1 |
| records_list (before recording) | latency p50 | ms | 319.844 | 319.844 | 319.844 | 1 |
| records_list (before recording) | latency p95 | ms | 360.498 | 360.498 | 360.498 | 1 |
| records_list (before recording) | latency p99 | ms | 381.762 | 381.762 | 381.762 | 1 |
| records_list (recording) | latency max | ms | 416.256 | 416.256 | 416.256 | 1 |
| records_list (recording) | latency p50 | ms | 330.65 | 330.65 | 330.65 | 1 |
| records_list (recording) | latency p95 | ms | 377.255 | 377.255 | 377.255 | 1 |
| records_list (recording) | latency p99 | ms | 396.1 | 396.1 | 396.1 | 1 |
| whole_run | cgroup_peak | bytes | 889794560 | 889794560 | 889794560 | 1 |
| whole_run | cpu_ms | ms | 234690 | 234690 | 234690 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 307032064 | 307032064 | 307032064 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
