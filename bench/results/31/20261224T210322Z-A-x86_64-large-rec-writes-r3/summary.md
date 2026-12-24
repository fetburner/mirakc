# A (x86_64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T21:03:22+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 5.081 | 5.081 | 5.081 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.519 | 2.519 | 2.519 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.912 | 4.912 | 4.912 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 5.081 | 5.081 | 5.081 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.276 | 4.276 | 4.276 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.435 | 1.435 | 1.435 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.388 | 2.388 | 2.388 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.276 | 4.276 | 4.276 | 1 |
| programs_by_service (recording) | latency max | ms | 5.7 | 5.7 | 5.7 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.479 | 1.479 | 1.479 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.003 | 2.003 | 2.003 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.911 | 4.911 | 4.911 | 1 |
| record_by_id (after stop) | latency max | ms | 176.544 | 176.544 | 176.544 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.999 | 5.999 | 5.999 | 1 |
| record_by_id (after stop) | latency p95 | ms | 174.974 | 174.974 | 174.974 | 1 |
| record_by_id (after stop) | latency p99 | ms | 176.544 | 176.544 | 176.544 | 1 |
| record_by_id (before recording) | latency max | ms | 6.452 | 6.452 | 6.452 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.649 | 1.649 | 1.649 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.647 | 2.647 | 2.647 | 1 |
| record_by_id (before recording) | latency p99 | ms | 6.452 | 6.452 | 6.452 | 1 |
| record_by_id (recording) | latency max | ms | 93.349 | 93.349 | 93.349 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.398 | 1.398 | 1.398 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.028 | 5.028 | 5.028 | 1 |
| record_by_id (recording) | latency p99 | ms | 37.6 | 37.6 | 37.6 | 1 |
| record_delete (recording) | latency max | ms | 320.947 | 320.947 | 320.947 | 1 |
| record_delete (recording) | latency p50 | ms | 10.834 | 10.834 | 10.834 | 1 |
| record_delete (recording) | latency p95 | ms | 306.201 | 306.201 | 306.201 | 1 |
| record_delete (recording) | latency p99 | ms | 320.947 | 320.947 | 320.947 | 1 |
| recording | cgroup_current max | bytes | 844804096 | 844804096 | 844804096 | 1 |
| recording | cgroup_current p50 | bytes | 830324736 | 830324736 | 830324736 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642113 | 642113 | 642113 | 1 |
| recording | packets p50 | packets | 639585.5 | 639585.5 | 639585.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 329.705 | 329.705 | 329.705 | 1 |
| recording | start_delay p50 | ms | 28.998 | 28.998 | 28.998 | 1 |
| recording | start_request max | ms | 313.189 | 313.189 | 313.189 | 1 |
| recording | start_request p50 | ms | 15.82 | 15.82 | 15.82 | 1 |
| recording | stop_delay max | ms | 222.488 | 222.488 | 222.488 | 1 |
| recording | stop_delay p50 | ms | -3.997 | -3.997 | -3.997 | 1 |
| recording | stop_request max | ms | 233.096 | 233.096 | 233.096 | 1 |
| recording | stop_request p50 | ms | 2.822 | 2.822 | 2.822 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 733.096 | 733.096 | 733.096 | 1 |
| records_list (after stop) | latency p50 | ms | 298.996 | 298.996 | 298.996 | 1 |
| records_list (after stop) | latency p95 | ms | 653.948 | 653.948 | 653.948 | 1 |
| records_list (after stop) | latency p99 | ms | 733.096 | 733.096 | 733.096 | 1 |
| records_list (before recording) | latency max | ms | 402.639 | 402.639 | 402.639 | 1 |
| records_list (before recording) | latency p50 | ms | 343.39 | 343.39 | 343.39 | 1 |
| records_list (before recording) | latency p95 | ms | 379.046 | 379.046 | 379.046 | 1 |
| records_list (before recording) | latency p99 | ms | 402.639 | 402.639 | 402.639 | 1 |
| records_list (recording) | latency max | ms | 446.92 | 446.92 | 446.92 | 1 |
| records_list (recording) | latency p50 | ms | 359.181 | 359.181 | 359.181 | 1 |
| records_list (recording) | latency p95 | ms | 385.307 | 385.307 | 385.307 | 1 |
| records_list (recording) | latency p99 | ms | 427.795 | 427.795 | 427.795 | 1 |
| schedule_add (after stop) | latency max | ms | 510.57 | 510.57 | 510.57 | 1 |
| schedule_add (after stop) | latency p50 | ms | 71.296 | 71.296 | 71.296 | 1 |
| schedule_add (after stop) | latency p95 | ms | 356.312 | 356.312 | 356.312 | 1 |
| schedule_add (after stop) | latency p99 | ms | 510.57 | 510.57 | 510.57 | 1 |
| schedule_add (before recording) | latency max | ms | 351.534 | 351.534 | 351.534 | 1 |
| schedule_add (before recording) | latency p50 | ms | 102.297 | 102.297 | 102.297 | 1 |
| schedule_add (before recording) | latency p95 | ms | 193.391 | 193.391 | 193.391 | 1 |
| schedule_add (before recording) | latency p99 | ms | 311.404 | 311.404 | 311.404 | 1 |
| schedule_add (recording) | latency max | ms | 354.249 | 354.249 | 354.249 | 1 |
| schedule_add (recording) | latency p50 | ms | 128.83 | 128.83 | 128.83 | 1 |
| schedule_add (recording) | latency p95 | ms | 210.007 | 210.007 | 210.007 | 1 |
| schedule_add (recording) | latency p99 | ms | 310.222 | 310.222 | 310.222 | 1 |
| whole_run | cgroup_peak | bytes | 893173760 | 893173760 | 893173760 | 1 |
| whole_run | cpu_ms | ms | 288810 | 288810 | 288810 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 305446912 | 305446912 | 305446912 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
