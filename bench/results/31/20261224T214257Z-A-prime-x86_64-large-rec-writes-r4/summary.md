# A-prime (x86_64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T21:42:57+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 283.585 | 283.585 | 283.585 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.821 | 3.821 | 3.821 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.03 | 12.03 | 12.03 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 283.585 | 283.585 | 283.585 | 1 |
| programs_by_service (before recording) | latency max | ms | 10.237 | 10.237 | 10.237 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.325 | 1.325 | 1.325 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 7.744 | 7.744 | 7.744 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 10.237 | 10.237 | 10.237 | 1 |
| programs_by_service (recording) | latency max | ms | 146.638 | 146.638 | 146.638 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.624 | 1.624 | 1.624 | 1 |
| programs_by_service (recording) | latency p95 | ms | 7.525 | 7.525 | 7.525 | 1 |
| programs_by_service (recording) | latency p99 | ms | 9.507 | 9.507 | 9.507 | 1 |
| record_by_id (after stop) | latency max | ms | 158.238 | 158.238 | 158.238 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.158 | 6.158 | 6.158 | 1 |
| record_by_id (after stop) | latency p95 | ms | 142.221 | 142.221 | 142.221 | 1 |
| record_by_id (after stop) | latency p99 | ms | 158.238 | 158.238 | 158.238 | 1 |
| record_by_id (before recording) | latency max | ms | 355.196 | 355.196 | 355.196 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.681 | 2.681 | 2.681 | 1 |
| record_by_id (before recording) | latency p95 | ms | 9.867 | 9.867 | 9.867 | 1 |
| record_by_id (before recording) | latency p99 | ms | 355.196 | 355.196 | 355.196 | 1 |
| record_by_id (recording) | latency max | ms | 743.481 | 743.481 | 743.481 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.753 | 2.753 | 2.753 | 1 |
| record_by_id (recording) | latency p95 | ms | 62.526 | 62.526 | 62.526 | 1 |
| record_by_id (recording) | latency p99 | ms | 314.838 | 314.838 | 314.838 | 1 |
| record_delete (recording) | latency max | ms | 418.393 | 418.393 | 418.393 | 1 |
| record_delete (recording) | latency p50 | ms | 18.857 | 18.857 | 18.857 | 1 |
| record_delete (recording) | latency p95 | ms | 123.689 | 123.689 | 123.689 | 1 |
| record_delete (recording) | latency p99 | ms | 418.393 | 418.393 | 418.393 | 1 |
| recording | cgroup_current max | bytes | 1208094720 | 1208094720 | 1208094720 | 1 |
| recording | cgroup_current p50 | bytes | 1108840448 | 1108840448 | 1108840448 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644727 | 644727 | 644727 | 1 |
| recording | packets p50 | packets | 639498 | 639498 | 639498 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 377.056 | 377.056 | 377.056 | 1 |
| recording | start_delay p50 | ms | 50.132 | 50.132 | 50.132 | 1 |
| recording | start_request max | ms | 381.135 | 381.135 | 381.135 | 1 |
| recording | start_request p50 | ms | 41.597 | 41.597 | 41.597 | 1 |
| recording | stop_delay max | ms | 65.127 | 65.127 | 65.127 | 1 |
| recording | stop_delay p50 | ms | -5.367 | -5.367 | -5.367 | 1 |
| recording | stop_request max | ms | 81.798 | 81.798 | 81.798 | 1 |
| recording | stop_request p50 | ms | 0.536 | 0.536 | 0.536 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 108 | 108 | 108 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 551.216 | 551.216 | 551.216 | 1 |
| records_list (after stop) | latency p50 | ms | 183.656 | 183.656 | 183.656 | 1 |
| records_list (after stop) | latency p95 | ms | 427.491 | 427.491 | 427.491 | 1 |
| records_list (after stop) | latency p99 | ms | 551.216 | 551.216 | 551.216 | 1 |
| records_list (before recording) | latency max | ms | 484.389 | 484.389 | 484.389 | 1 |
| records_list (before recording) | latency p50 | ms | 162.11 | 162.11 | 162.11 | 1 |
| records_list (before recording) | latency p95 | ms | 230.884 | 230.884 | 230.884 | 1 |
| records_list (before recording) | latency p99 | ms | 484.389 | 484.389 | 484.389 | 1 |
| records_list (recording) | latency max | ms | 525.579 | 525.579 | 525.579 | 1 |
| records_list (recording) | latency p50 | ms | 164.671 | 164.671 | 164.671 | 1 |
| records_list (recording) | latency p95 | ms | 209.814 | 209.814 | 209.814 | 1 |
| records_list (recording) | latency p99 | ms | 296.589 | 296.589 | 296.589 | 1 |
| schedule_add (after stop) | latency max | ms | 318.942 | 318.942 | 318.942 | 1 |
| schedule_add (after stop) | latency p50 | ms | 11.973 | 11.973 | 11.973 | 1 |
| schedule_add (after stop) | latency p95 | ms | 313.147 | 313.147 | 313.147 | 1 |
| schedule_add (after stop) | latency p99 | ms | 318.942 | 318.942 | 318.942 | 1 |
| schedule_add (before recording) | latency max | ms | 490.706 | 490.706 | 490.706 | 1 |
| schedule_add (before recording) | latency p50 | ms | 14.292 | 14.292 | 14.292 | 1 |
| schedule_add (before recording) | latency p95 | ms | 134.614 | 134.614 | 134.614 | 1 |
| schedule_add (before recording) | latency p99 | ms | 440.739 | 440.739 | 440.739 | 1 |
| schedule_add (recording) | latency max | ms | 799.559 | 799.559 | 799.559 | 1 |
| schedule_add (recording) | latency p50 | ms | 20.963 | 20.963 | 20.963 | 1 |
| schedule_add (recording) | latency p95 | ms | 143.213 | 143.213 | 143.213 | 1 |
| schedule_add (recording) | latency p99 | ms | 398.019 | 398.019 | 398.019 | 1 |
| whole_run | cgroup_peak | bytes | 1279537152 | 1279537152 | 1279537152 | 1 |
| whole_run | cpu_ms | ms | 189430 | 189430 | 189430 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 661430272 | 661430272 | 661430272 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
