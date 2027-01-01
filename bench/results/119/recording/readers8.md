# d3-readers8 (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T21:04:59+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 3 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 3 |
| programs_by_service (after stop) | latency max | ms | 55.181 | 23.549 | 57.076 | 3 |
| programs_by_service (after stop) | latency p50 | ms | 4.3 | 2.928 | 6.022 | 3 |
| programs_by_service (after stop) | latency p95 | ms | 21.578 | 15.155 | 52.422 | 3 |
| programs_by_service (after stop) | latency p99 | ms | 55.181 | 23.549 | 57.076 | 3 |
| programs_by_service (before recording) | latency max | ms | 37.287 | 20.836 | 38.901 | 3 |
| programs_by_service (before recording) | latency p50 | ms | 1.592 | 1.446 | 1.651 | 3 |
| programs_by_service (before recording) | latency p95 | ms | 9.262 | 7.819 | 9.646 | 3 |
| programs_by_service (before recording) | latency p99 | ms | 23.657 | 10.361 | 28.096 | 3 |
| programs_by_service (recording) | latency max | ms | 54.828 | 38.274 | 59.578 | 3 |
| programs_by_service (recording) | latency p50 | ms | 1.671 | 1.637 | 1.761 | 3 |
| programs_by_service (recording) | latency p95 | ms | 9.035 | 8.939 | 9.08 | 3 |
| programs_by_service (recording) | latency p99 | ms | 24.725 | 14.647 | 25.174 | 3 |
| record_by_id (after stop) | latency max | ms | 30.873 | 29.591 | 73.491 | 3 |
| record_by_id (after stop) | latency p50 | ms | 8.529 | 8.115 | 10.245 | 3 |
| record_by_id (after stop) | latency p95 | ms | 27.763 | 25.821 | 49.506 | 3 |
| record_by_id (after stop) | latency p99 | ms | 30.873 | 29.591 | 73.491 | 3 |
| record_by_id (before recording) | latency max | ms | 33.077 | 20.898 | 68.277 | 3 |
| record_by_id (before recording) | latency p50 | ms | 3.721 | 3.664 | 5.948 | 3 |
| record_by_id (before recording) | latency p95 | ms | 11.267 | 10.93 | 14.749 | 3 |
| record_by_id (before recording) | latency p99 | ms | 18.563 | 18.109 | 67.364 | 3 |
| record_by_id (recording) | latency max | ms | 66.492 | 43.199 | 128.598 | 3 |
| record_by_id (recording) | latency p50 | ms | 3.917 | 3.637 | 5.035 | 3 |
| record_by_id (recording) | latency p95 | ms | 12.195 | 11.055 | 14.033 | 3 |
| record_by_id (recording) | latency p99 | ms | 38.985 | 33.989 | 44.486 | 3 |
| record_delete (recording) | latency max | ms | 54.152 | 49.563 | 84.918 | 3 |
| record_delete (recording) | latency p50 | ms | 5.352 | 2.319 | 5.91 | 3 |
| record_delete (recording) | latency p95 | ms | 32.992 | 15.251 | 62.955 | 3 |
| record_delete (recording) | latency p99 | ms | 54.152 | 49.563 | 84.918 | 3 |
| recording | cgroup_current max | bytes | 252502016 | 252071936 | 254554112 | 3 |
| recording | cgroup_current p50 | bytes | 250568704 | 245121024 | 251437056 | 3 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 3 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 3 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 3 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 3 |
| recording | packets max | packets | 213689 | 213340 | 213863 | 3 |
| recording | packets p50 | packets | 213079 | 212817 | 213514 | 3 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 3 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 3 |
| recording | start_delay max | ms | 85.536 | 57.401 | 100.927 | 3 |
| recording | start_delay p50 | ms | 54.42 | 34.946 | 60.262 | 3 |
| recording | start_request max | ms | 59.019 | 25.061 | 116.825 | 3 |
| recording | start_request p50 | ms | 18.626 | 18.609 | 20.216 | 3 |
| recording | stop_delay max | ms | 0.863 | -0.2 | 74.188 | 3 |
| recording | stop_delay p50 | ms | -4.646 | -6.877 | -4.562 | 3 |
| recording | stop_request max | ms | 6.982 | 4.553 | 83.132 | 3 |
| recording | stop_request p50 | ms | 1.93 | 1.192 | 2.09 | 3 |
| recording | truncated_bytes max | bytes | 132 | 132 | 168 | 3 |
| recording | truncated_bytes p50 | bytes | 76 | 46 | 112 | 3 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 3 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 3 |
| records_list (after stop) | latency max | ms | 68.878 | 66.071 | 72.779 | 3 |
| records_list (after stop) | latency p50 | ms | 19.881 | 16.946 | 20.669 | 3 |
| records_list (after stop) | latency p95 | ms | 44.559 | 29.93 | 61.232 | 3 |
| records_list (after stop) | latency p99 | ms | 68.878 | 66.071 | 72.779 | 3 |
| records_list (before recording) | latency max | ms | 53.709 | 48.504 | 77.648 | 3 |
| records_list (before recording) | latency p50 | ms | 17.724 | 13.581 | 18.793 | 3 |
| records_list (before recording) | latency p95 | ms | 25.988 | 21.086 | 29.446 | 3 |
| records_list (before recording) | latency p99 | ms | 46.217 | 33.503 | 48.55 | 3 |
| records_list (recording) | latency max | ms | 83.588 | 64.783 | 321.346 | 3 |
| records_list (recording) | latency p50 | ms | 16.956 | 16.302 | 17.826 | 3 |
| records_list (recording) | latency p95 | ms | 27.282 | 25.854 | 33.599 | 3 |
| records_list (recording) | latency p99 | ms | 59.58 | 55.737 | 61.892 | 3 |
| whole_run | cgroup_peak | bytes | 275197952 | 269611008 | 276226048 | 3 |
| whole_run | cpu_ms | ms | 19280 | 18880 | 20060 | 3 |
| whole_run | database_file_updates | count | 0 | 0 | 0 | 3 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 3 |
| whole_run | epg_updates | count | 11 | 10 | 11 | 3 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 3 |
| whole_run | peak_rss | bytes | 70963200 | 70754304 | 71516160 | 3 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
