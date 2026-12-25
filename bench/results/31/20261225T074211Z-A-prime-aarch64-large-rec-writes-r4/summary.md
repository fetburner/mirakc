# A-prime (aarch64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:42:11+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 12.874 | 12.874 | 12.874 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.241 | 6.241 | 6.241 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.861 | 10.861 | 10.861 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 12.874 | 12.874 | 12.874 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.986 | 4.986 | 4.986 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.342 | 1.342 | 1.342 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.079 | 2.079 | 2.079 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.986 | 4.986 | 4.986 | 1 |
| programs_by_service (recording) | latency max | ms | 548.06 | 548.06 | 548.06 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.584 | 1.584 | 1.584 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.56 | 2.56 | 2.56 | 1 |
| programs_by_service (recording) | latency p99 | ms | 5.733 | 5.733 | 5.733 | 1 |
| record_by_id (after stop) | latency max | ms | 139.463 | 139.463 | 139.463 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.076 | 8.076 | 8.076 | 1 |
| record_by_id (after stop) | latency p95 | ms | 52.038 | 52.038 | 52.038 | 1 |
| record_by_id (after stop) | latency p99 | ms | 139.463 | 139.463 | 139.463 | 1 |
| record_by_id (before recording) | latency max | ms | 256.074 | 256.074 | 256.074 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.488 | 2.488 | 2.488 | 1 |
| record_by_id (before recording) | latency p95 | ms | 10.849 | 10.849 | 10.849 | 1 |
| record_by_id (before recording) | latency p99 | ms | 256.074 | 256.074 | 256.074 | 1 |
| record_by_id (recording) | latency max | ms | 285.626 | 285.626 | 285.626 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.64 | 2.64 | 2.64 | 1 |
| record_by_id (recording) | latency p95 | ms | 12.109 | 12.109 | 12.109 | 1 |
| record_by_id (recording) | latency p99 | ms | 170.311 | 170.311 | 170.311 | 1 |
| record_delete (recording) | latency max | ms | 604.311 | 604.311 | 604.311 | 1 |
| record_delete (recording) | latency p50 | ms | 17.518 | 17.518 | 17.518 | 1 |
| record_delete (recording) | latency p95 | ms | 150.665 | 150.665 | 150.665 | 1 |
| record_delete (recording) | latency p99 | ms | 604.311 | 604.311 | 604.311 | 1 |
| recording | cgroup_current max | bytes | 981528576 | 981528576 | 981528576 | 1 |
| recording | cgroup_current p50 | bytes | 914227200 | 914227200 | 914227200 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641764 | 641764 | 641764 | 1 |
| recording | packets p50 | packets | 639760 | 639760 | 639760 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 626.406 | 626.406 | 626.406 | 1 |
| recording | start_delay p50 | ms | 35.278 | 35.278 | 35.278 | 1 |
| recording | start_request max | ms | 615.621 | 615.621 | 615.621 | 1 |
| recording | start_request p50 | ms | 23.699 | 23.699 | 23.699 | 1 |
| recording | stop_delay max | ms | 27.198 | 27.198 | 27.198 | 1 |
| recording | stop_delay p50 | ms | -2.54 | -2.54 | -2.54 | 1 |
| recording | stop_request max | ms | 32.477 | 32.477 | 32.477 | 1 |
| recording | stop_request p50 | ms | 4.624 | 4.624 | 4.624 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 423.869 | 423.869 | 423.869 | 1 |
| records_list (after stop) | latency p50 | ms | 165.607 | 165.607 | 165.607 | 1 |
| records_list (after stop) | latency p95 | ms | 207.438 | 207.438 | 207.438 | 1 |
| records_list (after stop) | latency p99 | ms | 423.869 | 423.869 | 423.869 | 1 |
| records_list (before recording) | latency max | ms | 215.756 | 215.756 | 215.756 | 1 |
| records_list (before recording) | latency p50 | ms | 151.696 | 151.696 | 151.696 | 1 |
| records_list (before recording) | latency p95 | ms | 169.764 | 169.764 | 169.764 | 1 |
| records_list (before recording) | latency p99 | ms | 215.756 | 215.756 | 215.756 | 1 |
| records_list (recording) | latency max | ms | 652.984 | 652.984 | 652.984 | 1 |
| records_list (recording) | latency p50 | ms | 151.083 | 151.083 | 151.083 | 1 |
| records_list (recording) | latency p95 | ms | 158.671 | 158.671 | 158.671 | 1 |
| records_list (recording) | latency p99 | ms | 209.006 | 209.006 | 209.006 | 1 |
| schedule_add (after stop) | latency max | ms | 278.15 | 278.15 | 278.15 | 1 |
| schedule_add (after stop) | latency p50 | ms | 11.222 | 11.222 | 11.222 | 1 |
| schedule_add (after stop) | latency p95 | ms | 156.662 | 156.662 | 156.662 | 1 |
| schedule_add (after stop) | latency p99 | ms | 278.15 | 278.15 | 278.15 | 1 |
| schedule_add (before recording) | latency max | ms | 353.251 | 353.251 | 353.251 | 1 |
| schedule_add (before recording) | latency p50 | ms | 15.469 | 15.469 | 15.469 | 1 |
| schedule_add (before recording) | latency p95 | ms | 87.545 | 87.545 | 87.545 | 1 |
| schedule_add (before recording) | latency p99 | ms | 207.073 | 207.073 | 207.073 | 1 |
| schedule_add (recording) | latency max | ms | 543.231 | 543.231 | 543.231 | 1 |
| schedule_add (recording) | latency p50 | ms | 15.508 | 15.508 | 15.508 | 1 |
| schedule_add (recording) | latency p95 | ms | 28.698 | 28.698 | 28.698 | 1 |
| schedule_add (recording) | latency p99 | ms | 263.952 | 263.952 | 263.952 | 1 |
| whole_run | cgroup_peak | bytes | 1025200128 | 1025200128 | 1025200128 | 1 |
| whole_run | cpu_ms | ms | 180480 | 180480 | 180480 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 442454016 | 442454016 | 442454016 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
