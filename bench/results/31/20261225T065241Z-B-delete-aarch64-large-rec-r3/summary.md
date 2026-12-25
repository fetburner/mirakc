# B-delete (aarch64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:52:41+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.536 | 10.536 | 10.536 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.33 | 6.33 | 6.33 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.657 | 9.657 | 9.657 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.536 | 10.536 | 10.536 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.297 | 2.297 | 2.297 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.309 | 1.309 | 1.309 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.783 | 1.783 | 1.783 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.297 | 2.297 | 2.297 | 1 |
| programs_by_service (recording) | latency max | ms | 3.017 | 3.017 | 3.017 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.555 | 1.555 | 1.555 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.221 | 2.221 | 2.221 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.549 | 2.549 | 2.549 | 1 |
| record_by_id (after stop) | latency max | ms | 70.081 | 70.081 | 70.081 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.556 | 8.556 | 8.556 | 1 |
| record_by_id (after stop) | latency p95 | ms | 21.289 | 21.289 | 21.289 | 1 |
| record_by_id (after stop) | latency p99 | ms | 70.081 | 70.081 | 70.081 | 1 |
| record_by_id (before recording) | latency max | ms | 17.527 | 17.527 | 17.527 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.612 | 2.612 | 2.612 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.394 | 3.394 | 3.394 | 1 |
| record_by_id (before recording) | latency p99 | ms | 17.527 | 17.527 | 17.527 | 1 |
| record_by_id (recording) | latency max | ms | 122.021 | 122.021 | 122.021 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.698 | 2.698 | 2.698 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.494 | 3.494 | 3.494 | 1 |
| record_by_id (recording) | latency p99 | ms | 35.251 | 35.251 | 35.251 | 1 |
| record_delete (recording) | latency max | ms | 193.332 | 193.332 | 193.332 | 1 |
| record_delete (recording) | latency p50 | ms | 13.213 | 13.213 | 13.213 | 1 |
| record_delete (recording) | latency p95 | ms | 124.174 | 124.174 | 124.174 | 1 |
| record_delete (recording) | latency p99 | ms | 193.332 | 193.332 | 193.332 | 1 |
| recording | cgroup_current max | bytes | 839262208 | 839262208 | 839262208 | 1 |
| recording | cgroup_current p50 | bytes | 808710144 | 808710144 | 808710144 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640718 | 640718 | 640718 | 1 |
| recording | packets p50 | packets | 638540 | 638540 | 638540 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 88.17 | 88.17 | 88.17 | 1 |
| recording | start_delay p50 | ms | 26.877 | 26.877 | 26.877 | 1 |
| recording | start_request max | ms | 146.752 | 146.752 | 146.752 | 1 |
| recording | start_request p50 | ms | 13.3 | 13.3 | 13.3 | 1 |
| recording | stop_delay max | ms | 7.407 | 7.407 | 7.407 | 1 |
| recording | stop_delay p50 | ms | -7.082 | -7.082 | -7.082 | 1 |
| recording | stop_request max | ms | 17.937 | 17.937 | 17.937 | 1 |
| recording | stop_request p50 | ms | 1.244 | 1.244 | 1.244 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 78 | 78 | 78 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 256.035 | 256.035 | 256.035 | 1 |
| records_list (after stop) | latency p50 | ms | 112.315 | 112.315 | 112.315 | 1 |
| records_list (after stop) | latency p95 | ms | 138.627 | 138.627 | 138.627 | 1 |
| records_list (after stop) | latency p99 | ms | 256.035 | 256.035 | 256.035 | 1 |
| records_list (before recording) | latency max | ms | 193.061 | 193.061 | 193.061 | 1 |
| records_list (before recording) | latency p50 | ms | 95.847 | 95.847 | 95.847 | 1 |
| records_list (before recording) | latency p95 | ms | 102.856 | 102.856 | 102.856 | 1 |
| records_list (before recording) | latency p99 | ms | 193.061 | 193.061 | 193.061 | 1 |
| records_list (recording) | latency max | ms | 650.928 | 650.928 | 650.928 | 1 |
| records_list (recording) | latency p50 | ms | 97.05 | 97.05 | 97.05 | 1 |
| records_list (recording) | latency p95 | ms | 101.435 | 101.435 | 101.435 | 1 |
| records_list (recording) | latency p99 | ms | 121.053 | 121.053 | 121.053 | 1 |
| whole_run | cgroup_peak | bytes | 893882368 | 893882368 | 893882368 | 1 |
| whole_run | cpu_ms | ms | 133520 | 133520 | 133520 | 1 |
| whole_run | database_file_updates | count | 239 | 239 | 239 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 329633792 | 329633792 | 329633792 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
