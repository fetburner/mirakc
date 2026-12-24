# B-delete (x86_64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:26:02+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 209.952 | 209.952 | 209.952 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.819 | 6.819 | 6.819 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.307 | 12.307 | 12.307 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 209.952 | 209.952 | 209.952 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.353 | 4.353 | 4.353 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.265 | 1.265 | 1.265 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.365 | 2.365 | 2.365 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.353 | 4.353 | 4.353 | 1 |
| programs_by_service (recording) | latency max | ms | 5.947 | 5.947 | 5.947 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.688 | 1.688 | 1.688 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.942 | 2.942 | 2.942 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.809 | 3.809 | 3.809 | 1 |
| record_by_id (after stop) | latency max | ms | 22.006 | 22.006 | 22.006 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.703 | 10.703 | 10.703 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.165 | 14.165 | 14.165 | 1 |
| record_by_id (after stop) | latency p99 | ms | 22.006 | 22.006 | 22.006 | 1 |
| record_by_id (before recording) | latency max | ms | 12.711 | 12.711 | 12.711 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.328 | 3.328 | 3.328 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.709 | 4.709 | 4.709 | 1 |
| record_by_id (before recording) | latency p99 | ms | 12.711 | 12.711 | 12.711 | 1 |
| record_by_id (recording) | latency max | ms | 69.124 | 69.124 | 69.124 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.598 | 3.598 | 3.598 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.838 | 4.838 | 4.838 | 1 |
| record_by_id (recording) | latency p99 | ms | 15.333 | 15.333 | 15.333 | 1 |
| record_delete (recording) | latency max | ms | 117.195 | 117.195 | 117.195 | 1 |
| record_delete (recording) | latency p50 | ms | 6.122 | 6.122 | 6.122 | 1 |
| record_delete (recording) | latency p95 | ms | 110.387 | 110.387 | 110.387 | 1 |
| record_delete (recording) | latency p99 | ms | 117.195 | 117.195 | 117.195 | 1 |
| recording | cgroup_current max | bytes | 811450368 | 811450368 | 811450368 | 1 |
| recording | cgroup_current p50 | bytes | 791732224 | 791732224 | 791732224 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640718 | 640718 | 640718 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 151.986 | 151.986 | 151.986 | 1 |
| recording | start_delay p50 | ms | 36.982 | 36.982 | 36.982 | 1 |
| recording | start_request max | ms | 120.927 | 120.927 | 120.927 | 1 |
| recording | start_request p50 | ms | 9.462 | 9.462 | 9.462 | 1 |
| recording | stop_delay max | ms | 71.327 | 71.327 | 71.327 | 1 |
| recording | stop_delay p50 | ms | -6.407 | -6.407 | -6.407 | 1 |
| recording | stop_request max | ms | 87.165 | 87.165 | 87.165 | 1 |
| recording | stop_request p50 | ms | 0.471 | 0.471 | 0.471 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 122 | 122 | 122 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 396.747 | 396.747 | 396.747 | 1 |
| records_list (after stop) | latency p50 | ms | 158.883 | 158.883 | 158.883 | 1 |
| records_list (after stop) | latency p95 | ms | 325.119 | 325.119 | 325.119 | 1 |
| records_list (after stop) | latency p99 | ms | 396.747 | 396.747 | 396.747 | 1 |
| records_list (before recording) | latency max | ms | 176.869 | 176.869 | 176.869 | 1 |
| records_list (before recording) | latency p50 | ms | 134.352 | 134.352 | 134.352 | 1 |
| records_list (before recording) | latency p95 | ms | 162.886 | 162.886 | 162.886 | 1 |
| records_list (before recording) | latency p99 | ms | 176.869 | 176.869 | 176.869 | 1 |
| records_list (recording) | latency max | ms | 235.89 | 235.89 | 235.89 | 1 |
| records_list (recording) | latency p50 | ms | 138.786 | 138.786 | 138.786 | 1 |
| records_list (recording) | latency p95 | ms | 146.419 | 146.419 | 146.419 | 1 |
| records_list (recording) | latency p99 | ms | 194.29 | 194.29 | 194.29 | 1 |
| whole_run | cgroup_peak | bytes | 860291072 | 860291072 | 860291072 | 1 |
| whole_run | cpu_ms | ms | 153960 | 153960 | 153960 | 1 |
| whole_run | database_file_updates | count | 211 | 211 | 211 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 299900928 | 299900928 | 299900928 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
