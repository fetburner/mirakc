# A (x86_64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:21:35+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 18.7 | 18.7 | 18.7 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.392 | 7.392 | 7.392 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 16.788 | 16.788 | 16.788 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 18.7 | 18.7 | 18.7 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.523 | 5.523 | 5.523 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.711 | 1.711 | 1.711 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.367 | 3.367 | 3.367 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.523 | 5.523 | 5.523 | 1 |
| programs_by_service (recording) | latency max | ms | 9.871 | 9.871 | 9.871 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.302 | 2.302 | 2.302 | 1 |
| programs_by_service (recording) | latency p95 | ms | 5.84 | 5.84 | 5.84 | 1 |
| programs_by_service (recording) | latency p99 | ms | 7.516 | 7.516 | 7.516 | 1 |
| record_by_id (after stop) | latency max | ms | 436.573 | 436.573 | 436.573 | 1 |
| record_by_id (after stop) | latency p50 | ms | 14.064 | 14.064 | 14.064 | 1 |
| record_by_id (after stop) | latency p95 | ms | 424.341 | 424.341 | 424.341 | 1 |
| record_by_id (after stop) | latency p99 | ms | 436.573 | 436.573 | 436.573 | 1 |
| record_by_id (before recording) | latency max | ms | 34.167 | 34.167 | 34.167 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.378 | 3.378 | 3.378 | 1 |
| record_by_id (before recording) | latency p95 | ms | 22.972 | 22.972 | 22.972 | 1 |
| record_by_id (before recording) | latency p99 | ms | 34.167 | 34.167 | 34.167 | 1 |
| record_by_id (recording) | latency max | ms | 73.902 | 73.902 | 73.902 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.957 | 3.957 | 3.957 | 1 |
| record_by_id (recording) | latency p95 | ms | 17.807 | 17.807 | 17.807 | 1 |
| record_by_id (recording) | latency p99 | ms | 46.193 | 46.193 | 46.193 | 1 |
| record_delete (recording) | latency max | ms | 613.084 | 613.084 | 613.084 | 1 |
| record_delete (recording) | latency p50 | ms | 22.238 | 22.238 | 22.238 | 1 |
| record_delete (recording) | latency p95 | ms | 565.654 | 565.654 | 565.654 | 1 |
| record_delete (recording) | latency p99 | ms | 613.084 | 613.084 | 613.084 | 1 |
| recording | cgroup_current max | bytes | 825872384 | 825872384 | 825872384 | 1 |
| recording | cgroup_current p50 | bytes | 792379392 | 792379392 | 792379392 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 645250 | 645250 | 645250 | 1 |
| recording | packets p50 | packets | 641590 | 641590 | 641590 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 602.233 | 602.233 | 602.233 | 1 |
| recording | start_delay p50 | ms | 39.967 | 39.967 | 39.967 | 1 |
| recording | start_request max | ms | 580.589 | 580.589 | 580.589 | 1 |
| recording | start_request p50 | ms | 20.905 | 20.905 | 20.905 | 1 |
| recording | stop_delay max | ms | 298.133 | 298.133 | 298.133 | 1 |
| recording | stop_delay p50 | ms | -3.239 | -3.239 | -3.239 | 1 |
| recording | stop_request max | ms | 306.653 | 306.653 | 306.653 | 1 |
| recording | stop_request p50 | ms | 6.52 | 6.52 | 6.52 | 1 |
| recording | truncated_bytes max | bytes | 144 | 144 | 144 | 1 |
| recording | truncated_bytes p50 | bytes | 88 | 88 | 88 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1112.487 | 1112.487 | 1112.487 | 1 |
| records_list (after stop) | latency p50 | ms | 690.838 | 690.838 | 690.838 | 1 |
| records_list (after stop) | latency p95 | ms | 927.171 | 927.171 | 927.171 | 1 |
| records_list (after stop) | latency p99 | ms | 1112.487 | 1112.487 | 1112.487 | 1 |
| records_list (before recording) | latency max | ms | 741.918 | 741.918 | 741.918 | 1 |
| records_list (before recording) | latency p50 | ms | 594.45 | 594.45 | 594.45 | 1 |
| records_list (before recording) | latency p95 | ms | 716.859 | 716.859 | 716.859 | 1 |
| records_list (before recording) | latency p99 | ms | 741.918 | 741.918 | 741.918 | 1 |
| records_list (recording) | latency max | ms | 951.555 | 951.555 | 951.555 | 1 |
| records_list (recording) | latency p50 | ms | 624.202 | 624.202 | 624.202 | 1 |
| records_list (recording) | latency p95 | ms | 750.907 | 750.907 | 750.907 | 1 |
| records_list (recording) | latency p99 | ms | 777.402 | 777.402 | 777.402 | 1 |
| schedule_add (after stop) | latency max | ms | 1044.146 | 1044.146 | 1044.146 | 1 |
| schedule_add (after stop) | latency p50 | ms | 408.05 | 408.05 | 408.05 | 1 |
| schedule_add (after stop) | latency p95 | ms | 744.502 | 744.502 | 744.502 | 1 |
| schedule_add (after stop) | latency p99 | ms | 1044.146 | 1044.146 | 1044.146 | 1 |
| schedule_add (before recording) | latency max | ms | 669.517 | 669.517 | 669.517 | 1 |
| schedule_add (before recording) | latency p50 | ms | 414.711 | 414.711 | 414.711 | 1 |
| schedule_add (before recording) | latency p95 | ms | 472.325 | 472.325 | 472.325 | 1 |
| schedule_add (before recording) | latency p99 | ms | 669.517 | 669.517 | 669.517 | 1 |
| schedule_add (recording) | latency max | ms | 920.068 | 920.068 | 920.068 | 1 |
| schedule_add (recording) | latency p50 | ms | 461.811 | 461.811 | 461.811 | 1 |
| schedule_add (recording) | latency p95 | ms | 523.086 | 523.086 | 523.086 | 1 |
| schedule_add (recording) | latency p99 | ms | 858.633 | 858.633 | 858.633 | 1 |
| whole_run | cgroup_peak | bytes | 874332160 | 874332160 | 874332160 | 1 |
| whole_run | cpu_ms | ms | 318590 | 318590 | 318590 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 38 | 38 | 38 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 313438208 | 313438208 | 313438208 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
