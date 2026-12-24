# B-wal-16m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:22:23+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 110.702 | 110.702 | 110.702 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.396 | 3.396 | 3.396 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.358 | 7.358 | 7.358 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 110.702 | 110.702 | 110.702 | 1 |
| programs_by_service (before recording) | latency max | ms | 8.046 | 8.046 | 8.046 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.215 | 1.215 | 1.215 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.636 | 2.636 | 2.636 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 7.6 | 7.6 | 7.6 | 1 |
| programs_by_service (recording) | latency max | ms | 7.177 | 7.177 | 7.177 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.375 | 1.375 | 1.375 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.943 | 1.943 | 1.943 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.191 | 3.191 | 3.191 | 1 |
| record_by_id (after stop) | latency max | ms | 50.966 | 50.966 | 50.966 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.65 | 5.65 | 5.65 | 1 |
| record_by_id (after stop) | latency p95 | ms | 9.151 | 9.151 | 9.151 | 1 |
| record_by_id (after stop) | latency p99 | ms | 50.966 | 50.966 | 50.966 | 1 |
| record_by_id (before recording) | latency max | ms | 27.068 | 27.068 | 27.068 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.974 | 2.974 | 2.974 | 1 |
| record_by_id (before recording) | latency p95 | ms | 9.866 | 9.866 | 9.866 | 1 |
| record_by_id (before recording) | latency p99 | ms | 12.349 | 12.349 | 12.349 | 1 |
| record_by_id (recording) | latency max | ms | 62.44 | 62.44 | 62.44 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.023 | 3.023 | 3.023 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.284 | 4.284 | 4.284 | 1 |
| record_by_id (recording) | latency p99 | ms | 8.987 | 8.987 | 8.987 | 1 |
| record_delete (recording) | latency max | ms | 116.912 | 116.912 | 116.912 | 1 |
| record_delete (recording) | latency p50 | ms | 9.257 | 9.257 | 9.257 | 1 |
| record_delete (recording) | latency p95 | ms | 55.078 | 55.078 | 55.078 | 1 |
| record_delete (recording) | latency p99 | ms | 116.912 | 116.912 | 116.912 | 1 |
| recording | cgroup_current max | bytes | 1009033216 | 1009033216 | 1009033216 | 1 |
| recording | cgroup_current p50 | bytes | 945037312 | 945037312 | 945037312 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639498 | 639498 | 639498 | 1 |
| recording | packets p50 | packets | 638104 | 638104 | 638104 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 38.186 | 38.186 | 38.186 | 1 |
| recording | start_delay p50 | ms | 25.716 | 25.716 | 25.716 | 1 |
| recording | start_request max | ms | 124.882 | 124.882 | 124.882 | 1 |
| recording | start_request p50 | ms | 6.162 | 6.162 | 6.162 | 1 |
| recording | stop_delay max | ms | -1.469 | -1.469 | -1.469 | 1 |
| recording | stop_delay p50 | ms | -6.485 | -6.485 | -6.485 | 1 |
| recording | stop_request max | ms | 2.238 | 2.238 | 2.238 | 1 |
| recording | stop_request p50 | ms | 0.529 | 0.529 | 0.529 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 211.703 | 211.703 | 211.703 | 1 |
| records_list (after stop) | latency p50 | ms | 97.977 | 97.977 | 97.977 | 1 |
| records_list (after stop) | latency p95 | ms | 185.894 | 185.894 | 185.894 | 1 |
| records_list (after stop) | latency p99 | ms | 211.703 | 211.703 | 211.703 | 1 |
| records_list (before recording) | latency max | ms | 191.259 | 191.259 | 191.259 | 1 |
| records_list (before recording) | latency p50 | ms | 84.566 | 84.566 | 84.566 | 1 |
| records_list (before recording) | latency p95 | ms | 97.392 | 97.392 | 97.392 | 1 |
| records_list (before recording) | latency p99 | ms | 108.744 | 108.744 | 108.744 | 1 |
| records_list (recording) | latency max | ms | 143.838 | 143.838 | 143.838 | 1 |
| records_list (recording) | latency p50 | ms | 85.26 | 85.26 | 85.26 | 1 |
| records_list (recording) | latency p95 | ms | 94.861 | 94.861 | 94.861 | 1 |
| records_list (recording) | latency p99 | ms | 122.53 | 122.53 | 122.53 | 1 |
| schedule_add (after stop) | latency max | ms | 183.324 | 183.324 | 183.324 | 1 |
| schedule_add (after stop) | latency p50 | ms | 8.064 | 8.064 | 8.064 | 1 |
| schedule_add (after stop) | latency p95 | ms | 141.515 | 141.515 | 141.515 | 1 |
| schedule_add (after stop) | latency p99 | ms | 183.324 | 183.324 | 183.324 | 1 |
| schedule_add (before recording) | latency max | ms | 105.821 | 105.821 | 105.821 | 1 |
| schedule_add (before recording) | latency p50 | ms | 10.826 | 10.826 | 10.826 | 1 |
| schedule_add (before recording) | latency p95 | ms | 17.449 | 17.449 | 17.449 | 1 |
| schedule_add (before recording) | latency p99 | ms | 102.893 | 102.893 | 102.893 | 1 |
| schedule_add (recording) | latency max | ms | 210.811 | 210.811 | 210.811 | 1 |
| schedule_add (recording) | latency p50 | ms | 11.368 | 11.368 | 11.368 | 1 |
| schedule_add (recording) | latency p95 | ms | 14.574 | 14.574 | 14.574 | 1 |
| schedule_add (recording) | latency p99 | ms | 117.031 | 117.031 | 117.031 | 1 |
| whole_run | cgroup_peak | bytes | 1038032896 | 1038032896 | 1038032896 | 1 |
| whole_run | cpu_ms | ms | 131800 | 131800 | 131800 | 1 |
| whole_run | database_file_updates | count | 24 | 24 | 24 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 510824448 | 510824448 | 510824448 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
