# B-delete (x86_64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:44:56+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 105.83 | 105.83 | 105.83 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.22 | 2.22 | 2.22 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 103.656 | 103.656 | 103.656 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 105.83 | 105.83 | 105.83 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.716 | 2.716 | 2.716 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.829 | 0.829 | 0.829 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.135 | 1.135 | 1.135 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.329 | 1.329 | 1.329 | 1 |
| programs_by_service (recording) | latency max | ms | 129.64 | 129.64 | 129.64 | 1 |
| programs_by_service (recording) | latency p50 | ms | 0.991 | 0.991 | 0.991 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.266 | 1.266 | 1.266 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.601 | 1.601 | 1.601 | 1 |
| record_by_id (after stop) | latency max | ms | 108.745 | 108.745 | 108.745 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.609 | 4.609 | 4.609 | 1 |
| record_by_id (after stop) | latency p95 | ms | 6.894 | 6.894 | 6.894 | 1 |
| record_by_id (after stop) | latency p99 | ms | 108.745 | 108.745 | 108.745 | 1 |
| record_by_id (before recording) | latency max | ms | 121.41 | 121.41 | 121.41 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.5 | 1.5 | 1.5 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.964 | 2.964 | 2.964 | 1 |
| record_by_id (before recording) | latency p99 | ms | 102.69 | 102.69 | 102.69 | 1 |
| record_by_id (recording) | latency max | ms | 157.173 | 157.173 | 157.173 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.537 | 1.537 | 1.537 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.524 | 2.524 | 2.524 | 1 |
| record_by_id (recording) | latency p99 | ms | 54.818 | 54.818 | 54.818 | 1 |
| record_delete (recording) | latency max | ms | 148.034 | 148.034 | 148.034 | 1 |
| record_delete (recording) | latency p50 | ms | 11.709 | 11.709 | 11.709 | 1 |
| record_delete (recording) | latency p95 | ms | 105.614 | 105.614 | 105.614 | 1 |
| record_delete (recording) | latency p99 | ms | 148.034 | 148.034 | 148.034 | 1 |
| recording | cgroup_current max | bytes | 833073152 | 833073152 | 833073152 | 1 |
| recording | cgroup_current p50 | bytes | 824254464 | 824254464 | 824254464 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640893 | 640893 | 640893 | 1 |
| recording | packets p50 | packets | 638714.5 | 638714.5 | 638714.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 40.535 | 40.535 | 40.535 | 1 |
| recording | start_delay p50 | ms | 21.974 | 21.974 | 21.974 | 1 |
| recording | start_request max | ms | 149.081 | 149.081 | 149.081 | 1 |
| recording | start_request p50 | ms | 5.328 | 5.328 | 5.328 | 1 |
| recording | stop_delay max | ms | 79.993 | 79.993 | 79.993 | 1 |
| recording | stop_delay p50 | ms | -4.61 | -4.61 | -4.61 | 1 |
| recording | stop_request max | ms | 175.602 | 175.602 | 175.602 | 1 |
| recording | stop_request p50 | ms | 0.587 | 0.587 | 0.587 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 122 | 122 | 122 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 217.71 | 217.71 | 217.71 | 1 |
| records_list (after stop) | latency p50 | ms | 102.206 | 102.206 | 102.206 | 1 |
| records_list (after stop) | latency p95 | ms | 168.376 | 168.376 | 168.376 | 1 |
| records_list (after stop) | latency p99 | ms | 217.71 | 217.71 | 217.71 | 1 |
| records_list (before recording) | latency max | ms | 153.772 | 153.772 | 153.772 | 1 |
| records_list (before recording) | latency p50 | ms | 87.983 | 87.983 | 87.983 | 1 |
| records_list (before recording) | latency p95 | ms | 106.11 | 106.11 | 106.11 | 1 |
| records_list (before recording) | latency p99 | ms | 143.144 | 143.144 | 143.144 | 1 |
| records_list (recording) | latency max | ms | 216.751 | 216.751 | 216.751 | 1 |
| records_list (recording) | latency p50 | ms | 89.09 | 89.09 | 89.09 | 1 |
| records_list (recording) | latency p95 | ms | 95.689 | 95.689 | 95.689 | 1 |
| records_list (recording) | latency p99 | ms | 133.673 | 133.673 | 133.673 | 1 |
| whole_run | cgroup_peak | bytes | 905392128 | 905392128 | 905392128 | 1 |
| whole_run | cpu_ms | ms | 124470 | 124470 | 124470 | 1 |
| whole_run | database_file_updates | count | 206 | 206 | 206 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 332857344 | 332857344 | 332857344 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
