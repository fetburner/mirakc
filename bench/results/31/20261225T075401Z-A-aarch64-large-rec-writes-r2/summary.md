# A (aarch64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T07:54:01+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.341 | 4.341 | 4.341 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.167 | 2.167 | 2.167 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.335 | 4.335 | 4.335 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.341 | 4.341 | 4.341 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.05 | 3.05 | 3.05 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.972 | 0.972 | 0.972 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.093 | 2.093 | 2.093 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.05 | 3.05 | 3.05 | 1 |
| programs_by_service (recording) | latency max | ms | 138.599 | 138.599 | 138.599 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.042 | 1.042 | 1.042 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.331 | 1.331 | 1.331 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.533 | 2.533 | 2.533 | 1 |
| record_by_id (after stop) | latency max | ms | 238.4 | 238.4 | 238.4 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.315 | 3.315 | 3.315 | 1 |
| record_by_id (after stop) | latency p95 | ms | 205.203 | 205.203 | 205.203 | 1 |
| record_by_id (after stop) | latency p99 | ms | 238.4 | 238.4 | 238.4 | 1 |
| record_by_id (before recording) | latency max | ms | 196.89 | 196.89 | 196.89 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.173 | 1.173 | 1.173 | 1 |
| record_by_id (before recording) | latency p95 | ms | 136.186 | 136.186 | 136.186 | 1 |
| record_by_id (before recording) | latency p99 | ms | 196.89 | 196.89 | 196.89 | 1 |
| record_by_id (recording) | latency max | ms | 306.199 | 306.199 | 306.199 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.267 | 1.267 | 1.267 | 1 |
| record_by_id (recording) | latency p95 | ms | 43.903 | 43.903 | 43.903 | 1 |
| record_by_id (recording) | latency p99 | ms | 193.828 | 193.828 | 193.828 | 1 |
| record_delete (recording) | latency max | ms | 489.012 | 489.012 | 489.012 | 1 |
| record_delete (recording) | latency p50 | ms | 9.524 | 9.524 | 9.524 | 1 |
| record_delete (recording) | latency p95 | ms | 318.554 | 318.554 | 318.554 | 1 |
| record_delete (recording) | latency p99 | ms | 489.012 | 489.012 | 489.012 | 1 |
| recording | cgroup_current max | bytes | 845369344 | 845369344 | 845369344 | 1 |
| recording | cgroup_current p50 | bytes | 810758144 | 810758144 | 810758144 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638976 | 638976 | 638976 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 264.038 | 264.038 | 264.038 | 1 |
| recording | start_delay p50 | ms | 14.213 | 14.213 | 14.213 | 1 |
| recording | start_request max | ms | 256.113 | 256.113 | 256.113 | 1 |
| recording | start_request p50 | ms | 7.366 | 7.366 | 7.366 | 1 |
| recording | stop_delay max | ms | 5.58 | 5.58 | 5.58 | 1 |
| recording | stop_delay p50 | ms | -5.926 | -5.926 | -5.926 | 1 |
| recording | stop_request max | ms | 8.998 | 8.998 | 8.998 | 1 |
| recording | stop_request p50 | ms | 0.518 | 0.518 | 0.518 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 690.063 | 690.063 | 690.063 | 1 |
| records_list (after stop) | latency p50 | ms | 333.954 | 333.954 | 333.954 | 1 |
| records_list (after stop) | latency p95 | ms | 645.292 | 645.292 | 645.292 | 1 |
| records_list (after stop) | latency p99 | ms | 690.063 | 690.063 | 690.063 | 1 |
| records_list (before recording) | latency max | ms | 399.556 | 399.556 | 399.556 | 1 |
| records_list (before recording) | latency p50 | ms | 327.526 | 327.526 | 327.526 | 1 |
| records_list (before recording) | latency p95 | ms | 371.435 | 371.435 | 371.435 | 1 |
| records_list (before recording) | latency p99 | ms | 399.556 | 399.556 | 399.556 | 1 |
| records_list (recording) | latency max | ms | 1116.466 | 1116.466 | 1116.466 | 1 |
| records_list (recording) | latency p50 | ms | 333.202 | 333.202 | 333.202 | 1 |
| records_list (recording) | latency p95 | ms | 378.866 | 378.866 | 378.866 | 1 |
| records_list (recording) | latency p99 | ms | 440.789 | 440.789 | 440.789 | 1 |
| schedule_add (after stop) | latency max | ms | 410.498 | 410.498 | 410.498 | 1 |
| schedule_add (after stop) | latency p50 | ms | 103.642 | 103.642 | 103.642 | 1 |
| schedule_add (after stop) | latency p95 | ms | 292.021 | 292.021 | 292.021 | 1 |
| schedule_add (after stop) | latency p99 | ms | 410.498 | 410.498 | 410.498 | 1 |
| schedule_add (before recording) | latency max | ms | 411.841 | 411.841 | 411.841 | 1 |
| schedule_add (before recording) | latency p50 | ms | 14.03 | 14.03 | 14.03 | 1 |
| schedule_add (before recording) | latency p95 | ms | 304.807 | 304.807 | 304.807 | 1 |
| schedule_add (before recording) | latency p99 | ms | 411.841 | 411.841 | 411.841 | 1 |
| schedule_add (recording) | latency max | ms | 1101.277 | 1101.277 | 1101.277 | 1 |
| schedule_add (recording) | latency p50 | ms | 10.163 | 10.163 | 10.163 | 1 |
| schedule_add (recording) | latency p95 | ms | 213.433 | 213.433 | 213.433 | 1 |
| schedule_add (recording) | latency p99 | ms | 392.901 | 392.901 | 392.901 | 1 |
| whole_run | cgroup_peak | bytes | 886763520 | 886763520 | 886763520 | 1 |
| whole_run | cpu_ms | ms | 240200 | 240200 | 240200 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 306790400 | 306790400 | 306790400 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
