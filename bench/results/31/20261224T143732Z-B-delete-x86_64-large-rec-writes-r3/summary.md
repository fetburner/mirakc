# B-delete (x86_64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:37:32+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 89.832 | 89.832 | 89.832 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.032 | 3.032 | 3.032 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.308 | 10.308 | 10.308 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 89.832 | 89.832 | 89.832 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.009 | 4.009 | 4.009 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.247 | 1.247 | 1.247 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.062 | 3.062 | 3.062 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.597 | 3.597 | 3.597 | 1 |
| programs_by_service (recording) | latency max | ms | 4.283 | 4.283 | 4.283 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.396 | 1.396 | 1.396 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.139 | 2.139 | 2.139 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.477 | 3.477 | 3.477 | 1 |
| record_by_id (after stop) | latency max | ms | 10.774 | 10.774 | 10.774 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.634 | 5.634 | 5.634 | 1 |
| record_by_id (after stop) | latency p95 | ms | 8.257 | 8.257 | 8.257 | 1 |
| record_by_id (after stop) | latency p99 | ms | 10.774 | 10.774 | 10.774 | 1 |
| record_by_id (before recording) | latency max | ms | 52.763 | 52.763 | 52.763 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.676 | 2.676 | 2.676 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.197 | 4.197 | 4.197 | 1 |
| record_by_id (before recording) | latency p99 | ms | 12.96 | 12.96 | 12.96 | 1 |
| record_by_id (recording) | latency max | ms | 54.235 | 54.235 | 54.235 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.967 | 2.967 | 2.967 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.332 | 4.332 | 4.332 | 1 |
| record_by_id (recording) | latency p99 | ms | 6.554 | 6.554 | 6.554 | 1 |
| record_delete (recording) | latency max | ms | 60.965 | 60.965 | 60.965 | 1 |
| record_delete (recording) | latency p50 | ms | 9.977 | 9.977 | 9.977 | 1 |
| record_delete (recording) | latency p95 | ms | 58.808 | 58.808 | 58.808 | 1 |
| record_delete (recording) | latency p99 | ms | 60.965 | 60.965 | 60.965 | 1 |
| recording | cgroup_current max | bytes | 1023184896 | 1023184896 | 1023184896 | 1 |
| recording | cgroup_current p50 | bytes | 981917696 | 981917696 | 981917696 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 638801 | 638801 | 638801 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 87.516 | 87.516 | 87.516 | 1 |
| recording | start_delay p50 | ms | 24.919 | 24.919 | 24.919 | 1 |
| recording | start_request max | ms | 63.052 | 63.052 | 63.052 | 1 |
| recording | start_request p50 | ms | 6.394 | 6.394 | 6.394 | 1 |
| recording | stop_delay max | ms | 34.99 | 34.99 | 34.99 | 1 |
| recording | stop_delay p50 | ms | -2.625 | -2.625 | -2.625 | 1 |
| recording | stop_request max | ms | 52.631 | 52.631 | 52.631 | 1 |
| recording | stop_request p50 | ms | 0.824 | 0.824 | 0.824 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 229.267 | 229.267 | 229.267 | 1 |
| records_list (after stop) | latency p50 | ms | 97.22 | 97.22 | 97.22 | 1 |
| records_list (after stop) | latency p95 | ms | 119.364 | 119.364 | 119.364 | 1 |
| records_list (after stop) | latency p99 | ms | 229.267 | 229.267 | 229.267 | 1 |
| records_list (before recording) | latency max | ms | 201.767 | 201.767 | 201.767 | 1 |
| records_list (before recording) | latency p50 | ms | 85.378 | 85.378 | 85.378 | 1 |
| records_list (before recording) | latency p95 | ms | 99.428 | 99.428 | 99.428 | 1 |
| records_list (before recording) | latency p99 | ms | 122.126 | 122.126 | 122.126 | 1 |
| records_list (recording) | latency max | ms | 125.375 | 125.375 | 125.375 | 1 |
| records_list (recording) | latency p50 | ms | 85.206 | 85.206 | 85.206 | 1 |
| records_list (recording) | latency p95 | ms | 92.987 | 92.987 | 92.987 | 1 |
| records_list (recording) | latency p99 | ms | 112.559 | 112.559 | 112.559 | 1 |
| schedule_add (after stop) | latency max | ms | 125.885 | 125.885 | 125.885 | 1 |
| schedule_add (after stop) | latency p50 | ms | 10.251 | 10.251 | 10.251 | 1 |
| schedule_add (after stop) | latency p95 | ms | 105.507 | 105.507 | 105.507 | 1 |
| schedule_add (after stop) | latency p99 | ms | 125.885 | 125.885 | 125.885 | 1 |
| schedule_add (before recording) | latency max | ms | 118.382 | 118.382 | 118.382 | 1 |
| schedule_add (before recording) | latency p50 | ms | 9.786 | 9.786 | 9.786 | 1 |
| schedule_add (before recording) | latency p95 | ms | 13.311 | 13.311 | 13.311 | 1 |
| schedule_add (before recording) | latency p99 | ms | 102.467 | 102.467 | 102.467 | 1 |
| schedule_add (recording) | latency max | ms | 168.929 | 168.929 | 168.929 | 1 |
| schedule_add (recording) | latency p50 | ms | 9.659 | 9.659 | 9.659 | 1 |
| schedule_add (recording) | latency p95 | ms | 13.634 | 13.634 | 13.634 | 1 |
| schedule_add (recording) | latency p99 | ms | 137.188 | 137.188 | 137.188 | 1 |
| whole_run | cgroup_peak | bytes | 1080696832 | 1080696832 | 1080696832 | 1 |
| whole_run | cpu_ms | ms | 130240 | 130240 | 130240 | 1 |
| whole_run | database_file_updates | count | 1329 | 1329 | 1329 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 500256768 | 500256768 | 500256768 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
