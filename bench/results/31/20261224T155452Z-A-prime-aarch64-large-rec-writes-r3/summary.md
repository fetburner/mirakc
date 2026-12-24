# A-prime (aarch64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:54:52+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 13.491 | 13.491 | 13.491 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.434 | 3.434 | 3.434 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.23 | 10.23 | 10.23 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 13.491 | 13.491 | 13.491 | 1 |
| programs_by_service (before recording) | latency max | ms | 8.301 | 8.301 | 8.301 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.332 | 1.332 | 1.332 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.319 | 2.319 | 2.319 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 8.301 | 8.301 | 8.301 | 1 |
| programs_by_service (recording) | latency max | ms | 113.476 | 113.476 | 113.476 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.62 | 1.62 | 1.62 | 1 |
| programs_by_service (recording) | latency p95 | ms | 8.473 | 8.473 | 8.473 | 1 |
| programs_by_service (recording) | latency p99 | ms | 9.806 | 9.806 | 9.806 | 1 |
| record_by_id (after stop) | latency max | ms | 584.465 | 584.465 | 584.465 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.417 | 8.417 | 8.417 | 1 |
| record_by_id (after stop) | latency p95 | ms | 357.856 | 357.856 | 357.856 | 1 |
| record_by_id (after stop) | latency p99 | ms | 584.465 | 584.465 | 584.465 | 1 |
| record_by_id (before recording) | latency max | ms | 350.941 | 350.941 | 350.941 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.866 | 2.866 | 2.866 | 1 |
| record_by_id (before recording) | latency p95 | ms | 23.872 | 23.872 | 23.872 | 1 |
| record_by_id (before recording) | latency p99 | ms | 350.941 | 350.941 | 350.941 | 1 |
| record_by_id (recording) | latency max | ms | 612.699 | 612.699 | 612.699 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.747 | 2.747 | 2.747 | 1 |
| record_by_id (recording) | latency p95 | ms | 43.475 | 43.475 | 43.475 | 1 |
| record_by_id (recording) | latency p99 | ms | 351.128 | 351.128 | 351.128 | 1 |
| record_delete (recording) | latency max | ms | 413.294 | 413.294 | 413.294 | 1 |
| record_delete (recording) | latency p50 | ms | 21.11 | 21.11 | 21.11 | 1 |
| record_delete (recording) | latency p95 | ms | 156.6 | 156.6 | 156.6 | 1 |
| record_delete (recording) | latency p99 | ms | 413.294 | 413.294 | 413.294 | 1 |
| recording | cgroup_current max | bytes | 977592320 | 977592320 | 977592320 | 1 |
| recording | cgroup_current p50 | bytes | 930934784 | 930934784 | 930934784 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641590 | 641590 | 641590 | 1 |
| recording | packets p50 | packets | 639585.5 | 639585.5 | 639585.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 177.993 | 177.993 | 177.993 | 1 |
| recording | start_delay p50 | ms | 30.64 | 30.64 | 30.64 | 1 |
| recording | start_request max | ms | 292.752 | 292.752 | 292.752 | 1 |
| recording | start_request p50 | ms | 32.373 | 32.373 | 32.373 | 1 |
| recording | stop_delay max | ms | 60.301 | 60.301 | 60.301 | 1 |
| recording | stop_delay p50 | ms | -3.376 | -3.376 | -3.376 | 1 |
| recording | stop_request max | ms | 68.804 | 68.804 | 68.804 | 1 |
| recording | stop_request p50 | ms | 5.339 | 5.339 | 5.339 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 100 | 100 | 100 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 482.692 | 482.692 | 482.692 | 1 |
| records_list (after stop) | latency p50 | ms | 172.969 | 172.969 | 172.969 | 1 |
| records_list (after stop) | latency p95 | ms | 397.65 | 397.65 | 397.65 | 1 |
| records_list (after stop) | latency p99 | ms | 482.692 | 482.692 | 482.692 | 1 |
| records_list (before recording) | latency max | ms | 240.035 | 240.035 | 240.035 | 1 |
| records_list (before recording) | latency p50 | ms | 156.42 | 156.42 | 156.42 | 1 |
| records_list (before recording) | latency p95 | ms | 193.91 | 193.91 | 193.91 | 1 |
| records_list (before recording) | latency p99 | ms | 240.035 | 240.035 | 240.035 | 1 |
| records_list (recording) | latency max | ms | 845.834 | 845.834 | 845.834 | 1 |
| records_list (recording) | latency p50 | ms | 155.866 | 155.866 | 155.866 | 1 |
| records_list (recording) | latency p95 | ms | 166.076 | 166.076 | 166.076 | 1 |
| records_list (recording) | latency p99 | ms | 313.525 | 313.525 | 313.525 | 1 |
| schedule_add (after stop) | latency max | ms | 531.57 | 531.57 | 531.57 | 1 |
| schedule_add (after stop) | latency p50 | ms | 24.484 | 24.484 | 24.484 | 1 |
| schedule_add (after stop) | latency p95 | ms | 426.047 | 426.047 | 426.047 | 1 |
| schedule_add (after stop) | latency p99 | ms | 531.57 | 531.57 | 531.57 | 1 |
| schedule_add (before recording) | latency max | ms | 418.161 | 418.161 | 418.161 | 1 |
| schedule_add (before recording) | latency p50 | ms | 14.976 | 14.976 | 14.976 | 1 |
| schedule_add (before recording) | latency p95 | ms | 30.016 | 30.016 | 30.016 | 1 |
| schedule_add (before recording) | latency p99 | ms | 410.046 | 410.046 | 410.046 | 1 |
| schedule_add (recording) | latency max | ms | 707.446 | 707.446 | 707.446 | 1 |
| schedule_add (recording) | latency p50 | ms | 15.023 | 15.023 | 15.023 | 1 |
| schedule_add (recording) | latency p95 | ms | 34.82 | 34.82 | 34.82 | 1 |
| schedule_add (recording) | latency p99 | ms | 390.818 | 390.818 | 390.818 | 1 |
| whole_run | cgroup_peak | bytes | 1008963584 | 1008963584 | 1008963584 | 1 |
| whole_run | cpu_ms | ms | 179090 | 179090 | 179090 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 423989248 | 423989248 | 423989248 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
