# B-wal-4m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:09:51+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.568 | 4.568 | 4.568 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.314 | 2.314 | 2.314 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.395 | 4.395 | 4.395 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.568 | 4.568 | 4.568 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.501 | 1.501 | 1.501 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.917 | 0.917 | 0.917 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.3 | 1.3 | 1.3 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.476 | 1.476 | 1.476 | 1 |
| programs_by_service (recording) | latency max | ms | 2.805 | 2.805 | 2.805 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.099 | 1.099 | 1.099 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.436 | 1.436 | 1.436 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.819 | 1.819 | 1.819 | 1 |
| record_by_id (after stop) | latency max | ms | 29.075 | 29.075 | 29.075 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.536 | 4.536 | 4.536 | 1 |
| record_by_id (after stop) | latency p95 | ms | 13.368 | 13.368 | 13.368 | 1 |
| record_by_id (after stop) | latency p99 | ms | 29.075 | 29.075 | 29.075 | 1 |
| record_by_id (before recording) | latency max | ms | 75.438 | 75.438 | 75.438 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.695 | 1.695 | 1.695 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.551 | 2.551 | 2.551 | 1 |
| record_by_id (before recording) | latency p99 | ms | 16.892 | 16.892 | 16.892 | 1 |
| record_by_id (recording) | latency max | ms | 201.28 | 201.28 | 201.28 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.731 | 1.731 | 1.731 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.635 | 2.635 | 2.635 | 1 |
| record_by_id (recording) | latency p99 | ms | 32.522 | 32.522 | 32.522 | 1 |
| record_delete (recording) | latency max | ms | 239.823 | 239.823 | 239.823 | 1 |
| record_delete (recording) | latency p50 | ms | 2.54 | 2.54 | 2.54 | 1 |
| record_delete (recording) | latency p95 | ms | 127.593 | 127.593 | 127.593 | 1 |
| record_delete (recording) | latency p99 | ms | 239.823 | 239.823 | 239.823 | 1 |
| recording | cgroup_current max | bytes | 839872512 | 839872512 | 839872512 | 1 |
| recording | cgroup_current p50 | bytes | 827551744 | 827551744 | 827551744 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640718 | 640718 | 640718 | 1 |
| recording | packets p50 | packets | 638714 | 638714 | 638714 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 324.262 | 324.262 | 324.262 | 1 |
| recording | start_delay p50 | ms | 17.282 | 17.282 | 17.282 | 1 |
| recording | start_request max | ms | 339.707 | 339.707 | 339.707 | 1 |
| recording | start_request p50 | ms | 6.006 | 6.006 | 6.006 | 1 |
| recording | stop_delay max | ms | 8.142 | 8.142 | 8.142 | 1 |
| recording | stop_delay p50 | ms | -5.886 | -5.886 | -5.886 | 1 |
| recording | stop_request max | ms | 20.043 | 20.043 | 20.043 | 1 |
| recording | stop_request p50 | ms | 0.599 | 0.599 | 0.599 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 142 | 142 | 142 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 171.219 | 171.219 | 171.219 | 1 |
| records_list (after stop) | latency p50 | ms | 87.803 | 87.803 | 87.803 | 1 |
| records_list (after stop) | latency p95 | ms | 167.587 | 167.587 | 167.587 | 1 |
| records_list (after stop) | latency p99 | ms | 171.219 | 171.219 | 171.219 | 1 |
| records_list (before recording) | latency max | ms | 147.247 | 147.247 | 147.247 | 1 |
| records_list (before recording) | latency p50 | ms | 80.788 | 80.788 | 80.788 | 1 |
| records_list (before recording) | latency p95 | ms | 83.979 | 83.979 | 83.979 | 1 |
| records_list (before recording) | latency p99 | ms | 107.603 | 107.603 | 107.603 | 1 |
| records_list (recording) | latency max | ms | 301.135 | 301.135 | 301.135 | 1 |
| records_list (recording) | latency p50 | ms | 81.293 | 81.293 | 81.293 | 1 |
| records_list (recording) | latency p95 | ms | 84.196 | 84.196 | 84.196 | 1 |
| records_list (recording) | latency p99 | ms | 119.234 | 119.234 | 119.234 | 1 |
| schedule_add (after stop) | latency max | ms | 109.609 | 109.609 | 109.609 | 1 |
| schedule_add (after stop) | latency p50 | ms | 7.205 | 7.205 | 7.205 | 1 |
| schedule_add (after stop) | latency p95 | ms | 43.497 | 43.497 | 43.497 | 1 |
| schedule_add (after stop) | latency p99 | ms | 109.609 | 109.609 | 109.609 | 1 |
| schedule_add (before recording) | latency max | ms | 76.025 | 76.025 | 76.025 | 1 |
| schedule_add (before recording) | latency p50 | ms | 9.194 | 9.194 | 9.194 | 1 |
| schedule_add (before recording) | latency p95 | ms | 10.466 | 10.466 | 10.466 | 1 |
| schedule_add (before recording) | latency p99 | ms | 55.522 | 55.522 | 55.522 | 1 |
| schedule_add (recording) | latency max | ms | 177.999 | 177.999 | 177.999 | 1 |
| schedule_add (recording) | latency p50 | ms | 9.569 | 9.569 | 9.569 | 1 |
| schedule_add (recording) | latency p95 | ms | 11.25 | 11.25 | 11.25 | 1 |
| schedule_add (recording) | latency p99 | ms | 51.389 | 51.389 | 51.389 | 1 |
| whole_run | cgroup_peak | bytes | 888291328 | 888291328 | 888291328 | 1 |
| whole_run | cpu_ms | ms | 124540 | 124540 | 124540 | 1 |
| whole_run | database_file_updates | count | 28 | 28 | 28 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 327925760 | 327925760 | 327925760 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
