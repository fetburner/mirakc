# A-prime (aarch64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:52:18+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 6.51 | 6.51 | 6.51 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.171 | 2.171 | 2.171 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.545 | 4.545 | 4.545 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 6.51 | 6.51 | 6.51 | 1 |
| programs_by_service (before recording) | latency max | ms | 11.084 | 11.084 | 11.084 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.872 | 0.872 | 0.872 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.051 | 1.051 | 1.051 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 11.084 | 11.084 | 11.084 | 1 |
| programs_by_service (recording) | latency max | ms | 169.598 | 169.598 | 169.598 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.029 | 1.029 | 1.029 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.37 | 1.37 | 1.37 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.623 | 4.623 | 4.623 | 1 |
| record_by_id (after stop) | latency max | ms | 43.083 | 43.083 | 43.083 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.671 | 4.671 | 4.671 | 1 |
| record_by_id (after stop) | latency p95 | ms | 10.3 | 10.3 | 10.3 | 1 |
| record_by_id (after stop) | latency p99 | ms | 43.083 | 43.083 | 43.083 | 1 |
| record_by_id (before recording) | latency max | ms | 270.993 | 270.993 | 270.993 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.445 | 1.445 | 1.445 | 1 |
| record_by_id (before recording) | latency p95 | ms | 6.308 | 6.308 | 6.308 | 1 |
| record_by_id (before recording) | latency p99 | ms | 270.993 | 270.993 | 270.993 | 1 |
| record_by_id (recording) | latency max | ms | 575.248 | 575.248 | 575.248 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.517 | 1.517 | 1.517 | 1 |
| record_by_id (recording) | latency p95 | ms | 10.513 | 10.513 | 10.513 | 1 |
| record_by_id (recording) | latency p99 | ms | 221.677 | 221.677 | 221.677 | 1 |
| record_delete (recording) | latency max | ms | 253.571 | 253.571 | 253.571 | 1 |
| record_delete (recording) | latency p50 | ms | 4.515 | 4.515 | 4.515 | 1 |
| record_delete (recording) | latency p95 | ms | 97.479 | 97.479 | 97.479 | 1 |
| record_delete (recording) | latency p99 | ms | 253.571 | 253.571 | 253.571 | 1 |
| recording | cgroup_current max | bytes | 1177247744 | 1177247744 | 1177247744 | 1 |
| recording | cgroup_current p50 | bytes | 1105215488 | 1105215488 | 1105215488 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 187.42 | 187.42 | 187.42 | 1 |
| recording | start_delay p50 | ms | 21.192 | 21.192 | 21.192 | 1 |
| recording | start_request max | ms | 244.972 | 244.972 | 244.972 | 1 |
| recording | start_request p50 | ms | 18.48 | 18.48 | 18.48 | 1 |
| recording | stop_delay max | ms | 95.077 | 95.077 | 95.077 | 1 |
| recording | stop_delay p50 | ms | -7.833 | -7.833 | -7.833 | 1 |
| recording | stop_request max | ms | 104.817 | 104.817 | 104.817 | 1 |
| recording | stop_request p50 | ms | 1.714 | 1.714 | 1.714 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 223.97 | 223.97 | 223.97 | 1 |
| records_list (after stop) | latency p50 | ms | 128.005 | 128.005 | 128.005 | 1 |
| records_list (after stop) | latency p95 | ms | 166.367 | 166.367 | 166.367 | 1 |
| records_list (after stop) | latency p99 | ms | 223.97 | 223.97 | 223.97 | 1 |
| records_list (before recording) | latency max | ms | 166.064 | 166.064 | 166.064 | 1 |
| records_list (before recording) | latency p50 | ms | 120.773 | 120.773 | 120.773 | 1 |
| records_list (before recording) | latency p95 | ms | 146.195 | 146.195 | 146.195 | 1 |
| records_list (before recording) | latency p99 | ms | 166.064 | 166.064 | 166.064 | 1 |
| records_list (recording) | latency max | ms | 414.919 | 414.919 | 414.919 | 1 |
| records_list (recording) | latency p50 | ms | 122.208 | 122.208 | 122.208 | 1 |
| records_list (recording) | latency p95 | ms | 131.384 | 131.384 | 131.384 | 1 |
| records_list (recording) | latency p99 | ms | 234.165 | 234.165 | 234.165 | 1 |
| schedule_add (after stop) | latency max | ms | 223.966 | 223.966 | 223.966 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.677 | 6.677 | 6.677 | 1 |
| schedule_add (after stop) | latency p95 | ms | 105.115 | 105.115 | 105.115 | 1 |
| schedule_add (after stop) | latency p99 | ms | 223.966 | 223.966 | 223.966 | 1 |
| schedule_add (before recording) | latency max | ms | 207.556 | 207.556 | 207.556 | 1 |
| schedule_add (before recording) | latency p50 | ms | 5.365 | 5.365 | 5.365 | 1 |
| schedule_add (before recording) | latency p95 | ms | 97.606 | 97.606 | 97.606 | 1 |
| schedule_add (before recording) | latency p99 | ms | 130.1 | 130.1 | 130.1 | 1 |
| schedule_add (recording) | latency max | ms | 651.642 | 651.642 | 651.642 | 1 |
| schedule_add (recording) | latency p50 | ms | 5.179 | 5.179 | 5.179 | 1 |
| schedule_add (recording) | latency p95 | ms | 99.228 | 99.228 | 99.228 | 1 |
| schedule_add (recording) | latency p99 | ms | 183.957 | 183.957 | 183.957 | 1 |
| whole_run | cgroup_peak | bytes | 1223110656 | 1223110656 | 1223110656 | 1 |
| whole_run | cpu_ms | ms | 164800 | 164800 | 164800 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 623173632 | 623173632 | 623173632 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
