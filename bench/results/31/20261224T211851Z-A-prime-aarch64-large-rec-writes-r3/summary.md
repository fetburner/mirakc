# A-prime (aarch64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T21:18:51+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 23.194 | 23.194 | 23.194 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.6 | 4.6 | 4.6 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.848 | 13.848 | 13.848 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 23.194 | 23.194 | 23.194 | 1 |
| programs_by_service (before recording) | latency max | ms | 9.71 | 9.71 | 9.71 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.526 | 1.526 | 1.526 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 4.192 | 4.192 | 4.192 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 9.71 | 9.71 | 9.71 | 1 |
| programs_by_service (recording) | latency max | ms | 119.014 | 119.014 | 119.014 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.73 | 1.73 | 1.73 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.769 | 2.769 | 2.769 | 1 |
| programs_by_service (recording) | latency p99 | ms | 9.894 | 9.894 | 9.894 | 1 |
| record_by_id (after stop) | latency max | ms | 231.939 | 231.939 | 231.939 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.986 | 7.986 | 7.986 | 1 |
| record_by_id (after stop) | latency p95 | ms | 132.402 | 132.402 | 132.402 | 1 |
| record_by_id (after stop) | latency p99 | ms | 231.939 | 231.939 | 231.939 | 1 |
| record_by_id (before recording) | latency max | ms | 383.014 | 383.014 | 383.014 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.708 | 2.708 | 2.708 | 1 |
| record_by_id (before recording) | latency p95 | ms | 71.908 | 71.908 | 71.908 | 1 |
| record_by_id (before recording) | latency p99 | ms | 383.014 | 383.014 | 383.014 | 1 |
| record_by_id (recording) | latency max | ms | 1125.747 | 1125.747 | 1125.747 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.758 | 2.758 | 2.758 | 1 |
| record_by_id (recording) | latency p95 | ms | 62.17 | 62.17 | 62.17 | 1 |
| record_by_id (recording) | latency p99 | ms | 333.331 | 333.331 | 333.331 | 1 |
| record_delete (recording) | latency max | ms | 528.672 | 528.672 | 528.672 | 1 |
| record_delete (recording) | latency p50 | ms | 16.458 | 16.458 | 16.458 | 1 |
| record_delete (recording) | latency p95 | ms | 129.131 | 129.131 | 129.131 | 1 |
| record_delete (recording) | latency p99 | ms | 528.672 | 528.672 | 528.672 | 1 |
| recording | cgroup_current max | bytes | 1145626624 | 1145626624 | 1145626624 | 1 |
| recording | cgroup_current p50 | bytes | 1068478464 | 1068478464 | 1068478464 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 647516 | 647516 | 647516 | 1 |
| recording | packets p50 | packets | 639934 | 639934 | 639934 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 430.689 | 430.689 | 430.689 | 1 |
| recording | start_delay p50 | ms | 42.157 | 42.157 | 42.157 | 1 |
| recording | start_request max | ms | 527.034 | 527.034 | 527.034 | 1 |
| recording | start_request p50 | ms | 38.488 | 38.488 | 38.488 | 1 |
| recording | stop_delay max | ms | 88.893 | 88.893 | 88.893 | 1 |
| recording | stop_delay p50 | ms | -5.06 | -5.06 | -5.06 | 1 |
| recording | stop_request max | ms | 136.734 | 136.734 | 136.734 | 1 |
| recording | stop_request p50 | ms | 8.727 | 8.727 | 8.727 | 1 |
| recording | truncated_bytes max | bytes | 172 | 172 | 172 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 616.092 | 616.092 | 616.092 | 1 |
| records_list (after stop) | latency p50 | ms | 174.793 | 174.793 | 174.793 | 1 |
| records_list (after stop) | latency p95 | ms | 576.937 | 576.937 | 576.937 | 1 |
| records_list (after stop) | latency p99 | ms | 616.092 | 616.092 | 616.092 | 1 |
| records_list (before recording) | latency max | ms | 245.44 | 245.44 | 245.44 | 1 |
| records_list (before recording) | latency p50 | ms | 162.659 | 162.659 | 162.659 | 1 |
| records_list (before recording) | latency p95 | ms | 204.584 | 204.584 | 204.584 | 1 |
| records_list (before recording) | latency p99 | ms | 245.44 | 245.44 | 245.44 | 1 |
| records_list (recording) | latency max | ms | 762.524 | 762.524 | 762.524 | 1 |
| records_list (recording) | latency p50 | ms | 160.189 | 160.189 | 160.189 | 1 |
| records_list (recording) | latency p95 | ms | 172.936 | 172.936 | 172.936 | 1 |
| records_list (recording) | latency p99 | ms | 380.845 | 380.845 | 380.845 | 1 |
| schedule_add (after stop) | latency max | ms | 648.12 | 648.12 | 648.12 | 1 |
| schedule_add (after stop) | latency p50 | ms | 13.199 | 13.199 | 13.199 | 1 |
| schedule_add (after stop) | latency p95 | ms | 370.695 | 370.695 | 370.695 | 1 |
| schedule_add (after stop) | latency p99 | ms | 648.12 | 648.12 | 648.12 | 1 |
| schedule_add (before recording) | latency max | ms | 315.32 | 315.32 | 315.32 | 1 |
| schedule_add (before recording) | latency p50 | ms | 19.378 | 19.378 | 19.378 | 1 |
| schedule_add (before recording) | latency p95 | ms | 129.81 | 129.81 | 129.81 | 1 |
| schedule_add (before recording) | latency p99 | ms | 198.767 | 198.767 | 198.767 | 1 |
| schedule_add (recording) | latency max | ms | 1084.955 | 1084.955 | 1084.955 | 1 |
| schedule_add (recording) | latency p50 | ms | 16.74 | 16.74 | 16.74 | 1 |
| schedule_add (recording) | latency p95 | ms | 111.237 | 111.237 | 111.237 | 1 |
| schedule_add (recording) | latency p99 | ms | 408.95 | 408.95 | 408.95 | 1 |
| whole_run | cgroup_peak | bytes | 1198596096 | 1198596096 | 1198596096 | 1 |
| whole_run | cpu_ms | ms | 184660 | 184660 | 184660 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 597348352 | 597348352 | 597348352 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
