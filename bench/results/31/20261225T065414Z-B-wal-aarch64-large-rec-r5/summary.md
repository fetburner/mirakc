# B-wal (aarch64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:54:14+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 16.107 | 16.107 | 16.107 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.634 | 6.634 | 6.634 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.385 | 10.385 | 10.385 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 16.107 | 16.107 | 16.107 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.41 | 3.41 | 3.41 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.415 | 1.415 | 1.415 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.297 | 2.297 | 2.297 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.41 | 3.41 | 3.41 | 1 |
| programs_by_service (recording) | latency max | ms | 113.741 | 113.741 | 113.741 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.815 | 1.815 | 1.815 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.684 | 2.684 | 2.684 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.366 | 3.366 | 3.366 | 1 |
| record_by_id (after stop) | latency max | ms | 76.632 | 76.632 | 76.632 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.616 | 8.616 | 8.616 | 1 |
| record_by_id (after stop) | latency p95 | ms | 15.921 | 15.921 | 15.921 | 1 |
| record_by_id (after stop) | latency p99 | ms | 76.632 | 76.632 | 76.632 | 1 |
| record_by_id (before recording) | latency max | ms | 91.725 | 91.725 | 91.725 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.83 | 2.83 | 2.83 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.511 | 3.511 | 3.511 | 1 |
| record_by_id (before recording) | latency p99 | ms | 91.725 | 91.725 | 91.725 | 1 |
| record_by_id (recording) | latency max | ms | 107.964 | 107.964 | 107.964 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.881 | 2.881 | 2.881 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.639 | 3.639 | 3.639 | 1 |
| record_by_id (recording) | latency p99 | ms | 14.165 | 14.165 | 14.165 | 1 |
| record_delete (recording) | latency max | ms | 159.61 | 159.61 | 159.61 | 1 |
| record_delete (recording) | latency p50 | ms | 13.198 | 13.198 | 13.198 | 1 |
| record_delete (recording) | latency p95 | ms | 143.712 | 143.712 | 143.712 | 1 |
| record_delete (recording) | latency p99 | ms | 159.61 | 159.61 | 159.61 | 1 |
| recording | cgroup_current max | bytes | 845135872 | 845135872 | 845135872 | 1 |
| recording | cgroup_current p50 | bytes | 823537664 | 823537664 | 823537664 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639498 | 639498 | 639498 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 96.844 | 96.844 | 96.844 | 1 |
| recording | start_delay p50 | ms | 28.096 | 28.096 | 28.096 | 1 |
| recording | start_request max | ms | 76.607 | 76.607 | 76.607 | 1 |
| recording | start_request p50 | ms | 7.184 | 7.184 | 7.184 | 1 |
| recording | stop_delay max | ms | -0.493 | -0.493 | -0.493 | 1 |
| recording | stop_delay p50 | ms | -5.42 | -5.42 | -5.42 | 1 |
| recording | stop_request max | ms | 19.36 | 19.36 | 19.36 | 1 |
| recording | stop_request p50 | ms | 0.655 | 0.655 | 0.655 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 252.737 | 252.737 | 252.737 | 1 |
| records_list (after stop) | latency p50 | ms | 121.603 | 121.603 | 121.603 | 1 |
| records_list (after stop) | latency p95 | ms | 215.034 | 215.034 | 215.034 | 1 |
| records_list (after stop) | latency p99 | ms | 252.737 | 252.737 | 252.737 | 1 |
| records_list (before recording) | latency max | ms | 143.719 | 143.719 | 143.719 | 1 |
| records_list (before recording) | latency p50 | ms | 100.772 | 100.772 | 100.772 | 1 |
| records_list (before recording) | latency p95 | ms | 105.042 | 105.042 | 105.042 | 1 |
| records_list (before recording) | latency p99 | ms | 143.719 | 143.719 | 143.719 | 1 |
| records_list (recording) | latency max | ms | 222.785 | 222.785 | 222.785 | 1 |
| records_list (recording) | latency p50 | ms | 101.307 | 101.307 | 101.307 | 1 |
| records_list (recording) | latency p95 | ms | 106.307 | 106.307 | 106.307 | 1 |
| records_list (recording) | latency p99 | ms | 141.248 | 141.248 | 141.248 | 1 |
| whole_run | cgroup_peak | bytes | 899428352 | 899428352 | 899428352 | 1 |
| whole_run | cpu_ms | ms | 137520 | 137520 | 137520 | 1 |
| whole_run | database_file_updates | count | 10 | 10 | 10 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 325890048 | 325890048 | 325890048 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
