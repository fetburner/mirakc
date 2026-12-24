# A (aarch64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T19:51:50+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.12 | 4.12 | 4.12 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.138 | 2.138 | 2.138 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.115 | 4.115 | 4.115 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.12 | 4.12 | 4.12 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.405 | 2.405 | 2.405 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.045 | 1.045 | 1.045 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.306 | 1.306 | 1.306 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.405 | 2.405 | 2.405 | 1 |
| programs_by_service (recording) | latency max | ms | 9.518 | 9.518 | 9.518 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.206 | 1.206 | 1.206 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.516 | 1.516 | 1.516 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.76 | 2.76 | 2.76 | 1 |
| record_by_id (after stop) | latency max | ms | 258.853 | 258.853 | 258.853 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.028 | 5.028 | 5.028 | 1 |
| record_by_id (after stop) | latency p95 | ms | 239.542 | 239.542 | 239.542 | 1 |
| record_by_id (after stop) | latency p99 | ms | 258.853 | 258.853 | 258.853 | 1 |
| record_by_id (before recording) | latency max | ms | 152.636 | 152.636 | 152.636 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.391 | 1.391 | 1.391 | 1 |
| record_by_id (before recording) | latency p95 | ms | 80.797 | 80.797 | 80.797 | 1 |
| record_by_id (before recording) | latency p99 | ms | 152.636 | 152.636 | 152.636 | 1 |
| record_by_id (recording) | latency max | ms | 846.285 | 846.285 | 846.285 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.484 | 1.484 | 1.484 | 1 |
| record_by_id (recording) | latency p95 | ms | 12.677 | 12.677 | 12.677 | 1 |
| record_by_id (recording) | latency p99 | ms | 263.365 | 263.365 | 263.365 | 1 |
| record_delete (recording) | latency max | ms | 373.895 | 373.895 | 373.895 | 1 |
| record_delete (recording) | latency p50 | ms | 10.07 | 10.07 | 10.07 | 1 |
| record_delete (recording) | latency p95 | ms | 306.328 | 306.328 | 306.328 | 1 |
| record_delete (recording) | latency p99 | ms | 373.895 | 373.895 | 373.895 | 1 |
| recording | cgroup_current max | bytes | 842772480 | 842772480 | 842772480 | 1 |
| recording | cgroup_current p50 | bytes | 820006912 | 820006912 | 820006912 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644379 | 644379 | 644379 | 1 |
| recording | packets p50 | packets | 642113 | 642113 | 642113 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 337.919 | 337.919 | 337.919 | 1 |
| recording | start_delay p50 | ms | 17.665 | 17.665 | 17.665 | 1 |
| recording | start_request max | ms | 329.571 | 329.571 | 329.571 | 1 |
| recording | start_request p50 | ms | 28.073 | 28.073 | 28.073 | 1 |
| recording | stop_delay max | ms | 263.696 | 263.696 | 263.696 | 1 |
| recording | stop_delay p50 | ms | -3.399 | -3.399 | -3.399 | 1 |
| recording | stop_request max | ms | 282.825 | 282.825 | 282.825 | 1 |
| recording | stop_request p50 | ms | 0.444 | 0.444 | 0.444 | 1 |
| recording | truncated_bytes max | bytes | 180 | 180 | 180 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 703.966 | 703.966 | 703.966 | 1 |
| records_list (after stop) | latency p50 | ms | 342.164 | 342.164 | 342.164 | 1 |
| records_list (after stop) | latency p95 | ms | 657.041 | 657.041 | 657.041 | 1 |
| records_list (after stop) | latency p99 | ms | 703.966 | 703.966 | 703.966 | 1 |
| records_list (before recording) | latency max | ms | 393.857 | 393.857 | 393.857 | 1 |
| records_list (before recording) | latency p50 | ms | 327.694 | 327.694 | 327.694 | 1 |
| records_list (before recording) | latency p95 | ms | 375.368 | 375.368 | 375.368 | 1 |
| records_list (before recording) | latency p99 | ms | 393.857 | 393.857 | 393.857 | 1 |
| records_list (recording) | latency max | ms | 465.945 | 465.945 | 465.945 | 1 |
| records_list (recording) | latency p50 | ms | 335.354 | 335.354 | 335.354 | 1 |
| records_list (recording) | latency p95 | ms | 368.24 | 368.24 | 368.24 | 1 |
| records_list (recording) | latency p99 | ms | 410.026 | 410.026 | 410.026 | 1 |
| whole_run | cgroup_peak | bytes | 886968320 | 886968320 | 886968320 | 1 |
| whole_run | cpu_ms | ms | 238780 | 238780 | 238780 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 303398912 | 303398912 | 303398912 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
