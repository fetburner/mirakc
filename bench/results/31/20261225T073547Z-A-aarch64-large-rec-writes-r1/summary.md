# A (aarch64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T07:35:48+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 6.233 | 6.233 | 6.233 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.02 | 2.02 | 2.02 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.444 | 4.444 | 4.444 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 6.233 | 6.233 | 6.233 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.277 | 1.277 | 1.277 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.982 | 0.982 | 0.982 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.224 | 1.224 | 1.224 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.277 | 1.277 | 1.277 | 1 |
| programs_by_service (recording) | latency max | ms | 159.932 | 159.932 | 159.932 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.137 | 1.137 | 1.137 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.518 | 1.518 | 1.518 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.288 | 4.288 | 4.288 | 1 |
| record_by_id (after stop) | latency max | ms | 236.702 | 236.702 | 236.702 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.066 | 5.066 | 5.066 | 1 |
| record_by_id (after stop) | latency p95 | ms | 218.626 | 218.626 | 218.626 | 1 |
| record_by_id (after stop) | latency p99 | ms | 236.702 | 236.702 | 236.702 | 1 |
| record_by_id (before recording) | latency max | ms | 188.462 | 188.462 | 188.462 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.369 | 1.369 | 1.369 | 1 |
| record_by_id (before recording) | latency p95 | ms | 150.189 | 150.189 | 150.189 | 1 |
| record_by_id (before recording) | latency p99 | ms | 188.462 | 188.462 | 188.462 | 1 |
| record_by_id (recording) | latency max | ms | 283.701 | 283.701 | 283.701 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.399 | 1.399 | 1.399 | 1 |
| record_by_id (recording) | latency p95 | ms | 33.082 | 33.082 | 33.082 | 1 |
| record_by_id (recording) | latency p99 | ms | 123.8 | 123.8 | 123.8 | 1 |
| record_delete (recording) | latency max | ms | 462.694 | 462.694 | 462.694 | 1 |
| record_delete (recording) | latency p50 | ms | 9.442 | 9.442 | 9.442 | 1 |
| record_delete (recording) | latency p95 | ms | 313.09 | 313.09 | 313.09 | 1 |
| record_delete (recording) | latency p99 | ms | 462.694 | 462.694 | 462.694 | 1 |
| recording | cgroup_current max | bytes | 836050944 | 836050944 | 836050944 | 1 |
| recording | cgroup_current p50 | bytes | 826679296 | 826679296 | 826679296 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641067 | 641067 | 641067 | 1 |
| recording | packets p50 | packets | 638191 | 638191 | 638191 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 181.884 | 181.884 | 181.884 | 1 |
| recording | start_delay p50 | ms | 14.215 | 14.215 | 14.215 | 1 |
| recording | start_request max | ms | 174.438 | 174.438 | 174.438 | 1 |
| recording | start_request p50 | ms | 6.991 | 6.991 | 6.991 | 1 |
| recording | stop_delay max | ms | 280.507 | 280.507 | 280.507 | 1 |
| recording | stop_delay p50 | ms | -7.286 | -7.286 | -7.286 | 1 |
| recording | stop_request max | ms | 299.237 | 299.237 | 299.237 | 1 |
| recording | stop_request p50 | ms | 0.325 | 0.325 | 0.325 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 108 | 108 | 108 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 656.54 | 656.54 | 656.54 | 1 |
| records_list (after stop) | latency p50 | ms | 334.185 | 334.185 | 334.185 | 1 |
| records_list (after stop) | latency p95 | ms | 619.279 | 619.279 | 619.279 | 1 |
| records_list (after stop) | latency p99 | ms | 656.54 | 656.54 | 656.54 | 1 |
| records_list (before recording) | latency max | ms | 413.828 | 413.828 | 413.828 | 1 |
| records_list (before recording) | latency p50 | ms | 327.571 | 327.571 | 327.571 | 1 |
| records_list (before recording) | latency p95 | ms | 370.731 | 370.731 | 370.731 | 1 |
| records_list (before recording) | latency p99 | ms | 413.828 | 413.828 | 413.828 | 1 |
| records_list (recording) | latency max | ms | 501.807 | 501.807 | 501.807 | 1 |
| records_list (recording) | latency p50 | ms | 333.319 | 333.319 | 333.319 | 1 |
| records_list (recording) | latency p95 | ms | 368.101 | 368.101 | 368.101 | 1 |
| records_list (recording) | latency p99 | ms | 403.492 | 403.492 | 403.492 | 1 |
| schedule_add (after stop) | latency max | ms | 355.223 | 355.223 | 355.223 | 1 |
| schedule_add (after stop) | latency p50 | ms | 111.452 | 111.452 | 111.452 | 1 |
| schedule_add (after stop) | latency p95 | ms | 310.785 | 310.785 | 310.785 | 1 |
| schedule_add (after stop) | latency p99 | ms | 355.223 | 355.223 | 355.223 | 1 |
| schedule_add (before recording) | latency max | ms | 444.66 | 444.66 | 444.66 | 1 |
| schedule_add (before recording) | latency p50 | ms | 49.523 | 49.523 | 49.523 | 1 |
| schedule_add (before recording) | latency p95 | ms | 194.063 | 194.063 | 194.063 | 1 |
| schedule_add (before recording) | latency p99 | ms | 301.145 | 301.145 | 301.145 | 1 |
| schedule_add (recording) | latency max | ms | 355.902 | 355.902 | 355.902 | 1 |
| schedule_add (recording) | latency p50 | ms | 54.568 | 54.568 | 54.568 | 1 |
| schedule_add (recording) | latency p95 | ms | 201.248 | 201.248 | 201.248 | 1 |
| schedule_add (recording) | latency p99 | ms | 303.846 | 303.846 | 303.846 | 1 |
| whole_run | cgroup_peak | bytes | 875974656 | 875974656 | 875974656 | 1 |
| whole_run | cpu_ms | ms | 241580 | 241580 | 241580 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 311808000 | 311808000 | 311808000 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
