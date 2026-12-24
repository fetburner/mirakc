# A (aarch64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:46:58+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 104.136 | 104.136 | 104.136 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.113 | 2.113 | 2.113 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.39 | 4.39 | 4.39 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 104.136 | 104.136 | 104.136 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.443 | 2.443 | 2.443 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.118 | 1.118 | 1.118 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.613 | 1.613 | 1.613 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.443 | 2.443 | 2.443 | 1 |
| programs_by_service (recording) | latency max | ms | 146.579 | 146.579 | 146.579 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.223 | 1.223 | 1.223 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.563 | 1.563 | 1.563 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.478 | 2.478 | 2.478 | 1 |
| record_by_id (after stop) | latency max | ms | 240.174 | 240.174 | 240.174 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.009 | 7.009 | 7.009 | 1 |
| record_by_id (after stop) | latency p95 | ms | 238.921 | 238.921 | 238.921 | 1 |
| record_by_id (after stop) | latency p99 | ms | 240.174 | 240.174 | 240.174 | 1 |
| record_by_id (before recording) | latency max | ms | 196.686 | 196.686 | 196.686 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.395 | 1.395 | 1.395 | 1 |
| record_by_id (before recording) | latency p95 | ms | 78.995 | 78.995 | 78.995 | 1 |
| record_by_id (before recording) | latency p99 | ms | 196.686 | 196.686 | 196.686 | 1 |
| record_by_id (recording) | latency max | ms | 316.795 | 316.795 | 316.795 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.433 | 1.433 | 1.433 | 1 |
| record_by_id (recording) | latency p95 | ms | 53.298 | 53.298 | 53.298 | 1 |
| record_by_id (recording) | latency p99 | ms | 278.55 | 278.55 | 278.55 | 1 |
| record_delete (recording) | latency max | ms | 318.278 | 318.278 | 318.278 | 1 |
| record_delete (recording) | latency p50 | ms | 11.6 | 11.6 | 11.6 | 1 |
| record_delete (recording) | latency p95 | ms | 295.642 | 295.642 | 295.642 | 1 |
| record_delete (recording) | latency p99 | ms | 318.278 | 318.278 | 318.278 | 1 |
| recording | cgroup_current max | bytes | 848211968 | 848211968 | 848211968 | 1 |
| recording | cgroup_current p50 | bytes | 811941888 | 811941888 | 811941888 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 647865 | 647865 | 647865 | 1 |
| recording | packets p50 | packets | 639150 | 639150 | 639150 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 585.414 | 585.414 | 585.414 | 1 |
| recording | start_delay p50 | ms | 17.43 | 17.43 | 17.43 | 1 |
| recording | start_request max | ms | 576.572 | 576.572 | 576.572 | 1 |
| recording | start_request p50 | ms | 16.841 | 16.841 | 16.841 | 1 |
| recording | stop_delay max | ms | 275.487 | 275.487 | 275.487 | 1 |
| recording | stop_delay p50 | ms | -1.143 | -1.143 | -1.143 | 1 |
| recording | stop_request max | ms | 282.578 | 282.578 | 282.578 | 1 |
| recording | stop_request p50 | ms | 3.406 | 3.406 | 3.406 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 658.97 | 658.97 | 658.97 | 1 |
| records_list (after stop) | latency p50 | ms | 339.974 | 339.974 | 339.974 | 1 |
| records_list (after stop) | latency p95 | ms | 413.334 | 413.334 | 413.334 | 1 |
| records_list (after stop) | latency p99 | ms | 658.97 | 658.97 | 658.97 | 1 |
| records_list (before recording) | latency max | ms | 398.855 | 398.855 | 398.855 | 1 |
| records_list (before recording) | latency p50 | ms | 328.063 | 328.063 | 328.063 | 1 |
| records_list (before recording) | latency p95 | ms | 378.113 | 378.113 | 378.113 | 1 |
| records_list (before recording) | latency p99 | ms | 398.855 | 398.855 | 398.855 | 1 |
| records_list (recording) | latency max | ms | 617.956 | 617.956 | 617.956 | 1 |
| records_list (recording) | latency p50 | ms | 337.577 | 337.577 | 337.577 | 1 |
| records_list (recording) | latency p95 | ms | 395.467 | 395.467 | 395.467 | 1 |
| records_list (recording) | latency p99 | ms | 439.403 | 439.403 | 439.403 | 1 |
| schedule_add (after stop) | latency max | ms | 400.621 | 400.621 | 400.621 | 1 |
| schedule_add (after stop) | latency p50 | ms | 119.732 | 119.732 | 119.732 | 1 |
| schedule_add (after stop) | latency p95 | ms | 222.467 | 222.467 | 222.467 | 1 |
| schedule_add (after stop) | latency p99 | ms | 400.621 | 400.621 | 400.621 | 1 |
| schedule_add (before recording) | latency max | ms | 455.824 | 455.824 | 455.824 | 1 |
| schedule_add (before recording) | latency p50 | ms | 99.338 | 99.338 | 99.338 | 1 |
| schedule_add (before recording) | latency p95 | ms | 190.225 | 190.225 | 190.225 | 1 |
| schedule_add (before recording) | latency p99 | ms | 369.362 | 369.362 | 369.362 | 1 |
| schedule_add (recording) | latency max | ms | 490.17 | 490.17 | 490.17 | 1 |
| schedule_add (recording) | latency p50 | ms | 103.873 | 103.873 | 103.873 | 1 |
| schedule_add (recording) | latency p95 | ms | 191.445 | 191.445 | 191.445 | 1 |
| schedule_add (recording) | latency p99 | ms | 340.322 | 340.322 | 340.322 | 1 |
| whole_run | cgroup_peak | bytes | 880971776 | 880971776 | 880971776 | 1 |
| whole_run | cpu_ms | ms | 245560 | 245560 | 245560 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 313430016 | 313430016 | 313430016 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
