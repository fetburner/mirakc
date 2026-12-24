# A (x86_64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:18:28+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 13.779 | 13.779 | 13.779 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.581 | 7.581 | 7.581 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.435 | 12.435 | 12.435 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 13.779 | 13.779 | 13.779 | 1 |
| programs_by_service (before recording) | latency max | ms | 6.698 | 6.698 | 6.698 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.89 | 1.89 | 1.89 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 4.111 | 4.111 | 4.111 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 6.698 | 6.698 | 6.698 | 1 |
| programs_by_service (recording) | latency max | ms | 7.332 | 7.332 | 7.332 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.042 | 2.042 | 2.042 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.629 | 3.629 | 3.629 | 1 |
| programs_by_service (recording) | latency p99 | ms | 6.436 | 6.436 | 6.436 | 1 |
| record_by_id (after stop) | latency max | ms | 355.452 | 355.452 | 355.452 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.277 | 10.277 | 10.277 | 1 |
| record_by_id (after stop) | latency p95 | ms | 330.112 | 330.112 | 330.112 | 1 |
| record_by_id (after stop) | latency p99 | ms | 355.452 | 355.452 | 355.452 | 1 |
| record_by_id (before recording) | latency max | ms | 81.488 | 81.488 | 81.488 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.582 | 2.582 | 2.582 | 1 |
| record_by_id (before recording) | latency p95 | ms | 19.682 | 19.682 | 19.682 | 1 |
| record_by_id (before recording) | latency p99 | ms | 81.488 | 81.488 | 81.488 | 1 |
| record_by_id (recording) | latency max | ms | 119.747 | 119.747 | 119.747 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.986 | 2.986 | 2.986 | 1 |
| record_by_id (recording) | latency p95 | ms | 76.403 | 76.403 | 76.403 | 1 |
| record_by_id (recording) | latency p99 | ms | 113.652 | 113.652 | 113.652 | 1 |
| record_delete (recording) | latency max | ms | 546.167 | 546.167 | 546.167 | 1 |
| record_delete (recording) | latency p50 | ms | 18.496 | 18.496 | 18.496 | 1 |
| record_delete (recording) | latency p95 | ms | 500.376 | 500.376 | 500.376 | 1 |
| record_delete (recording) | latency p99 | ms | 546.167 | 546.167 | 546.167 | 1 |
| recording | cgroup_current max | bytes | 853946368 | 853946368 | 853946368 | 1 |
| recording | cgroup_current p50 | bytes | 826855424 | 826855424 | 826855424 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 643507 | 643507 | 643507 | 1 |
| recording | packets p50 | packets | 642636 | 642636 | 642636 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 427.945 | 427.945 | 427.945 | 1 |
| recording | start_delay p50 | ms | 43.138 | 43.138 | 43.138 | 1 |
| recording | start_request max | ms | 404.614 | 404.614 | 404.614 | 1 |
| recording | start_request p50 | ms | 28.804 | 28.804 | 28.804 | 1 |
| recording | stop_delay max | ms | 301.244 | 301.244 | 301.244 | 1 |
| recording | stop_delay p50 | ms | -0.782 | -0.782 | -0.782 | 1 |
| recording | stop_request max | ms | 321.483 | 321.483 | 321.483 | 1 |
| recording | stop_request p50 | ms | 6.876 | 6.876 | 6.876 | 1 |
| recording | truncated_bytes max | bytes | 180 | 180 | 180 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1095.165 | 1095.165 | 1095.165 | 1 |
| records_list (after stop) | latency p50 | ms | 589.326 | 589.326 | 589.326 | 1 |
| records_list (after stop) | latency p95 | ms | 966.763 | 966.763 | 966.763 | 1 |
| records_list (after stop) | latency p99 | ms | 1095.165 | 1095.165 | 1095.165 | 1 |
| records_list (before recording) | latency max | ms | 613.48 | 613.48 | 613.48 | 1 |
| records_list (before recording) | latency p50 | ms | 526.542 | 526.542 | 526.542 | 1 |
| records_list (before recording) | latency p95 | ms | 602.09 | 602.09 | 602.09 | 1 |
| records_list (before recording) | latency p99 | ms | 613.48 | 613.48 | 613.48 | 1 |
| records_list (recording) | latency max | ms | 766.481 | 766.481 | 766.481 | 1 |
| records_list (recording) | latency p50 | ms | 555.092 | 555.092 | 555.092 | 1 |
| records_list (recording) | latency p95 | ms | 647.615 | 647.615 | 647.615 | 1 |
| records_list (recording) | latency p99 | ms | 680.596 | 680.596 | 680.596 | 1 |
| schedule_add (after stop) | latency max | ms | 930.854 | 930.854 | 930.854 | 1 |
| schedule_add (after stop) | latency p50 | ms | 370.979 | 370.979 | 370.979 | 1 |
| schedule_add (after stop) | latency p95 | ms | 750.847 | 750.847 | 750.847 | 1 |
| schedule_add (after stop) | latency p99 | ms | 930.854 | 930.854 | 930.854 | 1 |
| schedule_add (before recording) | latency max | ms | 652.895 | 652.895 | 652.895 | 1 |
| schedule_add (before recording) | latency p50 | ms | 329.98 | 329.98 | 329.98 | 1 |
| schedule_add (before recording) | latency p95 | ms | 390.629 | 390.629 | 390.629 | 1 |
| schedule_add (before recording) | latency p99 | ms | 652.895 | 652.895 | 652.895 | 1 |
| schedule_add (recording) | latency max | ms | 748.754 | 748.754 | 748.754 | 1 |
| schedule_add (recording) | latency p50 | ms | 370.158 | 370.158 | 370.158 | 1 |
| schedule_add (recording) | latency p95 | ms | 430.302 | 430.302 | 430.302 | 1 |
| schedule_add (recording) | latency p99 | ms | 712.501 | 712.501 | 712.501 | 1 |
| whole_run | cgroup_peak | bytes | 915152896 | 915152896 | 915152896 | 1 |
| whole_run | cpu_ms | ms | 290310 | 290310 | 290310 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 334540800 | 334540800 | 334540800 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
