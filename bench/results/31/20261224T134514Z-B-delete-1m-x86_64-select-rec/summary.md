# B-delete-1m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:45:14+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 132.26 | 132.26 | 132.26 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.695 | 4.695 | 4.695 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 110.896 | 110.896 | 110.896 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 132.26 | 132.26 | 132.26 | 1 |
| programs_by_service (before recording) | latency max | ms | 7.482 | 7.482 | 7.482 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.179 | 1.179 | 1.179 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.572 | 1.572 | 1.572 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.75 | 2.75 | 2.75 | 1 |
| programs_by_service (recording) | latency max | ms | 9.001 | 9.001 | 9.001 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.423 | 1.423 | 1.423 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.11 | 2.11 | 2.11 | 1 |
| programs_by_service (recording) | latency p99 | ms | 5.171 | 5.171 | 5.171 | 1 |
| record_by_id (after stop) | latency max | ms | 34.825 | 34.825 | 34.825 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.927 | 5.927 | 5.927 | 1 |
| record_by_id (after stop) | latency p95 | ms | 8.226 | 8.226 | 8.226 | 1 |
| record_by_id (after stop) | latency p99 | ms | 34.825 | 34.825 | 34.825 | 1 |
| record_by_id (before recording) | latency max | ms | 27.64 | 27.64 | 27.64 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.195 | 3.195 | 3.195 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.21 | 4.21 | 4.21 | 1 |
| record_by_id (before recording) | latency p99 | ms | 6.7 | 6.7 | 6.7 | 1 |
| record_by_id (recording) | latency max | ms | 56.024 | 56.024 | 56.024 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.081 | 3.081 | 3.081 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.393 | 4.393 | 4.393 | 1 |
| record_by_id (recording) | latency p99 | ms | 9.181 | 9.181 | 9.181 | 1 |
| record_delete (recording) | latency max | ms | 115.423 | 115.423 | 115.423 | 1 |
| record_delete (recording) | latency p50 | ms | 9.466 | 9.466 | 9.466 | 1 |
| record_delete (recording) | latency p95 | ms | 56.442 | 56.442 | 56.442 | 1 |
| record_delete (recording) | latency p99 | ms | 115.423 | 115.423 | 115.423 | 1 |
| recording | cgroup_current max | bytes | 959131648 | 959131648 | 959131648 | 1 |
| recording | cgroup_current p50 | bytes | 926412800 | 926412800 | 926412800 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639847 | 639847 | 639847 | 1 |
| recording | packets p50 | packets | 638714 | 638714 | 638714 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 34.716 | 34.716 | 34.716 | 1 |
| recording | start_delay p50 | ms | 25.729 | 25.729 | 25.729 | 1 |
| recording | start_request max | ms | 115.391 | 115.391 | 115.391 | 1 |
| recording | start_request p50 | ms | 5.493 | 5.493 | 5.493 | 1 |
| recording | stop_delay max | ms | 12.932 | 12.932 | 12.932 | 1 |
| recording | stop_delay p50 | ms | -4.616 | -4.616 | -4.616 | 1 |
| recording | stop_request max | ms | 14.163 | 14.163 | 14.163 | 1 |
| recording | stop_request p50 | ms | 0.935 | 0.935 | 0.935 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 214.967 | 214.967 | 214.967 | 1 |
| records_list (after stop) | latency p50 | ms | 97.72 | 97.72 | 97.72 | 1 |
| records_list (after stop) | latency p95 | ms | 162.831 | 162.831 | 162.831 | 1 |
| records_list (after stop) | latency p99 | ms | 214.967 | 214.967 | 214.967 | 1 |
| records_list (before recording) | latency max | ms | 197.912 | 197.912 | 197.912 | 1 |
| records_list (before recording) | latency p50 | ms | 85.84 | 85.84 | 85.84 | 1 |
| records_list (before recording) | latency p95 | ms | 92.765 | 92.765 | 92.765 | 1 |
| records_list (before recording) | latency p99 | ms | 117.321 | 117.321 | 117.321 | 1 |
| records_list (recording) | latency max | ms | 130.465 | 130.465 | 130.465 | 1 |
| records_list (recording) | latency p50 | ms | 84.977 | 84.977 | 84.977 | 1 |
| records_list (recording) | latency p95 | ms | 92.281 | 92.281 | 92.281 | 1 |
| records_list (recording) | latency p99 | ms | 113.521 | 113.521 | 113.521 | 1 |
| schedule_add (after stop) | latency max | ms | 114.283 | 114.283 | 114.283 | 1 |
| schedule_add (after stop) | latency p50 | ms | 7.008 | 7.008 | 7.008 | 1 |
| schedule_add (after stop) | latency p95 | ms | 76.107 | 76.107 | 76.107 | 1 |
| schedule_add (after stop) | latency p99 | ms | 114.283 | 114.283 | 114.283 | 1 |
| schedule_add (before recording) | latency max | ms | 146.427 | 146.427 | 146.427 | 1 |
| schedule_add (before recording) | latency p50 | ms | 12.928 | 12.928 | 12.928 | 1 |
| schedule_add (before recording) | latency p95 | ms | 16.616 | 16.616 | 16.616 | 1 |
| schedule_add (before recording) | latency p99 | ms | 130.243 | 130.243 | 130.243 | 1 |
| schedule_add (recording) | latency max | ms | 154.643 | 154.643 | 154.643 | 1 |
| schedule_add (recording) | latency p50 | ms | 13.032 | 13.032 | 13.032 | 1 |
| schedule_add (recording) | latency p95 | ms | 16.471 | 16.471 | 16.471 | 1 |
| schedule_add (recording) | latency p99 | ms | 126.093 | 126.093 | 126.093 | 1 |
| whole_run | cgroup_peak | bytes | 1020055552 | 1020055552 | 1020055552 | 1 |
| whole_run | cpu_ms | ms | 131320 | 131320 | 131320 | 1 |
| whole_run | database_file_updates | count | 1324 | 1324 | 1324 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 469250048 | 469250048 | 469250048 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
