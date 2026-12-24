# B-wal (x86_64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:31:40+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 5.835 | 5.835 | 5.835 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.932 | 2.932 | 2.932 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.616 | 5.616 | 5.616 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 5.835 | 5.835 | 5.835 | 1 |
| programs_by_service (before recording) | latency max | ms | 10.763 | 10.763 | 10.763 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.23 | 1.23 | 1.23 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.832 | 1.832 | 1.832 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 9.383 | 9.383 | 9.383 | 1 |
| programs_by_service (recording) | latency max | ms | 60.239 | 60.239 | 60.239 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.376 | 1.376 | 1.376 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.933 | 1.933 | 1.933 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.318 | 3.318 | 3.318 | 1 |
| record_by_id (after stop) | latency max | ms | 10.255 | 10.255 | 10.255 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.553 | 5.553 | 5.553 | 1 |
| record_by_id (after stop) | latency p95 | ms | 8.092 | 8.092 | 8.092 | 1 |
| record_by_id (after stop) | latency p99 | ms | 10.255 | 10.255 | 10.255 | 1 |
| record_by_id (before recording) | latency max | ms | 28.717 | 28.717 | 28.717 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.737 | 2.737 | 2.737 | 1 |
| record_by_id (before recording) | latency p95 | ms | 11.395 | 11.395 | 11.395 | 1 |
| record_by_id (before recording) | latency p99 | ms | 17.677 | 17.677 | 17.677 | 1 |
| record_by_id (recording) | latency max | ms | 56.946 | 56.946 | 56.946 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.805 | 2.805 | 2.805 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.984 | 3.984 | 3.984 | 1 |
| record_by_id (recording) | latency p99 | ms | 9.178 | 9.178 | 9.178 | 1 |
| record_delete (recording) | latency max | ms | 59.287 | 59.287 | 59.287 | 1 |
| record_delete (recording) | latency p50 | ms | 3.845 | 3.845 | 3.845 | 1 |
| record_delete (recording) | latency p95 | ms | 55.083 | 55.083 | 55.083 | 1 |
| record_delete (recording) | latency p99 | ms | 59.287 | 59.287 | 59.287 | 1 |
| recording | cgroup_current max | bytes | 960249856 | 960249856 | 960249856 | 1 |
| recording | cgroup_current p50 | bytes | 941027328 | 941027328 | 941027328 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639324 | 639324 | 639324 | 1 |
| recording | packets p50 | packets | 638104 | 638104 | 638104 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 35.778 | 35.778 | 35.778 | 1 |
| recording | start_delay p50 | ms | 25.352 | 25.352 | 25.352 | 1 |
| recording | start_request max | ms | 112.86 | 112.86 | 112.86 | 1 |
| recording | start_request p50 | ms | 3.56 | 3.56 | 3.56 | 1 |
| recording | stop_delay max | ms | 7.426 | 7.426 | 7.426 | 1 |
| recording | stop_delay p50 | ms | -3.641 | -3.641 | -3.641 | 1 |
| recording | stop_request max | ms | 12.383 | 12.383 | 12.383 | 1 |
| recording | stop_request p50 | ms | 0.306 | 0.306 | 0.306 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 217.271 | 217.271 | 217.271 | 1 |
| records_list (after stop) | latency p50 | ms | 96.106 | 96.106 | 96.106 | 1 |
| records_list (after stop) | latency p95 | ms | 155.189 | 155.189 | 155.189 | 1 |
| records_list (after stop) | latency p99 | ms | 217.271 | 217.271 | 217.271 | 1 |
| records_list (before recording) | latency max | ms | 179.686 | 179.686 | 179.686 | 1 |
| records_list (before recording) | latency p50 | ms | 85.154 | 85.154 | 85.154 | 1 |
| records_list (before recording) | latency p95 | ms | 92.4 | 92.4 | 92.4 | 1 |
| records_list (before recording) | latency p99 | ms | 114.46 | 114.46 | 114.46 | 1 |
| records_list (recording) | latency max | ms | 139.911 | 139.911 | 139.911 | 1 |
| records_list (recording) | latency p50 | ms | 82.942 | 82.942 | 82.942 | 1 |
| records_list (recording) | latency p95 | ms | 91.173 | 91.173 | 91.173 | 1 |
| records_list (recording) | latency p99 | ms | 109.131 | 109.131 | 109.131 | 1 |
| schedule_add (after stop) | latency max | ms | 108.889 | 108.889 | 108.889 | 1 |
| schedule_add (after stop) | latency p50 | ms | 10.524 | 10.524 | 10.524 | 1 |
| schedule_add (after stop) | latency p95 | ms | 101.824 | 101.824 | 101.824 | 1 |
| schedule_add (after stop) | latency p99 | ms | 108.889 | 108.889 | 108.889 | 1 |
| schedule_add (before recording) | latency max | ms | 22.371 | 22.371 | 22.371 | 1 |
| schedule_add (before recording) | latency p50 | ms | 10.681 | 10.681 | 10.681 | 1 |
| schedule_add (before recording) | latency p95 | ms | 14.258 | 14.258 | 14.258 | 1 |
| schedule_add (before recording) | latency p99 | ms | 22.365 | 22.365 | 22.365 | 1 |
| schedule_add (recording) | latency max | ms | 188.162 | 188.162 | 188.162 | 1 |
| schedule_add (recording) | latency p50 | ms | 10.801 | 10.801 | 10.801 | 1 |
| schedule_add (recording) | latency p95 | ms | 13.971 | 13.971 | 13.971 | 1 |
| schedule_add (recording) | latency p99 | ms | 21.621 | 21.621 | 21.621 | 1 |
| whole_run | cgroup_peak | bytes | 1005297664 | 1005297664 | 1005297664 | 1 |
| whole_run | cpu_ms | ms | 128780 | 128780 | 128780 | 1 |
| whole_run | database_file_updates | count | 26 | 26 | 26 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 452628480 | 452628480 | 452628480 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
