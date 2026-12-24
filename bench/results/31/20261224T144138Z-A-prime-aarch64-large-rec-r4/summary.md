# A-prime (aarch64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T14:41:38+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.538 | 10.538 | 10.538 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.203 | 6.203 | 6.203 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.909 | 9.909 | 9.909 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.538 | 10.538 | 10.538 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.556 | 3.556 | 3.556 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.306 | 1.306 | 1.306 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.772 | 1.772 | 1.772 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.556 | 3.556 | 3.556 | 1 |
| programs_by_service (recording) | latency max | ms | 7.171 | 7.171 | 7.171 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.53 | 1.53 | 1.53 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.188 | 2.188 | 2.188 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.863 | 2.863 | 2.863 | 1 |
| record_by_id (after stop) | latency max | ms | 119.944 | 119.944 | 119.944 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.044 | 7.044 | 7.044 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.101 | 14.101 | 14.101 | 1 |
| record_by_id (after stop) | latency p99 | ms | 119.944 | 119.944 | 119.944 | 1 |
| record_by_id (before recording) | latency max | ms | 207.077 | 207.077 | 207.077 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.437 | 2.437 | 2.437 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.182 | 3.182 | 3.182 | 1 |
| record_by_id (before recording) | latency p99 | ms | 207.077 | 207.077 | 207.077 | 1 |
| record_by_id (recording) | latency max | ms | 355.444 | 355.444 | 355.444 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.522 | 2.522 | 2.522 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.301 | 4.301 | 4.301 | 1 |
| record_by_id (recording) | latency p99 | ms | 194.877 | 194.877 | 194.877 | 1 |
| record_delete (recording) | latency max | ms | 171.566 | 171.566 | 171.566 | 1 |
| record_delete (recording) | latency p50 | ms | 14.031 | 14.031 | 14.031 | 1 |
| record_delete (recording) | latency p95 | ms | 119.001 | 119.001 | 119.001 | 1 |
| record_delete (recording) | latency p99 | ms | 171.566 | 171.566 | 171.566 | 1 |
| recording | cgroup_current max | bytes | 1129246720 | 1129246720 | 1129246720 | 1 |
| recording | cgroup_current p50 | bytes | 1125208064 | 1125208064 | 1125208064 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641241 | 641241 | 641241 | 1 |
| recording | packets p50 | packets | 639324 | 639324 | 639324 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 50.871 | 50.871 | 50.871 | 1 |
| recording | start_delay p50 | ms | 27.52 | 27.52 | 27.52 | 1 |
| recording | start_request max | ms | 128.658 | 128.658 | 128.658 | 1 |
| recording | start_request p50 | ms | 25.139 | 25.139 | 25.139 | 1 |
| recording | stop_delay max | ms | 107.295 | 107.295 | 107.295 | 1 |
| recording | stop_delay p50 | ms | -2.329 | -2.329 | -2.329 | 1 |
| recording | stop_request max | ms | 155.467 | 155.467 | 155.467 | 1 |
| recording | stop_request p50 | ms | 1.158 | 1.158 | 1.158 | 1 |
| recording | truncated_bytes max | bytes | 164 | 164 | 164 | 1 |
| recording | truncated_bytes p50 | bytes | 72 | 72 | 72 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 424.325 | 424.325 | 424.325 | 1 |
| records_list (after stop) | latency p50 | ms | 165.831 | 165.831 | 165.831 | 1 |
| records_list (after stop) | latency p95 | ms | 193.762 | 193.762 | 193.762 | 1 |
| records_list (after stop) | latency p99 | ms | 424.325 | 424.325 | 424.325 | 1 |
| records_list (before recording) | latency max | ms | 196.278 | 196.278 | 196.278 | 1 |
| records_list (before recording) | latency p50 | ms | 148.512 | 148.512 | 148.512 | 1 |
| records_list (before recording) | latency p95 | ms | 159.803 | 159.803 | 159.803 | 1 |
| records_list (before recording) | latency p99 | ms | 196.278 | 196.278 | 196.278 | 1 |
| records_list (recording) | latency max | ms | 929.183 | 929.183 | 929.183 | 1 |
| records_list (recording) | latency p50 | ms | 148.564 | 148.564 | 148.564 | 1 |
| records_list (recording) | latency p95 | ms | 156.352 | 156.352 | 156.352 | 1 |
| records_list (recording) | latency p99 | ms | 208.239 | 208.239 | 208.239 | 1 |
| whole_run | cgroup_peak | bytes | 1187868672 | 1187868672 | 1187868672 | 1 |
| whole_run | cpu_ms | ms | 171700 | 171700 | 171700 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 603795456 | 603795456 | 603795456 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
