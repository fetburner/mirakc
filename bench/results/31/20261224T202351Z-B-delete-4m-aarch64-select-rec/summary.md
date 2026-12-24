# B-delete-4m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:23:51+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 14.609 | 14.609 | 14.609 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.606 | 6.606 | 6.606 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.454 | 11.454 | 11.454 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 14.609 | 14.609 | 14.609 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.775 | 2.775 | 2.775 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.472 | 1.472 | 1.472 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.417 | 2.417 | 2.417 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.775 | 2.775 | 2.775 | 1 |
| programs_by_service (recording) | latency max | ms | 119.505 | 119.505 | 119.505 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.749 | 1.749 | 1.749 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.688 | 2.688 | 2.688 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.304 | 3.304 | 3.304 | 1 |
| record_by_id (after stop) | latency max | ms | 361.206 | 361.206 | 361.206 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.254 | 8.254 | 8.254 | 1 |
| record_by_id (after stop) | latency p95 | ms | 13.855 | 13.855 | 13.855 | 1 |
| record_by_id (after stop) | latency p99 | ms | 361.206 | 361.206 | 361.206 | 1 |
| record_by_id (before recording) | latency max | ms | 10.406 | 10.406 | 10.406 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.267 | 3.267 | 3.267 | 1 |
| record_by_id (before recording) | latency p95 | ms | 7.554 | 7.554 | 7.554 | 1 |
| record_by_id (before recording) | latency p99 | ms | 10.406 | 10.406 | 10.406 | 1 |
| record_by_id (recording) | latency max | ms | 646.355 | 646.355 | 646.355 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.178 | 3.178 | 3.178 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.855 | 5.855 | 5.855 | 1 |
| record_by_id (recording) | latency p99 | ms | 92.921 | 92.921 | 92.921 | 1 |
| record_delete (recording) | latency max | ms | 451.145 | 451.145 | 451.145 | 1 |
| record_delete (recording) | latency p50 | ms | 13.055 | 13.055 | 13.055 | 1 |
| record_delete (recording) | latency p95 | ms | 134.797 | 134.797 | 134.797 | 1 |
| record_delete (recording) | latency p99 | ms | 451.145 | 451.145 | 451.145 | 1 |
| recording | cgroup_current max | bytes | 803557376 | 803557376 | 803557376 | 1 |
| recording | cgroup_current p50 | bytes | 801697792 | 801697792 | 801697792 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640718 | 640718 | 640718 | 1 |
| recording | packets p50 | packets | 639324 | 639324 | 639324 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 473.639 | 473.639 | 473.639 | 1 |
| recording | start_delay p50 | ms | 27.322 | 27.322 | 27.322 | 1 |
| recording | start_request max | ms | 454.737 | 454.737 | 454.737 | 1 |
| recording | start_request p50 | ms | 7.749 | 7.749 | 7.749 | 1 |
| recording | stop_delay max | ms | 116.143 | 116.143 | 116.143 | 1 |
| recording | stop_delay p50 | ms | -3.524 | -3.524 | -3.524 | 1 |
| recording | stop_request max | ms | 126.224 | 126.224 | 126.224 | 1 |
| recording | stop_request p50 | ms | 2.098 | 2.098 | 2.098 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 484.567 | 484.567 | 484.567 | 1 |
| records_list (after stop) | latency p50 | ms | 113.953 | 113.953 | 113.953 | 1 |
| records_list (after stop) | latency p95 | ms | 228.55 | 228.55 | 228.55 | 1 |
| records_list (after stop) | latency p99 | ms | 484.567 | 484.567 | 484.567 | 1 |
| records_list (before recording) | latency max | ms | 217.749 | 217.749 | 217.749 | 1 |
| records_list (before recording) | latency p50 | ms | 95.522 | 95.522 | 95.522 | 1 |
| records_list (before recording) | latency p95 | ms | 100.136 | 100.136 | 100.136 | 1 |
| records_list (before recording) | latency p99 | ms | 217.749 | 217.749 | 217.749 | 1 |
| records_list (recording) | latency max | ms | 735.035 | 735.035 | 735.035 | 1 |
| records_list (recording) | latency p50 | ms | 94.961 | 94.961 | 94.961 | 1 |
| records_list (recording) | latency p95 | ms | 99.77 | 99.77 | 99.77 | 1 |
| records_list (recording) | latency p99 | ms | 116.135 | 116.135 | 116.135 | 1 |
| schedule_add (after stop) | latency max | ms | 494.01 | 494.01 | 494.01 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.731 | 6.731 | 6.731 | 1 |
| schedule_add (after stop) | latency p95 | ms | 140.627 | 140.627 | 140.627 | 1 |
| schedule_add (after stop) | latency p99 | ms | 494.01 | 494.01 | 494.01 | 1 |
| schedule_add (before recording) | latency max | ms | 172.457 | 172.457 | 172.457 | 1 |
| schedule_add (before recording) | latency p50 | ms | 15.282 | 15.282 | 15.282 | 1 |
| schedule_add (before recording) | latency p95 | ms | 125.952 | 125.952 | 125.952 | 1 |
| schedule_add (before recording) | latency p99 | ms | 172.457 | 172.457 | 172.457 | 1 |
| schedule_add (recording) | latency max | ms | 774.708 | 774.708 | 774.708 | 1 |
| schedule_add (recording) | latency p50 | ms | 16.289 | 16.289 | 16.289 | 1 |
| schedule_add (recording) | latency p95 | ms | 129.764 | 129.764 | 129.764 | 1 |
| schedule_add (recording) | latency p99 | ms | 140.368 | 140.368 | 140.368 | 1 |
| whole_run | cgroup_peak | bytes | 856346624 | 856346624 | 856346624 | 1 |
| whole_run | cpu_ms | ms | 133670 | 133670 | 133670 | 1 |
| whole_run | database_file_updates | count | 1250 | 1250 | 1250 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 312029184 | 312029184 | 312029184 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
