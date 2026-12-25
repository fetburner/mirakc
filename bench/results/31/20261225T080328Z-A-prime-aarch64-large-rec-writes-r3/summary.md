# A-prime (aarch64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T08:03:28+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 143.363 | 143.363 | 143.363 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.907 | 6.907 | 6.907 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 26.435 | 26.435 | 26.435 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 143.363 | 143.363 | 143.363 | 1 |
| programs_by_service (before recording) | latency max | ms | 29.186 | 29.186 | 29.186 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.595 | 1.595 | 1.595 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 9.822 | 9.822 | 9.822 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 29.186 | 29.186 | 29.186 | 1 |
| programs_by_service (recording) | latency max | ms | 124.188 | 124.188 | 124.188 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.992 | 1.992 | 1.992 | 1 |
| programs_by_service (recording) | latency p95 | ms | 9.391 | 9.391 | 9.391 | 1 |
| programs_by_service (recording) | latency p99 | ms | 10.908 | 10.908 | 10.908 | 1 |
| record_by_id (after stop) | latency max | ms | 486.809 | 486.809 | 486.809 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.624 | 7.624 | 7.624 | 1 |
| record_by_id (after stop) | latency p95 | ms | 293.422 | 293.422 | 293.422 | 1 |
| record_by_id (after stop) | latency p99 | ms | 486.809 | 486.809 | 486.809 | 1 |
| record_by_id (before recording) | latency max | ms | 153.818 | 153.818 | 153.818 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.774 | 2.774 | 2.774 | 1 |
| record_by_id (before recording) | latency p95 | ms | 73.528 | 73.528 | 73.528 | 1 |
| record_by_id (before recording) | latency p99 | ms | 153.818 | 153.818 | 153.818 | 1 |
| record_by_id (recording) | latency max | ms | 1203.858 | 1203.858 | 1203.858 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.727 | 2.727 | 2.727 | 1 |
| record_by_id (recording) | latency p95 | ms | 28.439 | 28.439 | 28.439 | 1 |
| record_by_id (recording) | latency p99 | ms | 380.103 | 380.103 | 380.103 | 1 |
| record_delete (recording) | latency max | ms | 539.379 | 539.379 | 539.379 | 1 |
| record_delete (recording) | latency p50 | ms | 18.243 | 18.243 | 18.243 | 1 |
| record_delete (recording) | latency p95 | ms | 262.709 | 262.709 | 262.709 | 1 |
| record_delete (recording) | latency p99 | ms | 539.379 | 539.379 | 539.379 | 1 |
| recording | cgroup_current max | bytes | 1157836800 | 1157836800 | 1157836800 | 1 |
| recording | cgroup_current p50 | bytes | 1110532096 | 1110532096 | 1110532096 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641764 | 641764 | 641764 | 1 |
| recording | packets p50 | packets | 639237 | 639237 | 639237 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 563.987 | 563.987 | 563.987 | 1 |
| recording | start_delay p50 | ms | 42.37 | 42.37 | 42.37 | 1 |
| recording | start_request max | ms | 557.226 | 557.226 | 557.226 | 1 |
| recording | start_request p50 | ms | 43.461 | 43.461 | 43.461 | 1 |
| recording | stop_delay max | ms | 8.46 | 8.46 | 8.46 | 1 |
| recording | stop_delay p50 | ms | -7.188 | -7.188 | -7.188 | 1 |
| recording | stop_request max | ms | 21.417 | 21.417 | 21.417 | 1 |
| recording | stop_request p50 | ms | 2.961 | 2.961 | 2.961 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 82 | 82 | 82 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 773.465 | 773.465 | 773.465 | 1 |
| records_list (after stop) | latency p50 | ms | 192.392 | 192.392 | 192.392 | 1 |
| records_list (after stop) | latency p95 | ms | 329.084 | 329.084 | 329.084 | 1 |
| records_list (after stop) | latency p99 | ms | 773.465 | 773.465 | 773.465 | 1 |
| records_list (before recording) | latency max | ms | 542.126 | 542.126 | 542.126 | 1 |
| records_list (before recording) | latency p50 | ms | 167.316 | 167.316 | 167.316 | 1 |
| records_list (before recording) | latency p95 | ms | 217.701 | 217.701 | 217.701 | 1 |
| records_list (before recording) | latency p99 | ms | 542.126 | 542.126 | 542.126 | 1 |
| records_list (recording) | latency max | ms | 743.384 | 743.384 | 743.384 | 1 |
| records_list (recording) | latency p50 | ms | 167.92 | 167.92 | 167.92 | 1 |
| records_list (recording) | latency p95 | ms | 191.946 | 191.946 | 191.946 | 1 |
| records_list (recording) | latency p99 | ms | 433.712 | 433.712 | 433.712 | 1 |
| schedule_add (after stop) | latency max | ms | 679.616 | 679.616 | 679.616 | 1 |
| schedule_add (after stop) | latency p50 | ms | 16.9 | 16.9 | 16.9 | 1 |
| schedule_add (after stop) | latency p95 | ms | 457.316 | 457.316 | 457.316 | 1 |
| schedule_add (after stop) | latency p99 | ms | 679.616 | 679.616 | 679.616 | 1 |
| schedule_add (before recording) | latency max | ms | 405.55 | 405.55 | 405.55 | 1 |
| schedule_add (before recording) | latency p50 | ms | 22.691 | 22.691 | 22.691 | 1 |
| schedule_add (before recording) | latency p95 | ms | 145.883 | 145.883 | 145.883 | 1 |
| schedule_add (before recording) | latency p99 | ms | 261.906 | 261.906 | 261.906 | 1 |
| schedule_add (recording) | latency max | ms | 1010.563 | 1010.563 | 1010.563 | 1 |
| schedule_add (recording) | latency p50 | ms | 11.945 | 11.945 | 11.945 | 1 |
| schedule_add (recording) | latency p95 | ms | 146.557 | 146.557 | 146.557 | 1 |
| schedule_add (recording) | latency p99 | ms | 397.545 | 397.545 | 397.545 | 1 |
| whole_run | cgroup_peak | bytes | 1210904576 | 1210904576 | 1210904576 | 1 |
| whole_run | cpu_ms | ms | 186470 | 186470 | 186470 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 616828928 | 616828928 | 616828928 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
