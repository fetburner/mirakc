# A-prime (x86_64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T06:40:09+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 8.575 | 8.575 | 8.575 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.001 | 3.001 | 3.001 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 8.493 | 8.493 | 8.493 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 8.575 | 8.575 | 8.575 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.291 | 3.291 | 3.291 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.146 | 1.146 | 1.146 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.768 | 1.768 | 1.768 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.291 | 3.291 | 3.291 | 1 |
| programs_by_service (recording) | latency max | ms | 9.755 | 9.755 | 9.755 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.315 | 1.315 | 1.315 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.877 | 1.877 | 1.877 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.355 | 3.355 | 3.355 | 1 |
| record_by_id (after stop) | latency max | ms | 1233.086 | 1233.086 | 1233.086 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.352 | 7.352 | 7.352 | 1 |
| record_by_id (after stop) | latency p95 | ms | 64.271 | 64.271 | 64.271 | 1 |
| record_by_id (after stop) | latency p99 | ms | 1233.086 | 1233.086 | 1233.086 | 1 |
| record_by_id (before recording) | latency max | ms | 231.532 | 231.532 | 231.532 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.043 | 2.043 | 2.043 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.11 | 3.11 | 3.11 | 1 |
| record_by_id (before recording) | latency p99 | ms | 231.532 | 231.532 | 231.532 | 1 |
| record_by_id (recording) | latency max | ms | 1090.348 | 1090.348 | 1090.348 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.203 | 2.203 | 2.203 | 1 |
| record_by_id (recording) | latency p95 | ms | 17.213 | 17.213 | 17.213 | 1 |
| record_by_id (recording) | latency p99 | ms | 357.197 | 357.197 | 357.197 | 1 |
| record_delete (recording) | latency max | ms | 1101.654 | 1101.654 | 1101.654 | 1 |
| record_delete (recording) | latency p50 | ms | 27.332 | 27.332 | 27.332 | 1 |
| record_delete (recording) | latency p95 | ms | 318.138 | 318.138 | 318.138 | 1 |
| record_delete (recording) | latency p99 | ms | 1101.654 | 1101.654 | 1101.654 | 1 |
| recording | cgroup_current max | bytes | 1205313536 | 1205313536 | 1205313536 | 1 |
| recording | cgroup_current p50 | bytes | 1158557696 | 1158557696 | 1158557696 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 643856 | 643856 | 643856 | 1 |
| recording | packets p50 | packets | 639498.5 | 639498.5 | 639498.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 546.433 | 546.433 | 546.433 | 1 |
| recording | start_delay p50 | ms | 32.342 | 32.342 | 32.342 | 1 |
| recording | start_request max | ms | 600.94 | 600.94 | 600.94 | 1 |
| recording | start_request p50 | ms | 23.892 | 23.892 | 23.892 | 1 |
| recording | stop_delay max | ms | 98.328 | 98.328 | 98.328 | 1 |
| recording | stop_delay p50 | ms | -1.912 | -1.912 | -1.912 | 1 |
| recording | stop_request max | ms | 110.561 | 110.561 | 110.561 | 1 |
| recording | stop_request p50 | ms | 0.273 | 0.273 | 0.273 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 82 | 82 | 82 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 421.242 | 421.242 | 421.242 | 1 |
| records_list (after stop) | latency p50 | ms | 212.358 | 212.358 | 212.358 | 1 |
| records_list (after stop) | latency p95 | ms | 364.524 | 364.524 | 364.524 | 1 |
| records_list (after stop) | latency p99 | ms | 421.242 | 421.242 | 421.242 | 1 |
| records_list (before recording) | latency max | ms | 410.773 | 410.773 | 410.773 | 1 |
| records_list (before recording) | latency p50 | ms | 196.128 | 196.128 | 196.128 | 1 |
| records_list (before recording) | latency p95 | ms | 226.094 | 226.094 | 226.094 | 1 |
| records_list (before recording) | latency p99 | ms | 410.773 | 410.773 | 410.773 | 1 |
| records_list (recording) | latency max | ms | 752.157 | 752.157 | 752.157 | 1 |
| records_list (recording) | latency p50 | ms | 196.181 | 196.181 | 196.181 | 1 |
| records_list (recording) | latency p95 | ms | 226.616 | 226.616 | 226.616 | 1 |
| records_list (recording) | latency p99 | ms | 372.772 | 372.772 | 372.772 | 1 |
| whole_run | cgroup_peak | bytes | 1263341568 | 1263341568 | 1263341568 | 1 |
| whole_run | cpu_ms | ms | 190340 | 190340 | 190340 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 662192128 | 662192128 | 662192128 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
