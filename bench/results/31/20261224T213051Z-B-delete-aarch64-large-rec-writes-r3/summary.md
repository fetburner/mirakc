# B-delete (aarch64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:30:51+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 14.372 | 14.372 | 14.372 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.828 | 6.828 | 6.828 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.793 | 13.793 | 13.793 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 14.372 | 14.372 | 14.372 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.009 | 3.009 | 3.009 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.602 | 1.602 | 1.602 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.581 | 2.581 | 2.581 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.009 | 3.009 | 3.009 | 1 |
| programs_by_service (recording) | latency max | ms | 5.626 | 5.626 | 5.626 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.828 | 1.828 | 1.828 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.681 | 2.681 | 2.681 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.349 | 3.349 | 3.349 | 1 |
| record_by_id (after stop) | latency max | ms | 474.386 | 474.386 | 474.386 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.696 | 8.696 | 8.696 | 1 |
| record_by_id (after stop) | latency p95 | ms | 12.058 | 12.058 | 12.058 | 1 |
| record_by_id (after stop) | latency p99 | ms | 474.386 | 474.386 | 474.386 | 1 |
| record_by_id (before recording) | latency max | ms | 5.778 | 5.778 | 5.778 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.236 | 3.236 | 3.236 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.064 | 5.064 | 5.064 | 1 |
| record_by_id (before recording) | latency p99 | ms | 5.778 | 5.778 | 5.778 | 1 |
| record_by_id (recording) | latency max | ms | 530.86 | 530.86 | 530.86 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.266 | 3.266 | 3.266 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.439 | 5.439 | 5.439 | 1 |
| record_by_id (recording) | latency p99 | ms | 77.361 | 77.361 | 77.361 | 1 |
| record_delete (recording) | latency max | ms | 311.798 | 311.798 | 311.798 | 1 |
| record_delete (recording) | latency p50 | ms | 12.608 | 12.608 | 12.608 | 1 |
| record_delete (recording) | latency p95 | ms | 120.971 | 120.971 | 120.971 | 1 |
| record_delete (recording) | latency p99 | ms | 311.798 | 311.798 | 311.798 | 1 |
| recording | cgroup_current max | bytes | 847876096 | 847876096 | 847876096 | 1 |
| recording | cgroup_current p50 | bytes | 843653120 | 843653120 | 843653120 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638453 | 638453 | 638453 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 338.145 | 338.145 | 338.145 | 1 |
| recording | start_delay p50 | ms | 26.672 | 26.672 | 26.672 | 1 |
| recording | start_request max | ms | 315.672 | 315.672 | 315.672 | 1 |
| recording | start_request p50 | ms | 7.651 | 7.651 | 7.651 | 1 |
| recording | stop_delay max | ms | 5.155 | 5.155 | 5.155 | 1 |
| recording | stop_delay p50 | ms | -7.808 | -7.808 | -7.808 | 1 |
| recording | stop_request max | ms | 18.602 | 18.602 | 18.602 | 1 |
| recording | stop_request p50 | ms | 1.409 | 1.409 | 1.409 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 152 | 152 | 152 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 588.365 | 588.365 | 588.365 | 1 |
| records_list (after stop) | latency p50 | ms | 115.244 | 115.244 | 115.244 | 1 |
| records_list (after stop) | latency p95 | ms | 241.444 | 241.444 | 241.444 | 1 |
| records_list (after stop) | latency p99 | ms | 588.365 | 588.365 | 588.365 | 1 |
| records_list (before recording) | latency max | ms | 214.018 | 214.018 | 214.018 | 1 |
| records_list (before recording) | latency p50 | ms | 98.834 | 98.834 | 98.834 | 1 |
| records_list (before recording) | latency p95 | ms | 104.093 | 104.093 | 104.093 | 1 |
| records_list (before recording) | latency p99 | ms | 214.018 | 214.018 | 214.018 | 1 |
| records_list (recording) | latency max | ms | 479.937 | 479.937 | 479.937 | 1 |
| records_list (recording) | latency p50 | ms | 97.34 | 97.34 | 97.34 | 1 |
| records_list (recording) | latency p95 | ms | 102.725 | 102.725 | 102.725 | 1 |
| records_list (recording) | latency p99 | ms | 143.648 | 143.648 | 143.648 | 1 |
| schedule_add (after stop) | latency max | ms | 622.711 | 622.711 | 622.711 | 1 |
| schedule_add (after stop) | latency p50 | ms | 7.329 | 7.329 | 7.329 | 1 |
| schedule_add (after stop) | latency p95 | ms | 141.47 | 141.47 | 141.47 | 1 |
| schedule_add (after stop) | latency p99 | ms | 622.711 | 622.711 | 622.711 | 1 |
| schedule_add (before recording) | latency max | ms | 145.711 | 145.711 | 145.711 | 1 |
| schedule_add (before recording) | latency p50 | ms | 17.218 | 17.218 | 17.218 | 1 |
| schedule_add (before recording) | latency p95 | ms | 134.553 | 134.553 | 134.553 | 1 |
| schedule_add (before recording) | latency p99 | ms | 145.711 | 145.711 | 145.711 | 1 |
| schedule_add (recording) | latency max | ms | 653.859 | 653.859 | 653.859 | 1 |
| schedule_add (recording) | latency p50 | ms | 16.629 | 16.629 | 16.629 | 1 |
| schedule_add (recording) | latency p95 | ms | 134.663 | 134.663 | 134.663 | 1 |
| schedule_add (recording) | latency p99 | ms | 151.933 | 151.933 | 151.933 | 1 |
| whole_run | cgroup_peak | bytes | 907177984 | 907177984 | 907177984 | 1 |
| whole_run | cpu_ms | ms | 136380 | 136380 | 136380 | 1 |
| whole_run | database_file_updates | count | 1335 | 1335 | 1335 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 331988992 | 331988992 | 331988992 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
