# base (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T03:50:57+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 2 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 2 |
| programs_by_service (after stop) | latency max | ms | 29.258 | 21.308 | 37.207 | 2 |
| programs_by_service (after stop) | latency p50 | ms | 4.987 | 4.122 | 5.853 | 2 |
| programs_by_service (after stop) | latency p95 | ms | 12.869 | 11.629 | 14.109 | 2 |
| programs_by_service (after stop) | latency p99 | ms | 29.258 | 21.308 | 37.207 | 2 |
| programs_by_service (before recording) | latency max | ms | 19.188 | 13.966 | 24.409 | 2 |
| programs_by_service (before recording) | latency p50 | ms | 1.641 | 1.592 | 1.689 | 2 |
| programs_by_service (before recording) | latency p95 | ms | 2.465 | 2.092 | 2.839 | 2 |
| programs_by_service (before recording) | latency p99 | ms | 12.144 | 11.15 | 13.138 | 2 |
| programs_by_service (recording) | latency max | ms | 40.544 | 31.475 | 49.613 | 2 |
| programs_by_service (recording) | latency p50 | ms | 1.65 | 1.626 | 1.673 | 2 |
| programs_by_service (recording) | latency p95 | ms | 2.3 | 2.161 | 2.44 | 2 |
| programs_by_service (recording) | latency p99 | ms | 11.455 | 9.753 | 13.157 | 2 |
| record_by_id (after stop) | latency max | ms | 28.892 | 24.989 | 32.795 | 2 |
| record_by_id (after stop) | latency p50 | ms | 6.206 | 5.694 | 6.718 | 2 |
| record_by_id (after stop) | latency p95 | ms | 17.103 | 12.868 | 21.338 | 2 |
| record_by_id (after stop) | latency p99 | ms | 28.892 | 24.989 | 32.795 | 2 |
| record_by_id (before recording) | latency max | ms | 35.154 | 26.914 | 43.394 | 2 |
| record_by_id (before recording) | latency p50 | ms | 1.385 | 1.299 | 1.47 | 2 |
| record_by_id (before recording) | latency p95 | ms | 2.29 | 2.061 | 2.519 | 2 |
| record_by_id (before recording) | latency p99 | ms | 21.234 | 19.596 | 22.871 | 2 |
| record_by_id (recording) | latency max | ms | 45.816 | 41.596 | 50.037 | 2 |
| record_by_id (recording) | latency p50 | ms | 1.515 | 1.495 | 1.535 | 2 |
| record_by_id (recording) | latency p95 | ms | 2.689 | 2.573 | 2.806 | 2 |
| record_by_id (recording) | latency p99 | ms | 24.536 | 24.099 | 24.973 | 2 |
| record_delete (recording) | latency max | ms | 41.002 | 37.431 | 44.574 | 2 |
| record_delete (recording) | latency p50 | ms | 2.482 | 2.418 | 2.545 | 2 |
| record_delete (recording) | latency p95 | ms | 34.651 | 33.522 | 35.78 | 2 |
| record_delete (recording) | latency p99 | ms | 41.002 | 37.431 | 44.574 | 2 |
| recording | cgroup_current max | bytes | 580687872 | 580161536 | 581214208 | 2 |
| recording | cgroup_current p50 | bytes | 579688448 | 578885632 | 580491264 | 2 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 2 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 2 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 2 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 2 |
| recording | packets max | packets | 638365.5 | 638278 | 638453 | 2 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 2 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 2 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 2 |
| recording | start_delay max | ms | 66.945 | 66.487 | 67.403 | 2 |
| recording | start_delay p50 | ms | 34.102 | 30.461 | 37.743 | 2 |
| recording | start_request max | ms | 41.342 | 39.838 | 42.846 | 2 |
| recording | start_request p50 | ms | 8.795 | 6.849 | 10.741 | 2 |
| recording | stop_delay max | ms | -0.271 | -0.287 | -0.255 | 2 |
| recording | stop_delay p50 | ms | -4.857 | -6.234 | -3.479 | 2 |
| recording | stop_request max | ms | 2.78 | 1.985 | 3.574 | 2 |
| recording | stop_request p50 | ms | 0.694 | 0.652 | 0.736 | 2 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 2 |
| recording | truncated_bytes p50 | bytes | 110 | 68 | 152 | 2 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 2 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 2 |
| records_list (after stop) | latency max | ms | 31.696 | 29.517 | 33.875 | 2 |
| records_list (after stop) | latency p50 | ms | 19.11 | 18.611 | 19.609 | 2 |
| records_list (after stop) | latency p95 | ms | 25.563 | 25.519 | 25.608 | 2 |
| records_list (after stop) | latency p99 | ms | 31.696 | 29.517 | 33.875 | 2 |
| records_list (before recording) | latency max | ms | 40.545 | 28.683 | 52.407 | 2 |
| records_list (before recording) | latency p50 | ms | 14.907 | 13.88 | 15.934 | 2 |
| records_list (before recording) | latency p95 | ms | 17.811 | 17.557 | 18.065 | 2 |
| records_list (before recording) | latency p99 | ms | 21.414 | 18.582 | 24.246 | 2 |
| records_list (recording) | latency max | ms | 60.904 | 52.633 | 69.175 | 2 |
| records_list (recording) | latency p50 | ms | 16.301 | 16.085 | 16.517 | 2 |
| records_list (recording) | latency p95 | ms | 18.595 | 18.131 | 19.059 | 2 |
| records_list (recording) | latency p99 | ms | 32.747 | 28.012 | 37.483 | 2 |
| whole_run | cgroup_peak | bytes | 606361600 | 603648000 | 609075200 | 2 |
| whole_run | cpu_ms | ms | 38380 | 37550 | 39210 | 2 |
| whole_run | database_file_updates | count | 0 | 0 | 0 | 2 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 2 |
| whole_run | epg_updates | count | 16.5 | 16 | 17 | 2 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 2 |
| whole_run | peak_rss | bytes | 71055360 | 70889472 | 71221248 | 2 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
