# A-prime (x86_64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T21:09:18+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 120.315 | 120.315 | 120.315 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.475 | 4.475 | 4.475 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.56 | 7.56 | 7.56 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 120.315 | 120.315 | 120.315 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.863 | 1.863 | 1.863 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.068 | 1.068 | 1.068 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.474 | 1.474 | 1.474 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.863 | 1.863 | 1.863 | 1 |
| programs_by_service (recording) | latency max | ms | 5.654 | 5.654 | 5.654 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.332 | 1.332 | 1.332 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.194 | 2.194 | 2.194 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.914 | 4.914 | 4.914 | 1 |
| record_by_id (after stop) | latency max | ms | 133.989 | 133.989 | 133.989 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.491 | 5.491 | 5.491 | 1 |
| record_by_id (after stop) | latency p95 | ms | 9.249 | 9.249 | 9.249 | 1 |
| record_by_id (after stop) | latency p99 | ms | 133.989 | 133.989 | 133.989 | 1 |
| record_by_id (before recording) | latency max | ms | 71.62 | 71.62 | 71.62 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.708 | 1.708 | 1.708 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.448 | 5.448 | 5.448 | 1 |
| record_by_id (before recording) | latency p99 | ms | 71.62 | 71.62 | 71.62 | 1 |
| record_by_id (recording) | latency max | ms | 103.355 | 103.355 | 103.355 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.774 | 1.774 | 1.774 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.271 | 6.271 | 6.271 | 1 |
| record_by_id (recording) | latency p99 | ms | 23.111 | 23.111 | 23.111 | 1 |
| record_delete (recording) | latency max | ms | 189.429 | 189.429 | 189.429 | 1 |
| record_delete (recording) | latency p50 | ms | 6.644 | 6.644 | 6.644 | 1 |
| record_delete (recording) | latency p95 | ms | 95.041 | 95.041 | 95.041 | 1 |
| record_delete (recording) | latency p99 | ms | 189.429 | 189.429 | 189.429 | 1 |
| recording | cgroup_current max | bytes | 935239680 | 935239680 | 935239680 | 1 |
| recording | cgroup_current p50 | bytes | 912695296 | 912695296 | 912695296 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640718 | 640718 | 640718 | 1 |
| recording | packets p50 | packets | 638888.5 | 638888.5 | 638888.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 125.999 | 125.999 | 125.999 | 1 |
| recording | start_delay p50 | ms | 26 | 26 | 26 | 1 |
| recording | start_request max | ms | 113.011 | 113.011 | 113.011 | 1 |
| recording | start_request p50 | ms | 17.798 | 17.798 | 17.798 | 1 |
| recording | stop_delay max | ms | 49.824 | 49.824 | 49.824 | 1 |
| recording | stop_delay p50 | ms | -1.556 | -1.556 | -1.556 | 1 |
| recording | stop_request max | ms | 51.561 | 51.561 | 51.561 | 1 |
| recording | stop_request p50 | ms | 0.534 | 0.534 | 0.534 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 210.011 | 210.011 | 210.011 | 1 |
| records_list (after stop) | latency p50 | ms | 135.342 | 135.342 | 135.342 | 1 |
| records_list (after stop) | latency p95 | ms | 186.002 | 186.002 | 186.002 | 1 |
| records_list (after stop) | latency p99 | ms | 210.011 | 210.011 | 210.011 | 1 |
| records_list (before recording) | latency max | ms | 189.293 | 189.293 | 189.293 | 1 |
| records_list (before recording) | latency p50 | ms | 120.415 | 120.415 | 120.415 | 1 |
| records_list (before recording) | latency p95 | ms | 130.531 | 130.531 | 130.531 | 1 |
| records_list (before recording) | latency p99 | ms | 189.293 | 189.293 | 189.293 | 1 |
| records_list (recording) | latency max | ms | 203.654 | 203.654 | 203.654 | 1 |
| records_list (recording) | latency p50 | ms | 123.126 | 123.126 | 123.126 | 1 |
| records_list (recording) | latency p95 | ms | 130.032 | 130.032 | 130.032 | 1 |
| records_list (recording) | latency p99 | ms | 174.372 | 174.372 | 174.372 | 1 |
| schedule_add (after stop) | latency max | ms | 133.984 | 133.984 | 133.984 | 1 |
| schedule_add (after stop) | latency p50 | ms | 7.367 | 7.367 | 7.367 | 1 |
| schedule_add (after stop) | latency p95 | ms | 121.936 | 121.936 | 121.936 | 1 |
| schedule_add (after stop) | latency p99 | ms | 133.984 | 133.984 | 133.984 | 1 |
| schedule_add (before recording) | latency max | ms | 173.405 | 173.405 | 173.405 | 1 |
| schedule_add (before recording) | latency p50 | ms | 4.756 | 4.756 | 4.756 | 1 |
| schedule_add (before recording) | latency p95 | ms | 91.441 | 91.441 | 91.441 | 1 |
| schedule_add (before recording) | latency p99 | ms | 155.449 | 155.449 | 155.449 | 1 |
| schedule_add (recording) | latency max | ms | 227.676 | 227.676 | 227.676 | 1 |
| schedule_add (recording) | latency p50 | ms | 5.251 | 5.251 | 5.251 | 1 |
| schedule_add (recording) | latency p95 | ms | 16.291 | 16.291 | 16.291 | 1 |
| schedule_add (recording) | latency p99 | ms | 93.689 | 93.689 | 93.689 | 1 |
| whole_run | cgroup_peak | bytes | 969474048 | 969474048 | 969474048 | 1 |
| whole_run | cpu_ms | ms | 172080 | 172080 | 172080 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 398823424 | 398823424 | 398823424 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
