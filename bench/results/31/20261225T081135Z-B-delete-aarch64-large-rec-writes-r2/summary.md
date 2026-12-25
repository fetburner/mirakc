# B-delete (aarch64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:11:35+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 98.929 | 98.929 | 98.929 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.206 | 2.206 | 2.206 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.304 | 4.304 | 4.304 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 98.929 | 98.929 | 98.929 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.269 | 2.269 | 2.269 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.851 | 0.851 | 0.851 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.231 | 1.231 | 1.231 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.012 | 2.012 | 2.012 | 1 |
| programs_by_service (recording) | latency max | ms | 4.495 | 4.495 | 4.495 | 1 |
| programs_by_service (recording) | latency p50 | ms | 0.963 | 0.963 | 0.963 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.235 | 1.235 | 1.235 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.586 | 1.586 | 1.586 | 1 |
| record_by_id (after stop) | latency max | ms | 39.215 | 39.215 | 39.215 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.164 | 4.164 | 4.164 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.206 | 7.206 | 7.206 | 1 |
| record_by_id (after stop) | latency p99 | ms | 39.215 | 39.215 | 39.215 | 1 |
| record_by_id (before recording) | latency max | ms | 28.176 | 28.176 | 28.176 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.835 | 1.835 | 1.835 | 1 |
| record_by_id (before recording) | latency p95 | ms | 10.319 | 10.319 | 10.319 | 1 |
| record_by_id (before recording) | latency p99 | ms | 16.646 | 16.646 | 16.646 | 1 |
| record_by_id (recording) | latency max | ms | 111.139 | 111.139 | 111.139 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.908 | 1.908 | 1.908 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.163 | 4.163 | 4.163 | 1 |
| record_by_id (recording) | latency p99 | ms | 41.206 | 41.206 | 41.206 | 1 |
| record_delete (recording) | latency max | ms | 83.485 | 83.485 | 83.485 | 1 |
| record_delete (recording) | latency p50 | ms | 9.584 | 9.584 | 9.584 | 1 |
| record_delete (recording) | latency p95 | ms | 59.272 | 59.272 | 59.272 | 1 |
| record_delete (recording) | latency p99 | ms | 83.485 | 83.485 | 83.485 | 1 |
| recording | cgroup_current max | bytes | 835235840 | 835235840 | 835235840 | 1 |
| recording | cgroup_current p50 | bytes | 828608512 | 828608512 | 828608512 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640021 | 640021 | 640021 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 45.113 | 45.113 | 45.113 | 1 |
| recording | start_delay p50 | ms | 16.335 | 16.335 | 16.335 | 1 |
| recording | start_request max | ms | 90.494 | 90.494 | 90.494 | 1 |
| recording | start_request p50 | ms | 6.303 | 6.303 | 6.303 | 1 |
| recording | stop_delay max | ms | 35.891 | 35.891 | 35.891 | 1 |
| recording | stop_delay p50 | ms | -3.598 | -3.598 | -3.598 | 1 |
| recording | stop_request max | ms | 39.737 | 39.737 | 39.737 | 1 |
| recording | stop_request p50 | ms | 0.228 | 0.228 | 0.228 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 94 | 94 | 94 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 164.231 | 164.231 | 164.231 | 1 |
| records_list (after stop) | latency p50 | ms | 84.503 | 84.503 | 84.503 | 1 |
| records_list (after stop) | latency p95 | ms | 109.133 | 109.133 | 109.133 | 1 |
| records_list (after stop) | latency p99 | ms | 164.231 | 164.231 | 164.231 | 1 |
| records_list (before recording) | latency max | ms | 146.984 | 146.984 | 146.984 | 1 |
| records_list (before recording) | latency p50 | ms | 77.983 | 77.983 | 77.983 | 1 |
| records_list (before recording) | latency p95 | ms | 82.041 | 82.041 | 82.041 | 1 |
| records_list (before recording) | latency p99 | ms | 85.271 | 85.271 | 85.271 | 1 |
| records_list (recording) | latency max | ms | 822.248 | 822.248 | 822.248 | 1 |
| records_list (recording) | latency p50 | ms | 78.347 | 78.347 | 78.347 | 1 |
| records_list (recording) | latency p95 | ms | 80.234 | 80.234 | 80.234 | 1 |
| records_list (recording) | latency p99 | ms | 93.264 | 93.264 | 93.264 | 1 |
| schedule_add (after stop) | latency max | ms | 154.687 | 154.687 | 154.687 | 1 |
| schedule_add (after stop) | latency p50 | ms | 10.233 | 10.233 | 10.233 | 1 |
| schedule_add (after stop) | latency p95 | ms | 92.18 | 92.18 | 92.18 | 1 |
| schedule_add (after stop) | latency p99 | ms | 154.687 | 154.687 | 154.687 | 1 |
| schedule_add (before recording) | latency max | ms | 51.006 | 51.006 | 51.006 | 1 |
| schedule_add (before recording) | latency p50 | ms | 9.473 | 9.473 | 9.473 | 1 |
| schedule_add (before recording) | latency p95 | ms | 14.412 | 14.412 | 14.412 | 1 |
| schedule_add (before recording) | latency p99 | ms | 29.399 | 29.399 | 29.399 | 1 |
| schedule_add (recording) | latency max | ms | 719.919 | 719.919 | 719.919 | 1 |
| schedule_add (recording) | latency p50 | ms | 9.83 | 9.83 | 9.83 | 1 |
| schedule_add (recording) | latency p95 | ms | 11.872 | 11.872 | 11.872 | 1 |
| schedule_add (recording) | latency p99 | ms | 70.814 | 70.814 | 70.814 | 1 |
| whole_run | cgroup_peak | bytes | 894443520 | 894443520 | 894443520 | 1 |
| whole_run | cpu_ms | ms | 121800 | 121800 | 121800 | 1 |
| whole_run | database_file_updates | count | 1446 | 1446 | 1446 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 319459328 | 319459328 | 319459328 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
