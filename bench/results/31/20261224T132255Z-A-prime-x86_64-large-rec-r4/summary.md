# A-prime (x86_64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T13:22:56+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.783 | 4.783 | 4.783 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.748 | 2.748 | 2.748 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.666 | 4.666 | 4.666 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.783 | 4.783 | 4.783 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.865 | 4.865 | 4.865 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.113 | 1.113 | 1.113 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.325 | 1.325 | 1.325 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.865 | 4.865 | 4.865 | 1 |
| programs_by_service (recording) | latency max | ms | 8.777 | 8.777 | 8.777 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.261 | 1.261 | 1.261 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.621 | 1.621 | 1.621 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.994 | 1.994 | 1.994 | 1 |
| record_by_id (after stop) | latency max | ms | 92.414 | 92.414 | 92.414 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.825 | 4.825 | 4.825 | 1 |
| record_by_id (after stop) | latency p95 | ms | 8.17 | 8.17 | 8.17 | 1 |
| record_by_id (after stop) | latency p99 | ms | 92.414 | 92.414 | 92.414 | 1 |
| record_by_id (before recording) | latency max | ms | 26.626 | 26.626 | 26.626 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.261 | 1.261 | 1.261 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.292 | 2.292 | 2.292 | 1 |
| record_by_id (before recording) | latency p99 | ms | 26.626 | 26.626 | 26.626 | 1 |
| record_by_id (recording) | latency max | ms | 98.698 | 98.698 | 98.698 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.385 | 1.385 | 1.385 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.296 | 2.296 | 2.296 | 1 |
| record_by_id (recording) | latency p99 | ms | 22.846 | 22.846 | 22.846 | 1 |
| record_delete (recording) | latency max | ms | 190.27 | 190.27 | 190.27 | 1 |
| record_delete (recording) | latency p50 | ms | 2.634 | 2.634 | 2.634 | 1 |
| record_delete (recording) | latency p95 | ms | 70.584 | 70.584 | 70.584 | 1 |
| record_delete (recording) | latency p99 | ms | 190.27 | 190.27 | 190.27 | 1 |
| recording | cgroup_current max | bytes | 975724544 | 975724544 | 975724544 | 1 |
| recording | cgroup_current p50 | bytes | 909099008 | 909099008 | 909099008 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638540 | 638540 | 638540 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 146.243 | 146.243 | 146.243 | 1 |
| recording | start_delay p50 | ms | 28.267 | 28.267 | 28.267 | 1 |
| recording | start_request max | ms | 136.857 | 136.857 | 136.857 | 1 |
| recording | start_request p50 | ms | 14.819 | 14.819 | 14.819 | 1 |
| recording | stop_delay max | ms | 2.188 | 2.188 | 2.188 | 1 |
| recording | stop_delay p50 | ms | -6.893 | -6.893 | -6.893 | 1 |
| recording | stop_request max | ms | 10.294 | 10.294 | 10.294 | 1 |
| recording | stop_request p50 | ms | 0.376 | 0.376 | 0.376 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 94 | 94 | 94 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 264.473 | 264.473 | 264.473 | 1 |
| records_list (after stop) | latency p50 | ms | 132.875 | 132.875 | 132.875 | 1 |
| records_list (after stop) | latency p95 | ms | 208.208 | 208.208 | 208.208 | 1 |
| records_list (after stop) | latency p99 | ms | 264.473 | 264.473 | 264.473 | 1 |
| records_list (before recording) | latency max | ms | 168.861 | 168.861 | 168.861 | 1 |
| records_list (before recording) | latency p50 | ms | 121.494 | 121.494 | 121.494 | 1 |
| records_list (before recording) | latency p95 | ms | 129.557 | 129.557 | 129.557 | 1 |
| records_list (before recording) | latency p99 | ms | 168.861 | 168.861 | 168.861 | 1 |
| records_list (recording) | latency max | ms | 213.648 | 213.648 | 213.648 | 1 |
| records_list (recording) | latency p50 | ms | 122.241 | 122.241 | 122.241 | 1 |
| records_list (recording) | latency p95 | ms | 132.52 | 132.52 | 132.52 | 1 |
| records_list (recording) | latency p99 | ms | 170.922 | 170.922 | 170.922 | 1 |
| whole_run | cgroup_peak | bytes | 1027248128 | 1027248128 | 1027248128 | 1 |
| whole_run | cpu_ms | ms | 161490 | 161490 | 161490 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 425357312 | 425357312 | 425357312 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
