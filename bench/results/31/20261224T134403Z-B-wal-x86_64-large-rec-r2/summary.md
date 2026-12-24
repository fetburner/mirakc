# B-wal (x86_64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:44:03+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 200.031 | 200.031 | 200.031 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.635 | 7.635 | 7.635 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 17.468 | 17.468 | 17.468 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 200.031 | 200.031 | 200.031 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.393 | 3.393 | 3.393 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.634 | 1.634 | 1.634 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.76 | 2.76 | 2.76 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.393 | 3.393 | 3.393 | 1 |
| programs_by_service (recording) | latency max | ms | 10.279 | 10.279 | 10.279 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.832 | 1.832 | 1.832 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.435 | 3.435 | 3.435 | 1 |
| programs_by_service (recording) | latency p99 | ms | 5.034 | 5.034 | 5.034 | 1 |
| record_by_id (after stop) | latency max | ms | 19.162 | 19.162 | 19.162 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.952 | 10.952 | 10.952 | 1 |
| record_by_id (after stop) | latency p95 | ms | 17.369 | 17.369 | 17.369 | 1 |
| record_by_id (after stop) | latency p99 | ms | 19.162 | 19.162 | 19.162 | 1 |
| record_by_id (before recording) | latency max | ms | 61.956 | 61.956 | 61.956 | 1 |
| record_by_id (before recording) | latency p50 | ms | 4.528 | 4.528 | 4.528 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.841 | 5.841 | 5.841 | 1 |
| record_by_id (before recording) | latency p99 | ms | 61.956 | 61.956 | 61.956 | 1 |
| record_by_id (recording) | latency max | ms | 285.542 | 285.542 | 285.542 | 1 |
| record_by_id (recording) | latency p50 | ms | 4.758 | 4.758 | 4.758 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.697 | 6.697 | 6.697 | 1 |
| record_by_id (recording) | latency p99 | ms | 24.995 | 24.995 | 24.995 | 1 |
| record_delete (recording) | latency max | ms | 191.669 | 191.669 | 191.669 | 1 |
| record_delete (recording) | latency p50 | ms | 8.211 | 8.211 | 8.211 | 1 |
| record_delete (recording) | latency p95 | ms | 92.538 | 92.538 | 92.538 | 1 |
| record_delete (recording) | latency p99 | ms | 191.669 | 191.669 | 191.669 | 1 |
| recording | cgroup_current max | bytes | 1050562560 | 1050562560 | 1050562560 | 1 |
| recording | cgroup_current p50 | bytes | 990158848 | 990158848 | 990158848 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640893 | 640893 | 640893 | 1 |
| recording | packets p50 | packets | 638888.5 | 638888.5 | 638888.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 147.779 | 147.779 | 147.779 | 1 |
| recording | start_delay p50 | ms | 40.034 | 40.034 | 40.034 | 1 |
| recording | start_request max | ms | 191.479 | 191.479 | 191.479 | 1 |
| recording | start_request p50 | ms | 6.128 | 6.128 | 6.128 | 1 |
| recording | stop_delay max | ms | 16.874 | 16.874 | 16.874 | 1 |
| recording | stop_delay p50 | ms | -5.117 | -5.117 | -5.117 | 1 |
| recording | stop_request max | ms | 31.631 | 31.631 | 31.631 | 1 |
| recording | stop_request p50 | ms | 1.717 | 1.717 | 1.717 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 104 | 104 | 104 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 361.955 | 361.955 | 361.955 | 1 |
| records_list (after stop) | latency p50 | ms | 170.773 | 170.773 | 170.773 | 1 |
| records_list (after stop) | latency p95 | ms | 340.632 | 340.632 | 340.632 | 1 |
| records_list (after stop) | latency p99 | ms | 361.955 | 361.955 | 361.955 | 1 |
| records_list (before recording) | latency max | ms | 225.549 | 225.549 | 225.549 | 1 |
| records_list (before recording) | latency p50 | ms | 148.87 | 148.87 | 148.87 | 1 |
| records_list (before recording) | latency p95 | ms | 161.07 | 161.07 | 161.07 | 1 |
| records_list (before recording) | latency p99 | ms | 225.549 | 225.549 | 225.549 | 1 |
| records_list (recording) | latency max | ms | 236.5 | 236.5 | 236.5 | 1 |
| records_list (recording) | latency p50 | ms | 147.886 | 147.886 | 147.886 | 1 |
| records_list (recording) | latency p95 | ms | 169.136 | 169.136 | 169.136 | 1 |
| records_list (recording) | latency p99 | ms | 222.985 | 222.985 | 222.985 | 1 |
| whole_run | cgroup_peak | bytes | 1105469440 | 1105469440 | 1105469440 | 1 |
| whole_run | cpu_ms | ms | 158910 | 158910 | 158910 | 1 |
| whole_run | database_file_updates | count | 8 | 8 | 8 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 558903296 | 558903296 | 558903296 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
