# one (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T18:26:13+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 3 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 3 |
| programs_by_service (after stop) | latency max | ms | 14.113 | 9.628 | 20.672 | 3 |
| programs_by_service (after stop) | latency p50 | ms | 3.164 | 2.713 | 3.186 | 3 |
| programs_by_service (after stop) | latency p95 | ms | 9.556 | 8.013 | 19.179 | 3 |
| programs_by_service (after stop) | latency p99 | ms | 14.113 | 9.628 | 20.672 | 3 |
| programs_by_service (before recording) | latency max | ms | 8.555 | 4.456 | 29.703 | 3 |
| programs_by_service (before recording) | latency p50 | ms | 1.543 | 1.503 | 1.584 | 3 |
| programs_by_service (before recording) | latency p95 | ms | 2.016 | 1.965 | 2.148 | 3 |
| programs_by_service (before recording) | latency p99 | ms | 6.173 | 3.713 | 8.543 | 3 |
| programs_by_service (recording) | latency max | ms | 27.65 | 10.881 | 28 | 3 |
| programs_by_service (recording) | latency p50 | ms | 1.489 | 1.479 | 1.527 | 3 |
| programs_by_service (recording) | latency p95 | ms | 2.034 | 2.02 | 2.107 | 3 |
| programs_by_service (recording) | latency p99 | ms | 8.947 | 6.223 | 13.606 | 3 |
| record_by_id (after stop) | latency max | ms | 18.873 | 8.019 | 30.069 | 3 |
| record_by_id (after stop) | latency p50 | ms | 5.387 | 3.949 | 5.939 | 3 |
| record_by_id (after stop) | latency p95 | ms | 11.647 | 7.886 | 25.335 | 3 |
| record_by_id (after stop) | latency p99 | ms | 18.873 | 8.019 | 30.069 | 3 |
| record_by_id (before recording) | latency max | ms | 17.53 | 11.968 | 21.333 | 3 |
| record_by_id (before recording) | latency p50 | ms | 1.496 | 1.418 | 1.531 | 3 |
| record_by_id (before recording) | latency p95 | ms | 2.14 | 2.137 | 2.212 | 3 |
| record_by_id (before recording) | latency p99 | ms | 5.115 | 3.086 | 13.386 | 3 |
| record_by_id (recording) | latency max | ms | 22.423 | 22.401 | 33.161 | 3 |
| record_by_id (recording) | latency p50 | ms | 1.464 | 1.386 | 1.522 | 3 |
| record_by_id (recording) | latency p95 | ms | 2.144 | 2.018 | 2.255 | 3 |
| record_by_id (recording) | latency p99 | ms | 7.791 | 5.2 | 8.528 | 3 |
| record_delete (recording) | latency max | ms | 28.647 | 27.464 | 28.782 | 3 |
| record_delete (recording) | latency p50 | ms | 2.513 | 2.365 | 2.687 | 3 |
| record_delete (recording) | latency p95 | ms | 26.794 | 8.802 | 27.583 | 3 |
| record_delete (recording) | latency p99 | ms | 28.647 | 27.464 | 28.782 | 3 |
| recording | cgroup_current max | bytes | 269398016 | 269316096 | 287916032 | 3 |
| recording | cgroup_current p50 | bytes | 268599296 | 268300288 | 286826496 | 3 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 3 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 3 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 3 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 3 |
| recording | packets max | packets | 212817 | 212817 | 212992 | 3 |
| recording | packets p50 | packets | 212643 | 212643 | 212730 | 3 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 3 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 3 |
| recording | start_delay max | ms | 42.585 | 35.562 | 52.442 | 3 |
| recording | start_delay p50 | ms | 28.924 | 28.68 | 33.281 | 3 |
| recording | start_request max | ms | 29.127 | 13.185 | 31.075 | 3 |
| recording | start_request p50 | ms | 7.362 | 7.061 | 7.846 | 3 |
| recording | stop_delay max | ms | 0.346 | 0.204 | 1.583 | 3 |
| recording | stop_delay p50 | ms | -8.524 | -10.704 | -4.947 | 3 |
| recording | stop_request max | ms | 2.069 | 1.91 | 7.494 | 3 |
| recording | stop_request p50 | ms | 0.808 | 0.661 | 0.814 | 3 |
| recording | truncated_bytes max | bytes | 132 | 132 | 132 | 3 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 104 | 3 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 3 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 3 |
| records_list (after stop) | latency max | ms | 33.526 | 22.92 | 35.749 | 3 |
| records_list (after stop) | latency p50 | ms | 16.076 | 15.652 | 18.166 | 3 |
| records_list (after stop) | latency p95 | ms | 24.167 | 20.655 | 32.519 | 3 |
| records_list (after stop) | latency p99 | ms | 33.526 | 22.92 | 35.749 | 3 |
| records_list (before recording) | latency max | ms | 39.326 | 32.739 | 48.607 | 3 |
| records_list (before recording) | latency p50 | ms | 11.664 | 11.603 | 12.268 | 3 |
| records_list (before recording) | latency p95 | ms | 15.307 | 14.532 | 16.453 | 3 |
| records_list (before recording) | latency p99 | ms | 20.865 | 20.815 | 30.918 | 3 |
| records_list (recording) | latency max | ms | 38.949 | 36.314 | 45.902 | 3 |
| records_list (recording) | latency p50 | ms | 11.979 | 11.682 | 12.047 | 3 |
| records_list (recording) | latency p95 | ms | 15.381 | 15.227 | 15.421 | 3 |
| records_list (recording) | latency p99 | ms | 21.298 | 21.125 | 25.436 | 3 |
| whole_run | cgroup_peak | bytes | 298078208 | 293146624 | 311238656 | 3 |
| whole_run | cpu_ms | ms | 20070 | 19400 | 20180 | 3 |
| whole_run | database_file_updates | count | 1 | 1 | 1 | 3 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 3 |
| whole_run | epg_updates | count | 11 | 10 | 11 | 3 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 3 |
| whole_run | peak_rss | bytes | 89669632 | 89423872 | 108290048 | 3 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
