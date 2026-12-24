# B-delete (x86_64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:36:48+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 174.2 | 174.2 | 174.2 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.477 | 7.477 | 7.477 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 15.814 | 15.814 | 15.814 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 174.2 | 174.2 | 174.2 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.809 | 3.809 | 3.809 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.582 | 1.582 | 1.582 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.814 | 2.814 | 2.814 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.809 | 3.809 | 3.809 | 1 |
| programs_by_service (recording) | latency max | ms | 7.92 | 7.92 | 7.92 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.806 | 1.806 | 1.806 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.885 | 2.885 | 2.885 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.348 | 4.348 | 4.348 | 1 |
| record_by_id (after stop) | latency max | ms | 84.152 | 84.152 | 84.152 | 1 |
| record_by_id (after stop) | latency p50 | ms | 9.849 | 9.849 | 9.849 | 1 |
| record_by_id (after stop) | latency p95 | ms | 21.274 | 21.274 | 21.274 | 1 |
| record_by_id (after stop) | latency p99 | ms | 84.152 | 84.152 | 84.152 | 1 |
| record_by_id (before recording) | latency max | ms | 30.996 | 30.996 | 30.996 | 1 |
| record_by_id (before recording) | latency p50 | ms | 4.173 | 4.173 | 4.173 | 1 |
| record_by_id (before recording) | latency p95 | ms | 7.596 | 7.596 | 7.596 | 1 |
| record_by_id (before recording) | latency p99 | ms | 30.996 | 30.996 | 30.996 | 1 |
| record_by_id (recording) | latency max | ms | 72.523 | 72.523 | 72.523 | 1 |
| record_by_id (recording) | latency p50 | ms | 4.031 | 4.031 | 4.031 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.975 | 5.975 | 5.975 | 1 |
| record_by_id (recording) | latency p99 | ms | 11.329 | 11.329 | 11.329 | 1 |
| record_delete (recording) | latency max | ms | 152.208 | 152.208 | 152.208 | 1 |
| record_delete (recording) | latency p50 | ms | 4.836 | 4.836 | 4.836 | 1 |
| record_delete (recording) | latency p95 | ms | 76.435 | 76.435 | 76.435 | 1 |
| record_delete (recording) | latency p99 | ms | 152.208 | 152.208 | 152.208 | 1 |
| recording | cgroup_current max | bytes | 1015607296 | 1015607296 | 1015607296 | 1 |
| recording | cgroup_current p50 | bytes | 949256192 | 949256192 | 949256192 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641241 | 641241 | 641241 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 106.65 | 106.65 | 106.65 | 1 |
| recording | start_delay p50 | ms | 36.542 | 36.542 | 36.542 | 1 |
| recording | start_request max | ms | 153.012 | 153.012 | 153.012 | 1 |
| recording | start_request p50 | ms | 8.322 | 8.322 | 8.322 | 1 |
| recording | stop_delay max | ms | 60.137 | 60.137 | 60.137 | 1 |
| recording | stop_delay p50 | ms | -5.265 | -5.265 | -5.265 | 1 |
| recording | stop_request max | ms | 192.656 | 192.656 | 192.656 | 1 |
| recording | stop_request p50 | ms | 1.893 | 1.893 | 1.893 | 1 |
| recording | truncated_bytes max | bytes | 164 | 164 | 164 | 1 |
| recording | truncated_bytes p50 | bytes | 104 | 104 | 104 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 300.654 | 300.654 | 300.654 | 1 |
| records_list (after stop) | latency p50 | ms | 135.135 | 135.135 | 135.135 | 1 |
| records_list (after stop) | latency p95 | ms | 248.04 | 248.04 | 248.04 | 1 |
| records_list (after stop) | latency p99 | ms | 300.654 | 300.654 | 300.654 | 1 |
| records_list (before recording) | latency max | ms | 241.84 | 241.84 | 241.84 | 1 |
| records_list (before recording) | latency p50 | ms | 112.554 | 112.554 | 112.554 | 1 |
| records_list (before recording) | latency p95 | ms | 127.39 | 127.39 | 127.39 | 1 |
| records_list (before recording) | latency p99 | ms | 241.84 | 241.84 | 241.84 | 1 |
| records_list (recording) | latency max | ms | 425.925 | 425.925 | 425.925 | 1 |
| records_list (recording) | latency p50 | ms | 113.545 | 113.545 | 113.545 | 1 |
| records_list (recording) | latency p95 | ms | 124.079 | 124.079 | 124.079 | 1 |
| records_list (recording) | latency p99 | ms | 175.844 | 175.844 | 175.844 | 1 |
| schedule_add (after stop) | latency max | ms | 268 | 268 | 268 | 1 |
| schedule_add (after stop) | latency p50 | ms | 7.374 | 7.374 | 7.374 | 1 |
| schedule_add (after stop) | latency p95 | ms | 183.025 | 183.025 | 183.025 | 1 |
| schedule_add (after stop) | latency p99 | ms | 268 | 268 | 268 | 1 |
| schedule_add (before recording) | latency max | ms | 220.665 | 220.665 | 220.665 | 1 |
| schedule_add (before recording) | latency p50 | ms | 2.965 | 2.965 | 2.965 | 1 |
| schedule_add (before recording) | latency p95 | ms | 21.725 | 21.725 | 21.725 | 1 |
| schedule_add (before recording) | latency p99 | ms | 135.212 | 135.212 | 135.212 | 1 |
| schedule_add (recording) | latency max | ms | 369.27 | 369.27 | 369.27 | 1 |
| schedule_add (recording) | latency p50 | ms | 2.863 | 2.863 | 2.863 | 1 |
| schedule_add (recording) | latency p95 | ms | 22.326 | 22.326 | 22.326 | 1 |
| schedule_add (recording) | latency p99 | ms | 179.908 | 179.908 | 179.908 | 1 |
| whole_run | cgroup_peak | bytes | 1043709952 | 1043709952 | 1043709952 | 1 |
| whole_run | cpu_ms | ms | 150620 | 150620 | 150620 | 1 |
| whole_run | database_file_updates | count | 1595 | 1595 | 1595 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 477343744 | 477343744 | 477343744 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
