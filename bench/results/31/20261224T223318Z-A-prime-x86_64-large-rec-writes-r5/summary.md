# A-prime (x86_64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T22:33:18+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 23.523 | 23.523 | 23.523 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 8.542 | 8.542 | 8.542 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 19.487 | 19.487 | 19.487 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 23.523 | 23.523 | 23.523 | 1 |
| programs_by_service (before recording) | latency max | ms | 6.768 | 6.768 | 6.768 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.261 | 1.261 | 1.261 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.544 | 2.544 | 2.544 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 6.768 | 6.768 | 6.768 | 1 |
| programs_by_service (recording) | latency max | ms | 7.943 | 7.943 | 7.943 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.597 | 1.597 | 1.597 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.011 | 3.011 | 3.011 | 1 |
| programs_by_service (recording) | latency p99 | ms | 6.758 | 6.758 | 6.758 | 1 |
| record_by_id (after stop) | latency max | ms | 116.114 | 116.114 | 116.114 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.507 | 10.507 | 10.507 | 1 |
| record_by_id (after stop) | latency p95 | ms | 71.006 | 71.006 | 71.006 | 1 |
| record_by_id (after stop) | latency p99 | ms | 116.114 | 116.114 | 116.114 | 1 |
| record_by_id (before recording) | latency max | ms | 33.628 | 33.628 | 33.628 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.374 | 3.374 | 3.374 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.371 | 4.371 | 4.371 | 1 |
| record_by_id (before recording) | latency p99 | ms | 33.628 | 33.628 | 33.628 | 1 |
| record_by_id (recording) | latency max | ms | 112.141 | 112.141 | 112.141 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.342 | 3.342 | 3.342 | 1 |
| record_by_id (recording) | latency p95 | ms | 9.71 | 9.71 | 9.71 | 1 |
| record_by_id (recording) | latency p99 | ms | 81.95 | 81.95 | 81.95 | 1 |
| record_delete (recording) | latency max | ms | 346.068 | 346.068 | 346.068 | 1 |
| record_delete (recording) | latency p50 | ms | 13.976 | 13.976 | 13.976 | 1 |
| record_delete (recording) | latency p95 | ms | 171.464 | 171.464 | 171.464 | 1 |
| record_delete (recording) | latency p99 | ms | 346.068 | 346.068 | 346.068 | 1 |
| recording | cgroup_current max | bytes | 940920832 | 940920832 | 940920832 | 1 |
| recording | cgroup_current p50 | bytes | 897851392 | 897851392 | 897851392 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641590 | 641590 | 641590 | 1 |
| recording | packets p50 | packets | 639760 | 639760 | 639760 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 103.531 | 103.531 | 103.531 | 1 |
| recording | start_delay p50 | ms | 39.868 | 39.868 | 39.868 | 1 |
| recording | start_request max | ms | 179.833 | 179.833 | 179.833 | 1 |
| recording | start_request p50 | ms | 27.318 | 27.318 | 27.318 | 1 |
| recording | stop_delay max | ms | 14.677 | 14.677 | 14.677 | 1 |
| recording | stop_delay p50 | ms | -2.992 | -2.992 | -2.992 | 1 |
| recording | stop_request max | ms | 29.592 | 29.592 | 29.592 | 1 |
| recording | stop_request p50 | ms | 4.387 | 4.387 | 4.387 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 493.455 | 493.455 | 493.455 | 1 |
| records_list (after stop) | latency p50 | ms | 256.007 | 256.007 | 256.007 | 1 |
| records_list (after stop) | latency p95 | ms | 474.847 | 474.847 | 474.847 | 1 |
| records_list (after stop) | latency p99 | ms | 493.455 | 493.455 | 493.455 | 1 |
| records_list (before recording) | latency max | ms | 288.382 | 288.382 | 288.382 | 1 |
| records_list (before recording) | latency p50 | ms | 229.014 | 229.014 | 229.014 | 1 |
| records_list (before recording) | latency p95 | ms | 255.712 | 255.712 | 255.712 | 1 |
| records_list (before recording) | latency p99 | ms | 288.382 | 288.382 | 288.382 | 1 |
| records_list (recording) | latency max | ms | 492 | 492 | 492 | 1 |
| records_list (recording) | latency p50 | ms | 236.557 | 236.557 | 236.557 | 1 |
| records_list (recording) | latency p95 | ms | 276.168 | 276.168 | 276.168 | 1 |
| records_list (recording) | latency p99 | ms | 311.498 | 311.498 | 311.498 | 1 |
| schedule_add (after stop) | latency max | ms | 467.777 | 467.777 | 467.777 | 1 |
| schedule_add (after stop) | latency p50 | ms | 86.028 | 86.028 | 86.028 | 1 |
| schedule_add (after stop) | latency p95 | ms | 266.731 | 266.731 | 266.731 | 1 |
| schedule_add (after stop) | latency p99 | ms | 467.777 | 467.777 | 467.777 | 1 |
| schedule_add (before recording) | latency max | ms | 356.715 | 356.715 | 356.715 | 1 |
| schedule_add (before recording) | latency p50 | ms | 60.973 | 60.973 | 60.973 | 1 |
| schedule_add (before recording) | latency p95 | ms | 93.434 | 93.434 | 93.434 | 1 |
| schedule_add (before recording) | latency p99 | ms | 293.359 | 293.359 | 293.359 | 1 |
| schedule_add (recording) | latency max | ms | 421.166 | 421.166 | 421.166 | 1 |
| schedule_add (recording) | latency p50 | ms | 71.244 | 71.244 | 71.244 | 1 |
| schedule_add (recording) | latency p95 | ms | 98.652 | 98.652 | 98.652 | 1 |
| schedule_add (recording) | latency p99 | ms | 372.841 | 372.841 | 372.841 | 1 |
| whole_run | cgroup_peak | bytes | 1002754048 | 1002754048 | 1002754048 | 1 |
| whole_run | cpu_ms | ms | 218020 | 218020 | 218020 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 414556160 | 414556160 | 414556160 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
