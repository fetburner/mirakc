# B-delete (aarch64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:22:40+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 142.951 | 142.951 | 142.951 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.551 | 6.551 | 6.551 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.656 | 10.656 | 10.656 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 142.951 | 142.951 | 142.951 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.59 | 2.59 | 2.59 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.326 | 1.326 | 1.326 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.843 | 1.843 | 1.843 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.59 | 2.59 | 2.59 | 1 |
| programs_by_service (recording) | latency max | ms | 5.121 | 5.121 | 5.121 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.701 | 1.701 | 1.701 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.446 | 2.446 | 2.446 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.023 | 3.023 | 3.023 | 1 |
| record_by_id (after stop) | latency max | ms | 284.805 | 284.805 | 284.805 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.16 | 8.16 | 8.16 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.568 | 14.568 | 14.568 | 1 |
| record_by_id (after stop) | latency p99 | ms | 284.805 | 284.805 | 284.805 | 1 |
| record_by_id (before recording) | latency max | ms | 29.553 | 29.553 | 29.553 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.687 | 2.687 | 2.687 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.084 | 3.084 | 3.084 | 1 |
| record_by_id (before recording) | latency p99 | ms | 29.553 | 29.553 | 29.553 | 1 |
| record_by_id (recording) | latency max | ms | 146.463 | 146.463 | 146.463 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.75 | 2.75 | 2.75 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.6 | 3.6 | 3.6 | 1 |
| record_by_id (recording) | latency p99 | ms | 14.545 | 14.545 | 14.545 | 1 |
| record_delete (recording) | latency max | ms | 141.464 | 141.464 | 141.464 | 1 |
| record_delete (recording) | latency p50 | ms | 12.899 | 12.899 | 12.899 | 1 |
| record_delete (recording) | latency p95 | ms | 137.76 | 137.76 | 137.76 | 1 |
| record_delete (recording) | latency p99 | ms | 141.464 | 141.464 | 141.464 | 1 |
| recording | cgroup_current max | bytes | 850583552 | 850583552 | 850583552 | 1 |
| recording | cgroup_current p50 | bytes | 829865984 | 829865984 | 829865984 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639847 | 639847 | 639847 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 108.693 | 108.693 | 108.693 | 1 |
| recording | start_delay p50 | ms | 27.461 | 27.461 | 27.461 | 1 |
| recording | start_request max | ms | 147.322 | 147.322 | 147.322 | 1 |
| recording | start_request p50 | ms | 8.709 | 8.709 | 8.709 | 1 |
| recording | stop_delay max | ms | 57.442 | 57.442 | 57.442 | 1 |
| recording | stop_delay p50 | ms | -5.781 | -5.781 | -5.781 | 1 |
| recording | stop_request max | ms | 66.255 | 66.255 | 66.255 | 1 |
| recording | stop_request p50 | ms | 1.387 | 1.387 | 1.387 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 94 | 94 | 94 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 249.154 | 249.154 | 249.154 | 1 |
| records_list (after stop) | latency p50 | ms | 115.817 | 115.817 | 115.817 | 1 |
| records_list (after stop) | latency p95 | ms | 193.686 | 193.686 | 193.686 | 1 |
| records_list (after stop) | latency p99 | ms | 249.154 | 249.154 | 249.154 | 1 |
| records_list (before recording) | latency max | ms | 177.808 | 177.808 | 177.808 | 1 |
| records_list (before recording) | latency p50 | ms | 96.994 | 96.994 | 96.994 | 1 |
| records_list (before recording) | latency p95 | ms | 107.408 | 107.408 | 107.408 | 1 |
| records_list (before recording) | latency p99 | ms | 177.808 | 177.808 | 177.808 | 1 |
| records_list (recording) | latency max | ms | 219.474 | 219.474 | 219.474 | 1 |
| records_list (recording) | latency p50 | ms | 97.745 | 97.745 | 97.745 | 1 |
| records_list (recording) | latency p95 | ms | 102.064 | 102.064 | 102.064 | 1 |
| records_list (recording) | latency p99 | ms | 170.56 | 170.56 | 170.56 | 1 |
| whole_run | cgroup_peak | bytes | 922312704 | 922312704 | 922312704 | 1 |
| whole_run | cpu_ms | ms | 134860 | 134860 | 134860 | 1 |
| whole_run | database_file_updates | count | 241 | 241 | 241 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 334254080 | 334254080 | 334254080 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
