# A (x86_64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:34:03+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 6.778 | 6.778 | 6.778 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.038 | 3.038 | 3.038 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 6.706 | 6.706 | 6.706 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 6.778 | 6.778 | 6.778 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.179 | 2.179 | 2.179 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.509 | 1.509 | 1.509 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.984 | 1.984 | 1.984 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.179 | 2.179 | 2.179 | 1 |
| programs_by_service (recording) | latency max | ms | 12.015 | 12.015 | 12.015 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.592 | 1.592 | 1.592 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.247 | 2.247 | 2.247 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.598 | 3.598 | 3.598 | 1 |
| record_by_id (after stop) | latency max | ms | 281.487 | 281.487 | 281.487 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.505 | 7.505 | 7.505 | 1 |
| record_by_id (after stop) | latency p95 | ms | 261.622 | 261.622 | 261.622 | 1 |
| record_by_id (after stop) | latency p99 | ms | 281.487 | 281.487 | 281.487 | 1 |
| record_by_id (before recording) | latency max | ms | 276.831 | 276.831 | 276.831 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.032 | 2.032 | 2.032 | 1 |
| record_by_id (before recording) | latency p95 | ms | 162.455 | 162.455 | 162.455 | 1 |
| record_by_id (before recording) | latency p99 | ms | 276.831 | 276.831 | 276.831 | 1 |
| record_by_id (recording) | latency max | ms | 732.336 | 732.336 | 732.336 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.146 | 2.146 | 2.146 | 1 |
| record_by_id (recording) | latency p95 | ms | 225.564 | 225.564 | 225.564 | 1 |
| record_by_id (recording) | latency p99 | ms | 352.86 | 352.86 | 352.86 | 1 |
| record_delete (recording) | latency max | ms | 708.685 | 708.685 | 708.685 | 1 |
| record_delete (recording) | latency p50 | ms | 21.488 | 21.488 | 21.488 | 1 |
| record_delete (recording) | latency p95 | ms | 417.574 | 417.574 | 417.574 | 1 |
| record_delete (recording) | latency p99 | ms | 708.685 | 708.685 | 708.685 | 1 |
| recording | cgroup_current max | bytes | 825225216 | 825225216 | 825225216 | 1 |
| recording | cgroup_current p50 | bytes | 801996800 | 801996800 | 801996800 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 647690 | 647690 | 647690 | 1 |
| recording | packets p50 | packets | 640283 | 640283 | 640283 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 732.083 | 732.083 | 732.083 | 1 |
| recording | start_delay p50 | ms | 25.894 | 25.894 | 25.894 | 1 |
| recording | start_request max | ms | 713.156 | 713.156 | 713.156 | 1 |
| recording | start_request p50 | ms | 11.003 | 11.003 | 11.003 | 1 |
| recording | stop_delay max | ms | 384.027 | 384.027 | 384.027 | 1 |
| recording | stop_delay p50 | ms | -0.306 | -0.306 | -0.306 | 1 |
| recording | stop_request max | ms | 486.949 | 486.949 | 486.949 | 1 |
| recording | stop_request p50 | ms | 1.077 | 1.077 | 1.077 | 1 |
| recording | truncated_bytes max | bytes | 180 | 180 | 180 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 891.954 | 891.954 | 891.954 | 1 |
| records_list (after stop) | latency p50 | ms | 489.081 | 489.081 | 489.081 | 1 |
| records_list (after stop) | latency p95 | ms | 888.248 | 888.248 | 888.248 | 1 |
| records_list (after stop) | latency p99 | ms | 891.954 | 891.954 | 891.954 | 1 |
| records_list (before recording) | latency max | ms | 550.477 | 550.477 | 550.477 | 1 |
| records_list (before recording) | latency p50 | ms | 427.674 | 427.674 | 427.674 | 1 |
| records_list (before recording) | latency p95 | ms | 520.995 | 520.995 | 520.995 | 1 |
| records_list (before recording) | latency p99 | ms | 550.477 | 550.477 | 550.477 | 1 |
| records_list (recording) | latency max | ms | 611.787 | 611.787 | 611.787 | 1 |
| records_list (recording) | latency p50 | ms | 451.503 | 451.503 | 451.503 | 1 |
| records_list (recording) | latency p95 | ms | 545.254 | 545.254 | 545.254 | 1 |
| records_list (recording) | latency p99 | ms | 561.803 | 561.803 | 561.803 | 1 |
| whole_run | cgroup_peak | bytes | 871403520 | 871403520 | 871403520 | 1 |
| whole_run | cpu_ms | ms | 278720 | 278720 | 278720 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 302186496 | 302186496 | 302186496 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
