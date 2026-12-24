# A (x86_64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T19:53:29+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 7.72 | 7.72 | 7.72 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.744 | 2.744 | 2.744 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.418 | 5.418 | 5.418 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 7.72 | 7.72 | 7.72 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.806 | 1.806 | 1.806 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.24 | 1.24 | 1.24 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.558 | 1.558 | 1.558 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.806 | 1.806 | 1.806 | 1 |
| programs_by_service (recording) | latency max | ms | 6.433 | 6.433 | 6.433 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.434 | 1.434 | 1.434 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.918 | 1.918 | 1.918 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.291 | 3.291 | 3.291 | 1 |
| record_by_id (after stop) | latency max | ms | 326.243 | 326.243 | 326.243 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.924 | 5.924 | 5.924 | 1 |
| record_by_id (after stop) | latency p95 | ms | 164.601 | 164.601 | 164.601 | 1 |
| record_by_id (after stop) | latency p99 | ms | 326.243 | 326.243 | 326.243 | 1 |
| record_by_id (before recording) | latency max | ms | 20.8 | 20.8 | 20.8 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.427 | 1.427 | 1.427 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.193 | 2.193 | 2.193 | 1 |
| record_by_id (before recording) | latency p99 | ms | 20.8 | 20.8 | 20.8 | 1 |
| record_by_id (recording) | latency max | ms | 89.018 | 89.018 | 89.018 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.361 | 1.361 | 1.361 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.257 | 3.257 | 3.257 | 1 |
| record_by_id (recording) | latency p99 | ms | 30.442 | 30.442 | 30.442 | 1 |
| record_delete (recording) | latency max | ms | 343.816 | 343.816 | 343.816 | 1 |
| record_delete (recording) | latency p50 | ms | 13.454 | 13.454 | 13.454 | 1 |
| record_delete (recording) | latency p95 | ms | 233.625 | 233.625 | 233.625 | 1 |
| record_delete (recording) | latency p99 | ms | 343.816 | 343.816 | 343.816 | 1 |
| recording | cgroup_current max | bytes | 849690624 | 849690624 | 849690624 | 1 |
| recording | cgroup_current p50 | bytes | 827416576 | 827416576 | 827416576 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644204 | 644204 | 644204 | 1 |
| recording | packets p50 | packets | 639498 | 639498 | 639498 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 315.805 | 315.805 | 315.805 | 1 |
| recording | start_delay p50 | ms | 25.995 | 25.995 | 25.995 | 1 |
| recording | start_request max | ms | 298.249 | 298.249 | 298.249 | 1 |
| recording | start_request p50 | ms | 13.028 | 13.028 | 13.028 | 1 |
| recording | stop_delay max | ms | 289.748 | 289.748 | 289.748 | 1 |
| recording | stop_delay p50 | ms | -6.246 | -6.246 | -6.246 | 1 |
| recording | stop_request max | ms | 306.41 | 306.41 | 306.41 | 1 |
| recording | stop_request p50 | ms | 2.659 | 2.659 | 2.659 | 1 |
| recording | truncated_bytes max | bytes | 176 | 176 | 176 | 1 |
| recording | truncated_bytes p50 | bytes | 116 | 116 | 116 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 637.807 | 637.807 | 637.807 | 1 |
| records_list (after stop) | latency p50 | ms | 300.372 | 300.372 | 300.372 | 1 |
| records_list (after stop) | latency p95 | ms | 624.376 | 624.376 | 624.376 | 1 |
| records_list (after stop) | latency p99 | ms | 637.807 | 637.807 | 637.807 | 1 |
| records_list (before recording) | latency max | ms | 384.312 | 384.312 | 384.312 | 1 |
| records_list (before recording) | latency p50 | ms | 329.754 | 329.754 | 329.754 | 1 |
| records_list (before recording) | latency p95 | ms | 356.784 | 356.784 | 356.784 | 1 |
| records_list (before recording) | latency p99 | ms | 384.312 | 384.312 | 384.312 | 1 |
| records_list (recording) | latency max | ms | 435.765 | 435.765 | 435.765 | 1 |
| records_list (recording) | latency p50 | ms | 350.497 | 350.497 | 350.497 | 1 |
| records_list (recording) | latency p95 | ms | 375.897 | 375.897 | 375.897 | 1 |
| records_list (recording) | latency p99 | ms | 416.908 | 416.908 | 416.908 | 1 |
| whole_run | cgroup_peak | bytes | 898342912 | 898342912 | 898342912 | 1 |
| whole_run | cpu_ms | ms | 277430 | 277430 | 277430 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 320364544 | 320364544 | 320364544 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
