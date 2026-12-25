# A-prime (aarch64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:41:41+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 84.524 | 84.524 | 84.524 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.158 | 2.158 | 2.158 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.042 | 5.042 | 5.042 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 84.524 | 84.524 | 84.524 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.131 | 4.131 | 4.131 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.855 | 0.855 | 0.855 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.084 | 1.084 | 1.084 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.131 | 4.131 | 4.131 | 1 |
| programs_by_service (recording) | latency max | ms | 100.442 | 100.442 | 100.442 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.001 | 1.001 | 1.001 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.381 | 1.381 | 1.381 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.463 | 4.463 | 4.463 | 1 |
| record_by_id (after stop) | latency max | ms | 115.25 | 115.25 | 115.25 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.376 | 4.376 | 4.376 | 1 |
| record_by_id (after stop) | latency p95 | ms | 37.771 | 37.771 | 37.771 | 1 |
| record_by_id (after stop) | latency p99 | ms | 115.25 | 115.25 | 115.25 | 1 |
| record_by_id (before recording) | latency max | ms | 259.298 | 259.298 | 259.298 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.443 | 1.443 | 1.443 | 1 |
| record_by_id (before recording) | latency p95 | ms | 8.158 | 8.158 | 8.158 | 1 |
| record_by_id (before recording) | latency p99 | ms | 259.298 | 259.298 | 259.298 | 1 |
| record_by_id (recording) | latency max | ms | 465.211 | 465.211 | 465.211 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.397 | 1.397 | 1.397 | 1 |
| record_by_id (recording) | latency p95 | ms | 7.593 | 7.593 | 7.593 | 1 |
| record_by_id (recording) | latency p99 | ms | 223.079 | 223.079 | 223.079 | 1 |
| record_delete (recording) | latency max | ms | 99.008 | 99.008 | 99.008 | 1 |
| record_delete (recording) | latency p50 | ms | 5.46 | 5.46 | 5.46 | 1 |
| record_delete (recording) | latency p95 | ms | 97.271 | 97.271 | 97.271 | 1 |
| record_delete (recording) | latency p99 | ms | 99.008 | 99.008 | 99.008 | 1 |
| recording | cgroup_current max | bytes | 1119318016 | 1119318016 | 1119318016 | 1 |
| recording | cgroup_current p50 | bytes | 1075798016 | 1075798016 | 1075798016 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639847 | 639847 | 639847 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 112.977 | 112.977 | 112.977 | 1 |
| recording | start_delay p50 | ms | 21.461 | 21.461 | 21.461 | 1 |
| recording | start_request max | ms | 153.69 | 153.69 | 153.69 | 1 |
| recording | start_request p50 | ms | 19.634 | 19.634 | 19.634 | 1 |
| recording | stop_delay max | ms | 16.594 | 16.594 | 16.594 | 1 |
| recording | stop_delay p50 | ms | -4.436 | -4.436 | -4.436 | 1 |
| recording | stop_request max | ms | 34.087 | 34.087 | 34.087 | 1 |
| recording | stop_request p50 | ms | 0.688 | 0.688 | 0.688 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 209.675 | 209.675 | 209.675 | 1 |
| records_list (after stop) | latency p50 | ms | 126.654 | 126.654 | 126.654 | 1 |
| records_list (after stop) | latency p95 | ms | 196.86 | 196.86 | 196.86 | 1 |
| records_list (after stop) | latency p99 | ms | 209.675 | 209.675 | 209.675 | 1 |
| records_list (before recording) | latency max | ms | 217.07 | 217.07 | 217.07 | 1 |
| records_list (before recording) | latency p50 | ms | 121.268 | 121.268 | 121.268 | 1 |
| records_list (before recording) | latency p95 | ms | 144.745 | 144.745 | 144.745 | 1 |
| records_list (before recording) | latency p99 | ms | 217.07 | 217.07 | 217.07 | 1 |
| records_list (recording) | latency max | ms | 397.558 | 397.558 | 397.558 | 1 |
| records_list (recording) | latency p50 | ms | 120.619 | 120.619 | 120.619 | 1 |
| records_list (recording) | latency p95 | ms | 126.174 | 126.174 | 126.174 | 1 |
| records_list (recording) | latency p99 | ms | 192.573 | 192.573 | 192.573 | 1 |
| schedule_add (after stop) | latency max | ms | 123.185 | 123.185 | 123.185 | 1 |
| schedule_add (after stop) | latency p50 | ms | 7.02 | 7.02 | 7.02 | 1 |
| schedule_add (after stop) | latency p95 | ms | 106.97 | 106.97 | 106.97 | 1 |
| schedule_add (after stop) | latency p99 | ms | 123.185 | 123.185 | 123.185 | 1 |
| schedule_add (before recording) | latency max | ms | 259.39 | 259.39 | 259.39 | 1 |
| schedule_add (before recording) | latency p50 | ms | 4.816 | 4.816 | 4.816 | 1 |
| schedule_add (before recording) | latency p95 | ms | 97.53 | 97.53 | 97.53 | 1 |
| schedule_add (before recording) | latency p99 | ms | 189.382 | 189.382 | 189.382 | 1 |
| schedule_add (recording) | latency max | ms | 556.089 | 556.089 | 556.089 | 1 |
| schedule_add (recording) | latency p50 | ms | 4.743 | 4.743 | 4.743 | 1 |
| schedule_add (recording) | latency p95 | ms | 95.641 | 95.641 | 95.641 | 1 |
| schedule_add (recording) | latency p99 | ms | 184.798 | 184.798 | 184.798 | 1 |
| whole_run | cgroup_peak | bytes | 1156947968 | 1156947968 | 1156947968 | 1 |
| whole_run | cpu_ms | ms | 162100 | 162100 | 162100 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 580804608 | 580804608 | 580804608 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
