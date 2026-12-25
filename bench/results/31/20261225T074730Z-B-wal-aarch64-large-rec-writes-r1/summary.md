# B-wal (aarch64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:47:30+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 6.484 | 6.484 | 6.484 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.366 | 2.366 | 2.366 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.544 | 4.544 | 4.544 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 6.484 | 6.484 | 6.484 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.312 | 1.312 | 1.312 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.901 | 0.901 | 0.901 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.197 | 1.197 | 1.197 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.305 | 1.305 | 1.305 | 1 |
| programs_by_service (recording) | latency max | ms | 98.123 | 98.123 | 98.123 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.052 | 1.052 | 1.052 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.42 | 1.42 | 1.42 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.146 | 2.146 | 2.146 | 1 |
| record_by_id (after stop) | latency max | ms | 6.979 | 6.979 | 6.979 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.537 | 4.537 | 4.537 | 1 |
| record_by_id (after stop) | latency p95 | ms | 5.518 | 5.518 | 5.518 | 1 |
| record_by_id (after stop) | latency p99 | ms | 6.979 | 6.979 | 6.979 | 1 |
| record_by_id (before recording) | latency max | ms | 6.209 | 6.209 | 6.209 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.692 | 1.692 | 1.692 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.093 | 3.093 | 3.093 | 1 |
| record_by_id (before recording) | latency p99 | ms | 5.245 | 5.245 | 5.245 | 1 |
| record_by_id (recording) | latency max | ms | 362.402 | 362.402 | 362.402 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.716 | 1.716 | 1.716 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.712 | 2.712 | 2.712 | 1 |
| record_by_id (recording) | latency p99 | ms | 6.821 | 6.821 | 6.821 | 1 |
| record_delete (recording) | latency max | ms | 148.24 | 148.24 | 148.24 | 1 |
| record_delete (recording) | latency p50 | ms | 2.374 | 2.374 | 2.374 | 1 |
| record_delete (recording) | latency p95 | ms | 103.661 | 103.661 | 103.661 | 1 |
| record_delete (recording) | latency p99 | ms | 148.24 | 148.24 | 148.24 | 1 |
| recording | cgroup_current max | bytes | 865849344 | 865849344 | 865849344 | 1 |
| recording | cgroup_current p50 | bytes | 814452736 | 814452736 | 814452736 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642461 | 642461 | 642461 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 222.343 | 222.343 | 222.343 | 1 |
| recording | start_delay p50 | ms | 16.003 | 16.003 | 16.003 | 1 |
| recording | start_request max | ms | 238.213 | 238.213 | 238.213 | 1 |
| recording | start_request p50 | ms | 4.77 | 4.77 | 4.77 | 1 |
| recording | stop_delay max | ms | 5.463 | 5.463 | 5.463 | 1 |
| recording | stop_delay p50 | ms | -1.853 | -1.853 | -1.853 | 1 |
| recording | stop_request max | ms | 9.24 | 9.24 | 9.24 | 1 |
| recording | stop_request p50 | ms | 0.774 | 0.774 | 0.774 | 1 |
| recording | truncated_bytes max | bytes | 180 | 180 | 180 | 1 |
| recording | truncated_bytes p50 | bytes | 100 | 100 | 100 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 173.279 | 173.279 | 173.279 | 1 |
| records_list (after stop) | latency p50 | ms | 87.631 | 87.631 | 87.631 | 1 |
| records_list (after stop) | latency p95 | ms | 166.946 | 166.946 | 166.946 | 1 |
| records_list (after stop) | latency p99 | ms | 173.279 | 173.279 | 173.279 | 1 |
| records_list (before recording) | latency max | ms | 168.198 | 168.198 | 168.198 | 1 |
| records_list (before recording) | latency p50 | ms | 79.976 | 79.976 | 79.976 | 1 |
| records_list (before recording) | latency p95 | ms | 82.657 | 82.657 | 82.657 | 1 |
| records_list (before recording) | latency p99 | ms | 150.627 | 150.627 | 150.627 | 1 |
| records_list (recording) | latency max | ms | 177.633 | 177.633 | 177.633 | 1 |
| records_list (recording) | latency p50 | ms | 80.939 | 80.939 | 80.939 | 1 |
| records_list (recording) | latency p95 | ms | 83.718 | 83.718 | 83.718 | 1 |
| records_list (recording) | latency p99 | ms | 132.601 | 132.601 | 132.601 | 1 |
| schedule_add (after stop) | latency max | ms | 138.283 | 138.283 | 138.283 | 1 |
| schedule_add (after stop) | latency p50 | ms | 12.431 | 12.431 | 12.431 | 1 |
| schedule_add (after stop) | latency p95 | ms | 68.169 | 68.169 | 68.169 | 1 |
| schedule_add (after stop) | latency p99 | ms | 138.283 | 138.283 | 138.283 | 1 |
| schedule_add (before recording) | latency max | ms | 54.074 | 54.074 | 54.074 | 1 |
| schedule_add (before recording) | latency p50 | ms | 8.841 | 8.841 | 8.841 | 1 |
| schedule_add (before recording) | latency p95 | ms | 10.624 | 10.624 | 10.624 | 1 |
| schedule_add (before recording) | latency p99 | ms | 45.608 | 45.608 | 45.608 | 1 |
| schedule_add (recording) | latency max | ms | 419.797 | 419.797 | 419.797 | 1 |
| schedule_add (recording) | latency p50 | ms | 9.274 | 9.274 | 9.274 | 1 |
| schedule_add (recording) | latency p95 | ms | 11.428 | 11.428 | 11.428 | 1 |
| schedule_add (recording) | latency p99 | ms | 57.823 | 57.823 | 57.823 | 1 |
| whole_run | cgroup_peak | bytes | 899919872 | 899919872 | 899919872 | 1 |
| whole_run | cpu_ms | ms | 123510 | 123510 | 123510 | 1 |
| whole_run | database_file_updates | count | 30 | 30 | 30 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 345042944 | 345042944 | 345042944 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
