# B-delete (x86_64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:43:44+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 144.939 | 144.939 | 144.939 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.931 | 2.931 | 2.931 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 8.305 | 8.305 | 8.305 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 144.939 | 144.939 | 144.939 | 1 |
| programs_by_service (before recording) | latency max | ms | 8.007 | 8.007 | 8.007 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.233 | 1.233 | 1.233 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.661 | 1.661 | 1.661 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.657 | 3.657 | 3.657 | 1 |
| programs_by_service (recording) | latency max | ms | 8.469 | 8.469 | 8.469 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.417 | 1.417 | 1.417 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.001 | 2.001 | 2.001 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.39 | 3.39 | 3.39 | 1 |
| record_by_id (after stop) | latency max | ms | 8.471 | 8.471 | 8.471 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.95 | 5.95 | 5.95 | 1 |
| record_by_id (after stop) | latency p95 | ms | 8.206 | 8.206 | 8.206 | 1 |
| record_by_id (after stop) | latency p99 | ms | 8.471 | 8.471 | 8.471 | 1 |
| record_by_id (before recording) | latency max | ms | 7.229 | 7.229 | 7.229 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.851 | 2.851 | 2.851 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.159 | 4.159 | 4.159 | 1 |
| record_by_id (before recording) | latency p99 | ms | 5.928 | 5.928 | 5.928 | 1 |
| record_by_id (recording) | latency max | ms | 47.059 | 47.059 | 47.059 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.157 | 3.157 | 3.157 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.382 | 4.382 | 4.382 | 1 |
| record_by_id (recording) | latency p99 | ms | 8.001 | 8.001 | 8.001 | 1 |
| record_delete (recording) | latency max | ms | 108.162 | 108.162 | 108.162 | 1 |
| record_delete (recording) | latency p50 | ms | 10.414 | 10.414 | 10.414 | 1 |
| record_delete (recording) | latency p95 | ms | 58.039 | 58.039 | 58.039 | 1 |
| record_delete (recording) | latency p99 | ms | 108.162 | 108.162 | 108.162 | 1 |
| recording | cgroup_current max | bytes | 1012854784 | 1012854784 | 1012854784 | 1 |
| recording | cgroup_current p50 | bytes | 977166336 | 977166336 | 977166336 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639324 | 639324 | 639324 | 1 |
| recording | packets p50 | packets | 638365.5 | 638365.5 | 638365.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 82.239 | 82.239 | 82.239 | 1 |
| recording | start_delay p50 | ms | 26.23 | 26.23 | 26.23 | 1 |
| recording | start_request max | ms | 108.544 | 108.544 | 108.544 | 1 |
| recording | start_request p50 | ms | 3.911 | 3.911 | 3.911 | 1 |
| recording | stop_delay max | ms | 41.961 | 41.961 | 41.961 | 1 |
| recording | stop_delay p50 | ms | -4.278 | -4.278 | -4.278 | 1 |
| recording | stop_request max | ms | 47.077 | 47.077 | 47.077 | 1 |
| recording | stop_request p50 | ms | 0.921 | 0.921 | 0.921 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 173.278 | 173.278 | 173.278 | 1 |
| records_list (after stop) | latency p50 | ms | 98.321 | 98.321 | 98.321 | 1 |
| records_list (after stop) | latency p95 | ms | 110.497 | 110.497 | 110.497 | 1 |
| records_list (after stop) | latency p99 | ms | 173.278 | 173.278 | 173.278 | 1 |
| records_list (before recording) | latency max | ms | 115.163 | 115.163 | 115.163 | 1 |
| records_list (before recording) | latency p50 | ms | 83.46 | 83.46 | 83.46 | 1 |
| records_list (before recording) | latency p95 | ms | 89.309 | 89.309 | 89.309 | 1 |
| records_list (before recording) | latency p99 | ms | 106.97 | 106.97 | 106.97 | 1 |
| records_list (recording) | latency max | ms | 146.1 | 146.1 | 146.1 | 1 |
| records_list (recording) | latency p50 | ms | 85.266 | 85.266 | 85.266 | 1 |
| records_list (recording) | latency p95 | ms | 93.049 | 93.049 | 93.049 | 1 |
| records_list (recording) | latency p99 | ms | 120.954 | 120.954 | 120.954 | 1 |
| schedule_add (after stop) | latency max | ms | 136.765 | 136.765 | 136.765 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.171 | 6.171 | 6.171 | 1 |
| schedule_add (after stop) | latency p95 | ms | 121.054 | 121.054 | 121.054 | 1 |
| schedule_add (after stop) | latency p99 | ms | 136.765 | 136.765 | 136.765 | 1 |
| schedule_add (before recording) | latency max | ms | 131.842 | 131.842 | 131.842 | 1 |
| schedule_add (before recording) | latency p50 | ms | 9.243 | 9.243 | 9.243 | 1 |
| schedule_add (before recording) | latency p95 | ms | 11.819 | 11.819 | 11.819 | 1 |
| schedule_add (before recording) | latency p99 | ms | 109.254 | 109.254 | 109.254 | 1 |
| schedule_add (recording) | latency max | ms | 168.96 | 168.96 | 168.96 | 1 |
| schedule_add (recording) | latency p50 | ms | 10.762 | 10.762 | 10.762 | 1 |
| schedule_add (recording) | latency p95 | ms | 15.116 | 15.116 | 15.116 | 1 |
| schedule_add (recording) | latency p99 | ms | 129.174 | 129.174 | 129.174 | 1 |
| whole_run | cgroup_peak | bytes | 1026469888 | 1026469888 | 1026469888 | 1 |
| whole_run | cpu_ms | ms | 132430 | 132430 | 132430 | 1 |
| whole_run | database_file_updates | count | 1325 | 1325 | 1325 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 520667136 | 520667136 | 520667136 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
