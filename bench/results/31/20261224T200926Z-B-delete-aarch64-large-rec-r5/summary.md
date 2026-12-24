# B-delete (aarch64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:09:26+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.914 | 10.914 | 10.914 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.135 | 2.135 | 2.135 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.166 | 4.166 | 4.166 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.914 | 10.914 | 10.914 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.321 | 2.321 | 2.321 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.869 | 0.869 | 0.869 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.182 | 1.182 | 1.182 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.432 | 1.432 | 1.432 | 1 |
| programs_by_service (recording) | latency max | ms | 2.939 | 2.939 | 2.939 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.026 | 1.026 | 1.026 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.289 | 1.289 | 1.289 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.443 | 1.443 | 1.443 | 1 |
| record_by_id (after stop) | latency max | ms | 58.681 | 58.681 | 58.681 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.458 | 4.458 | 4.458 | 1 |
| record_by_id (after stop) | latency p95 | ms | 6.89 | 6.89 | 6.89 | 1 |
| record_by_id (after stop) | latency p99 | ms | 58.681 | 58.681 | 58.681 | 1 |
| record_by_id (before recording) | latency max | ms | 29.052 | 29.052 | 29.052 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.369 | 1.369 | 1.369 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.991 | 1.991 | 1.991 | 1 |
| record_by_id (before recording) | latency p99 | ms | 25.658 | 25.658 | 25.658 | 1 |
| record_by_id (recording) | latency max | ms | 91.91 | 91.91 | 91.91 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.536 | 1.536 | 1.536 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.121 | 2.121 | 2.121 | 1 |
| record_by_id (recording) | latency p99 | ms | 10.687 | 10.687 | 10.687 | 1 |
| record_delete (recording) | latency max | ms | 280.378 | 280.378 | 280.378 | 1 |
| record_delete (recording) | latency p50 | ms | 10.073 | 10.073 | 10.073 | 1 |
| record_delete (recording) | latency p95 | ms | 93.65 | 93.65 | 93.65 | 1 |
| record_delete (recording) | latency p99 | ms | 280.378 | 280.378 | 280.378 | 1 |
| recording | cgroup_current max | bytes | 847478784 | 847478784 | 847478784 | 1 |
| recording | cgroup_current p50 | bytes | 839356416 | 839356416 | 839356416 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 638540 | 638540 | 638540 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 79.966 | 79.966 | 79.966 | 1 |
| recording | start_delay p50 | ms | 15.823 | 15.823 | 15.823 | 1 |
| recording | start_request max | ms | 92.387 | 92.387 | 92.387 | 1 |
| recording | start_request p50 | ms | 5.355 | 5.355 | 5.355 | 1 |
| recording | stop_delay max | ms | 40.101 | 40.101 | 40.101 | 1 |
| recording | stop_delay p50 | ms | -4.91 | -4.91 | -4.91 | 1 |
| recording | stop_request max | ms | 41.75 | 41.75 | 41.75 | 1 |
| recording | stop_request p50 | ms | 0.434 | 0.434 | 0.434 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 170.792 | 170.792 | 170.792 | 1 |
| records_list (after stop) | latency p50 | ms | 87.784 | 87.784 | 87.784 | 1 |
| records_list (after stop) | latency p95 | ms | 137.537 | 137.537 | 137.537 | 1 |
| records_list (after stop) | latency p99 | ms | 170.792 | 170.792 | 170.792 | 1 |
| records_list (before recording) | latency max | ms | 87.245 | 87.245 | 87.245 | 1 |
| records_list (before recording) | latency p50 | ms | 81.513 | 81.513 | 81.513 | 1 |
| records_list (before recording) | latency p95 | ms | 84.36 | 84.36 | 84.36 | 1 |
| records_list (before recording) | latency p99 | ms | 86.426 | 86.426 | 86.426 | 1 |
| records_list (recording) | latency max | ms | 258.683 | 258.683 | 258.683 | 1 |
| records_list (recording) | latency p50 | ms | 81.623 | 81.623 | 81.623 | 1 |
| records_list (recording) | latency p95 | ms | 84.555 | 84.555 | 84.555 | 1 |
| records_list (recording) | latency p99 | ms | 119.526 | 119.526 | 119.526 | 1 |
| whole_run | cgroup_peak | bytes | 887721984 | 887721984 | 887721984 | 1 |
| whole_run | cpu_ms | ms | 122930 | 122930 | 122930 | 1 |
| whole_run | database_file_updates | count | 206 | 206 | 206 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 343465984 | 343465984 | 343465984 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
