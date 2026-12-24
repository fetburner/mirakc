# B-delete-16m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:51:30+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 180.153 | 180.153 | 180.153 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.288 | 3.288 | 3.288 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.294 | 11.294 | 11.294 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 180.153 | 180.153 | 180.153 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.2 | 2.2 | 2.2 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.114 | 1.114 | 1.114 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.543 | 1.543 | 1.543 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.2 | 2.2 | 2.2 | 1 |
| programs_by_service (recording) | latency max | ms | 3.346 | 3.346 | 3.346 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.389 | 1.389 | 1.389 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.173 | 2.173 | 2.173 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.743 | 2.743 | 2.743 | 1 |
| record_by_id (after stop) | latency max | ms | 294.453 | 294.453 | 294.453 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.387 | 7.387 | 7.387 | 1 |
| record_by_id (after stop) | latency p95 | ms | 247.57 | 247.57 | 247.57 | 1 |
| record_by_id (after stop) | latency p99 | ms | 294.453 | 294.453 | 294.453 | 1 |
| record_by_id (before recording) | latency max | ms | 238.203 | 238.203 | 238.203 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.744 | 2.744 | 2.744 | 1 |
| record_by_id (before recording) | latency p95 | ms | 122.937 | 122.937 | 122.937 | 1 |
| record_by_id (before recording) | latency p99 | ms | 238.203 | 238.203 | 238.203 | 1 |
| record_by_id (recording) | latency max | ms | 1134.398 | 1134.398 | 1134.398 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.83 | 2.83 | 2.83 | 1 |
| record_by_id (recording) | latency p95 | ms | 117.402 | 117.402 | 117.402 | 1 |
| record_by_id (recording) | latency p99 | ms | 236.649 | 236.649 | 236.649 | 1 |
| record_delete (recording) | latency max | ms | 403.162 | 403.162 | 403.162 | 1 |
| record_delete (recording) | latency p50 | ms | 27.309 | 27.309 | 27.309 | 1 |
| record_delete (recording) | latency p95 | ms | 250.358 | 250.358 | 250.358 | 1 |
| record_delete (recording) | latency p99 | ms | 403.162 | 403.162 | 403.162 | 1 |
| recording | cgroup_current max | bytes | 861671424 | 861671424 | 861671424 | 1 |
| recording | cgroup_current p50 | bytes | 822013952 | 822013952 | 822013952 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 645947 | 645947 | 645947 | 1 |
| recording | packets p50 | packets | 640108.5 | 640108.5 | 640108.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 529.995 | 529.995 | 529.995 | 1 |
| recording | start_delay p50 | ms | 37.593 | 37.593 | 37.593 | 1 |
| recording | start_request max | ms | 515.122 | 515.122 | 515.122 | 1 |
| recording | start_request p50 | ms | 66.548 | 66.548 | 66.548 | 1 |
| recording | stop_delay max | ms | 442.313 | 442.313 | 442.313 | 1 |
| recording | stop_delay p50 | ms | -1.679 | -1.679 | -1.679 | 1 |
| recording | stop_request max | ms | 450.797 | 450.797 | 450.797 | 1 |
| recording | stop_request p50 | ms | 0.799 | 0.799 | 0.799 | 1 |
| recording | truncated_bytes max | bytes | 180 | 180 | 180 | 1 |
| recording | truncated_bytes p50 | bytes | 134 | 134 | 134 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 657.77 | 657.77 | 657.77 | 1 |
| records_list (after stop) | latency p50 | ms | 141.372 | 141.372 | 141.372 | 1 |
| records_list (after stop) | latency p95 | ms | 263.225 | 263.225 | 263.225 | 1 |
| records_list (after stop) | latency p99 | ms | 657.77 | 657.77 | 657.77 | 1 |
| records_list (before recording) | latency max | ms | 298.99 | 298.99 | 298.99 | 1 |
| records_list (before recording) | latency p50 | ms | 116.679 | 116.679 | 116.679 | 1 |
| records_list (before recording) | latency p95 | ms | 202.753 | 202.753 | 202.753 | 1 |
| records_list (before recording) | latency p99 | ms | 298.99 | 298.99 | 298.99 | 1 |
| records_list (recording) | latency max | ms | 598.676 | 598.676 | 598.676 | 1 |
| records_list (recording) | latency p50 | ms | 119.855 | 119.855 | 119.855 | 1 |
| records_list (recording) | latency p95 | ms | 214.772 | 214.772 | 214.772 | 1 |
| records_list (recording) | latency p99 | ms | 355.27 | 355.27 | 355.27 | 1 |
| schedule_add (after stop) | latency max | ms | 578.681 | 578.681 | 578.681 | 1 |
| schedule_add (after stop) | latency p50 | ms | 8.366 | 8.366 | 8.366 | 1 |
| schedule_add (after stop) | latency p95 | ms | 296.072 | 296.072 | 296.072 | 1 |
| schedule_add (after stop) | latency p99 | ms | 578.681 | 578.681 | 578.681 | 1 |
| schedule_add (before recording) | latency max | ms | 388.566 | 388.566 | 388.566 | 1 |
| schedule_add (before recording) | latency p50 | ms | 24.055 | 24.055 | 24.055 | 1 |
| schedule_add (before recording) | latency p95 | ms | 236.053 | 236.053 | 236.053 | 1 |
| schedule_add (before recording) | latency p99 | ms | 388.566 | 388.566 | 388.566 | 1 |
| schedule_add (recording) | latency max | ms | 935.228 | 935.228 | 935.228 | 1 |
| schedule_add (recording) | latency p50 | ms | 15.095 | 15.095 | 15.095 | 1 |
| schedule_add (recording) | latency p95 | ms | 214.825 | 214.825 | 214.825 | 1 |
| schedule_add (recording) | latency p99 | ms | 325.6 | 325.6 | 325.6 | 1 |
| whole_run | cgroup_peak | bytes | 896376832 | 896376832 | 896376832 | 1 |
| whole_run | cpu_ms | ms | 138280 | 138280 | 138280 | 1 |
| whole_run | database_file_updates | count | 1593 | 1593 | 1593 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 342192128 | 342192128 | 342192128 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
