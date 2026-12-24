# B-delete (aarch64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T16:22:10+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 138.629 | 138.629 | 138.629 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.952 | 6.952 | 6.952 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 14.563 | 14.563 | 14.563 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 138.629 | 138.629 | 138.629 | 1 |
| programs_by_service (before recording) | latency max | ms | 7.841 | 7.841 | 7.841 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.595 | 1.595 | 1.595 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 4.159 | 4.159 | 4.159 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 7.841 | 7.841 | 7.841 | 1 |
| programs_by_service (recording) | latency max | ms | 6.525 | 6.525 | 6.525 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.761 | 1.761 | 1.761 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.402 | 2.402 | 2.402 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.309 | 4.309 | 4.309 | 1 |
| record_by_id (after stop) | latency max | ms | 23.411 | 23.411 | 23.411 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.546 | 8.546 | 8.546 | 1 |
| record_by_id (after stop) | latency p95 | ms | 12.318 | 12.318 | 12.318 | 1 |
| record_by_id (after stop) | latency p99 | ms | 23.411 | 23.411 | 23.411 | 1 |
| record_by_id (before recording) | latency max | ms | 127.391 | 127.391 | 127.391 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.675 | 3.675 | 3.675 | 1 |
| record_by_id (before recording) | latency p95 | ms | 6.537 | 6.537 | 6.537 | 1 |
| record_by_id (before recording) | latency p99 | ms | 127.391 | 127.391 | 127.391 | 1 |
| record_by_id (recording) | latency max | ms | 123.257 | 123.257 | 123.257 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.714 | 3.714 | 3.714 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.184 | 6.184 | 6.184 | 1 |
| record_by_id (recording) | latency p99 | ms | 83.21 | 83.21 | 83.21 | 1 |
| record_delete (recording) | latency max | ms | 166.367 | 166.367 | 166.367 | 1 |
| record_delete (recording) | latency p50 | ms | 14.136 | 14.136 | 14.136 | 1 |
| record_delete (recording) | latency p95 | ms | 135.129 | 135.129 | 135.129 | 1 |
| record_delete (recording) | latency p99 | ms | 166.367 | 166.367 | 166.367 | 1 |
| recording | cgroup_current max | bytes | 1015861248 | 1015861248 | 1015861248 | 1 |
| recording | cgroup_current p50 | bytes | 954261504 | 954261504 | 954261504 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640893 | 640893 | 640893 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 94.933 | 94.933 | 94.933 | 1 |
| recording | start_delay p50 | ms | 29.501 | 29.501 | 29.501 | 1 |
| recording | start_request max | ms | 140.815 | 140.815 | 140.815 | 1 |
| recording | start_request p50 | ms | 14.278 | 14.278 | 14.278 | 1 |
| recording | stop_delay max | ms | 55.326 | 55.326 | 55.326 | 1 |
| recording | stop_delay p50 | ms | -5.164 | -5.164 | -5.164 | 1 |
| recording | stop_request max | ms | 125.159 | 125.159 | 125.159 | 1 |
| recording | stop_request p50 | ms | 2.525 | 2.525 | 2.525 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 104 | 104 | 104 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 595.805 | 595.805 | 595.805 | 1 |
| records_list (after stop) | latency p50 | ms | 118.214 | 118.214 | 118.214 | 1 |
| records_list (after stop) | latency p95 | ms | 236.092 | 236.092 | 236.092 | 1 |
| records_list (after stop) | latency p99 | ms | 595.805 | 595.805 | 595.805 | 1 |
| records_list (before recording) | latency max | ms | 129.755 | 129.755 | 129.755 | 1 |
| records_list (before recording) | latency p50 | ms | 102.096 | 102.096 | 102.096 | 1 |
| records_list (before recording) | latency p95 | ms | 113.797 | 113.797 | 113.797 | 1 |
| records_list (before recording) | latency p99 | ms | 129.755 | 129.755 | 129.755 | 1 |
| records_list (recording) | latency max | ms | 612.762 | 612.762 | 612.762 | 1 |
| records_list (recording) | latency p50 | ms | 98.859 | 98.859 | 98.859 | 1 |
| records_list (recording) | latency p95 | ms | 109.687 | 109.687 | 109.687 | 1 |
| records_list (recording) | latency p99 | ms | 206.466 | 206.466 | 206.466 | 1 |
| schedule_add (after stop) | latency max | ms | 541.114 | 541.114 | 541.114 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.821 | 6.821 | 6.821 | 1 |
| schedule_add (after stop) | latency p95 | ms | 138.038 | 138.038 | 138.038 | 1 |
| schedule_add (after stop) | latency p99 | ms | 541.114 | 541.114 | 541.114 | 1 |
| schedule_add (before recording) | latency max | ms | 167.831 | 167.831 | 167.831 | 1 |
| schedule_add (before recording) | latency p50 | ms | 16.45 | 16.45 | 16.45 | 1 |
| schedule_add (before recording) | latency p95 | ms | 138.242 | 138.242 | 138.242 | 1 |
| schedule_add (before recording) | latency p99 | ms | 159.697 | 159.697 | 159.697 | 1 |
| schedule_add (recording) | latency max | ms | 617.47 | 617.47 | 617.47 | 1 |
| schedule_add (recording) | latency p50 | ms | 16.285 | 16.285 | 16.285 | 1 |
| schedule_add (recording) | latency p95 | ms | 137.889 | 137.889 | 137.889 | 1 |
| schedule_add (recording) | latency p99 | ms | 164.788 | 164.788 | 164.788 | 1 |
| whole_run | cgroup_peak | bytes | 1046134784 | 1046134784 | 1046134784 | 1 |
| whole_run | cpu_ms | ms | 141380 | 141380 | 141380 | 1 |
| whole_run | database_file_updates | count | 1433 | 1433 | 1433 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 500649984 | 500649984 | 500649984 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
