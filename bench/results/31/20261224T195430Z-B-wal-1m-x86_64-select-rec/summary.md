# B-wal-1m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T19:54:30+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 8.899 | 8.899 | 8.899 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 5.14 | 5.14 | 5.14 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 8.818 | 8.818 | 8.818 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 8.899 | 8.899 | 8.899 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.606 | 2.606 | 2.606 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.148 | 1.148 | 1.148 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.78 | 1.78 | 1.78 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.606 | 2.606 | 2.606 | 1 |
| programs_by_service (recording) | latency max | ms | 153.426 | 153.426 | 153.426 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.443 | 1.443 | 1.443 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.342 | 2.342 | 2.342 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.056 | 3.056 | 3.056 | 1 |
| record_by_id (after stop) | latency max | ms | 211.647 | 211.647 | 211.647 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.979 | 6.979 | 6.979 | 1 |
| record_by_id (after stop) | latency p95 | ms | 111.558 | 111.558 | 111.558 | 1 |
| record_by_id (after stop) | latency p99 | ms | 211.647 | 211.647 | 211.647 | 1 |
| record_by_id (before recording) | latency max | ms | 144.397 | 144.397 | 144.397 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.437 | 2.437 | 2.437 | 1 |
| record_by_id (before recording) | latency p95 | ms | 16.42 | 16.42 | 16.42 | 1 |
| record_by_id (before recording) | latency p99 | ms | 144.397 | 144.397 | 144.397 | 1 |
| record_by_id (recording) | latency max | ms | 9082.756 | 9082.756 | 9082.756 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.54 | 2.54 | 2.54 | 1 |
| record_by_id (recording) | latency p95 | ms | 25.767 | 25.767 | 25.767 | 1 |
| record_by_id (recording) | latency p99 | ms | 196.356 | 196.356 | 196.356 | 1 |
| record_delete (recording) | latency max | ms | 168.17 | 168.17 | 168.17 | 1 |
| record_delete (recording) | latency p50 | ms | 12.906 | 12.906 | 12.906 | 1 |
| record_delete (recording) | latency p95 | ms | 149.542 | 149.542 | 149.542 | 1 |
| record_delete (recording) | latency p99 | ms | 168.17 | 168.17 | 168.17 | 1 |
| recording | cgroup_current max | bytes | 924565504 | 924565504 | 924565504 | 1 |
| recording | cgroup_current p50 | bytes | 841625600 | 841625600 | 841625600 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 740417 | 740417 | 740417 | 1 |
| recording | packets p50 | packets | 639760 | 639760 | 639760 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 131.915 | 131.915 | 131.915 | 1 |
| recording | start_delay p50 | ms | 28.243 | 28.243 | 28.243 | 1 |
| recording | start_request max | ms | 158.97 | 158.97 | 158.97 | 1 |
| recording | start_request p50 | ms | 7.526 | 7.526 | 7.526 | 1 |
| recording | stop_delay max | ms | 9332.413 | 9332.413 | 9332.413 | 1 |
| recording | stop_delay p50 | ms | -2.817 | -2.817 | -2.817 | 1 |
| recording | stop_request max | ms | 9333.901 | 9333.901 | 9333.901 | 1 |
| recording | stop_request p50 | ms | 1.631 | 1.631 | 1.631 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 86 | 86 | 86 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 2866.612 | 2866.612 | 2866.612 | 1 |
| records_list (after stop) | latency p50 | ms | 134.987 | 134.987 | 134.987 | 1 |
| records_list (after stop) | latency p95 | ms | 857.12 | 857.12 | 857.12 | 1 |
| records_list (after stop) | latency p99 | ms | 2866.612 | 2866.612 | 2866.612 | 1 |
| records_list (before recording) | latency max | ms | 250.044 | 250.044 | 250.044 | 1 |
| records_list (before recording) | latency p50 | ms | 111.678 | 111.678 | 111.678 | 1 |
| records_list (before recording) | latency p95 | ms | 197.206 | 197.206 | 197.206 | 1 |
| records_list (before recording) | latency p99 | ms | 250.044 | 250.044 | 250.044 | 1 |
| records_list (recording) | latency max | ms | 3283.875 | 3283.875 | 3283.875 | 1 |
| records_list (recording) | latency p50 | ms | 115.266 | 115.266 | 115.266 | 1 |
| records_list (recording) | latency p95 | ms | 151.863 | 151.863 | 151.863 | 1 |
| records_list (recording) | latency p99 | ms | 255.695 | 255.695 | 255.695 | 1 |
| schedule_add (after stop) | latency max | ms | 2870.875 | 2870.875 | 2870.875 | 1 |
| schedule_add (after stop) | latency p50 | ms | 8.569 | 8.569 | 8.569 | 1 |
| schedule_add (after stop) | latency p95 | ms | 178.282 | 178.282 | 178.282 | 1 |
| schedule_add (after stop) | latency p99 | ms | 2870.875 | 2870.875 | 2870.875 | 1 |
| schedule_add (before recording) | latency max | ms | 182.546 | 182.546 | 182.546 | 1 |
| schedule_add (before recording) | latency p50 | ms | 1.991 | 1.991 | 1.991 | 1 |
| schedule_add (before recording) | latency p95 | ms | 134.286 | 134.286 | 134.286 | 1 |
| schedule_add (before recording) | latency p99 | ms | 180.188 | 180.188 | 180.188 | 1 |
| schedule_add (recording) | latency max | ms | 3222.096 | 3222.096 | 3222.096 | 1 |
| schedule_add (recording) | latency p50 | ms | 2.426 | 2.426 | 2.426 | 1 |
| schedule_add (recording) | latency p95 | ms | 157.811 | 157.811 | 157.811 | 1 |
| schedule_add (recording) | latency p99 | ms | 322.094 | 322.094 | 322.094 | 1 |
| whole_run | cgroup_peak | bytes | 976916480 | 976916480 | 976916480 | 1 |
| whole_run | cpu_ms | ms | 136990 | 136990 | 136990 | 1 |
| whole_run | database_file_updates | count | 27 | 27 | 27 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 328716288 | 328716288 | 328716288 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
