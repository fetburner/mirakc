# B-delete-1m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:57:37+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 7.287 | 7.287 | 7.287 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.451 | 2.451 | 2.451 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.59 | 4.59 | 4.59 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 7.287 | 7.287 | 7.287 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.229 | 2.229 | 2.229 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.878 | 0.878 | 0.878 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.42 | 1.42 | 1.42 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.847 | 1.847 | 1.847 | 1 |
| programs_by_service (recording) | latency max | ms | 5.93 | 5.93 | 5.93 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.099 | 1.099 | 1.099 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.437 | 1.437 | 1.437 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.677 | 1.677 | 1.677 | 1 |
| record_by_id (after stop) | latency max | ms | 98.502 | 98.502 | 98.502 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.196 | 3.196 | 3.196 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.125 | 7.125 | 7.125 | 1 |
| record_by_id (after stop) | latency p99 | ms | 98.502 | 98.502 | 98.502 | 1 |
| record_by_id (before recording) | latency max | ms | 91.568 | 91.568 | 91.568 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.808 | 1.808 | 1.808 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.721 | 3.721 | 3.721 | 1 |
| record_by_id (before recording) | latency p99 | ms | 19.707 | 19.707 | 19.707 | 1 |
| record_by_id (recording) | latency max | ms | 248.781 | 248.781 | 248.781 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.928 | 1.928 | 1.928 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.679 | 3.679 | 3.679 | 1 |
| record_by_id (recording) | latency p99 | ms | 61.459 | 61.459 | 61.459 | 1 |
| record_delete (recording) | latency max | ms | 171.012 | 171.012 | 171.012 | 1 |
| record_delete (recording) | latency p50 | ms | 4.893 | 4.893 | 4.893 | 1 |
| record_delete (recording) | latency p95 | ms | 63.217 | 63.217 | 63.217 | 1 |
| record_delete (recording) | latency p99 | ms | 171.012 | 171.012 | 171.012 | 1 |
| recording | cgroup_current max | bytes | 847519744 | 847519744 | 847519744 | 1 |
| recording | cgroup_current p50 | bytes | 822317056 | 822317056 | 822317056 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 638627 | 638627 | 638627 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 105.618 | 105.618 | 105.618 | 1 |
| recording | start_delay p50 | ms | 16.876 | 16.876 | 16.876 | 1 |
| recording | start_request max | ms | 93.975 | 93.975 | 93.975 | 1 |
| recording | start_request p50 | ms | 5.089 | 5.089 | 5.089 | 1 |
| recording | stop_delay max | ms | 40.031 | 40.031 | 40.031 | 1 |
| recording | stop_delay p50 | ms | -2.674 | -2.674 | -2.674 | 1 |
| recording | stop_request max | ms | 46.736 | 46.736 | 46.736 | 1 |
| recording | stop_request p50 | ms | 0.323 | 0.323 | 0.323 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 122 | 122 | 122 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 175.054 | 175.054 | 175.054 | 1 |
| records_list (after stop) | latency p50 | ms | 88.321 | 88.321 | 88.321 | 1 |
| records_list (after stop) | latency p95 | ms | 106.939 | 106.939 | 106.939 | 1 |
| records_list (after stop) | latency p99 | ms | 175.054 | 175.054 | 175.054 | 1 |
| records_list (before recording) | latency max | ms | 150.682 | 150.682 | 150.682 | 1 |
| records_list (before recording) | latency p50 | ms | 82.029 | 82.029 | 82.029 | 1 |
| records_list (before recording) | latency p95 | ms | 85.133 | 85.133 | 85.133 | 1 |
| records_list (before recording) | latency p99 | ms | 149.746 | 149.746 | 149.746 | 1 |
| records_list (recording) | latency max | ms | 203.526 | 203.526 | 203.526 | 1 |
| records_list (recording) | latency p50 | ms | 82.319 | 82.319 | 82.319 | 1 |
| records_list (recording) | latency p95 | ms | 85.693 | 85.693 | 85.693 | 1 |
| records_list (recording) | latency p99 | ms | 144.705 | 144.705 | 144.705 | 1 |
| schedule_add (after stop) | latency max | ms | 186.611 | 186.611 | 186.611 | 1 |
| schedule_add (after stop) | latency p50 | ms | 12.082 | 12.082 | 12.082 | 1 |
| schedule_add (after stop) | latency p95 | ms | 35.036 | 35.036 | 35.036 | 1 |
| schedule_add (after stop) | latency p99 | ms | 186.611 | 186.611 | 186.611 | 1 |
| schedule_add (before recording) | latency max | ms | 100.907 | 100.907 | 100.907 | 1 |
| schedule_add (before recording) | latency p50 | ms | 10.69 | 10.69 | 10.69 | 1 |
| schedule_add (before recording) | latency p95 | ms | 14.063 | 14.063 | 14.063 | 1 |
| schedule_add (before recording) | latency p99 | ms | 89.269 | 89.269 | 89.269 | 1 |
| schedule_add (recording) | latency max | ms | 248.377 | 248.377 | 248.377 | 1 |
| schedule_add (recording) | latency p50 | ms | 10.722 | 10.722 | 10.722 | 1 |
| schedule_add (recording) | latency p95 | ms | 14.135 | 14.135 | 14.135 | 1 |
| schedule_add (recording) | latency p99 | ms | 71.664 | 71.664 | 71.664 | 1 |
| whole_run | cgroup_peak | bytes | 891285504 | 891285504 | 891285504 | 1 |
| whole_run | cpu_ms | ms | 125200 | 125200 | 125200 | 1 |
| whole_run | database_file_updates | count | 1418 | 1418 | 1418 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 331182080 | 331182080 | 331182080 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
