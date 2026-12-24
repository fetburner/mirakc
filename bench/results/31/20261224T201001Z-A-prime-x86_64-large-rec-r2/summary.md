# A-prime (x86_64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:10:01+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 13.072 | 13.072 | 13.072 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.005 | 7.005 | 7.005 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.494 | 12.494 | 12.494 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 13.072 | 13.072 | 13.072 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.798 | 2.798 | 2.798 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.36 | 1.36 | 1.36 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.483 | 2.483 | 2.483 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.798 | 2.798 | 2.798 | 1 |
| programs_by_service (recording) | latency max | ms | 67.849 | 67.849 | 67.849 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.63 | 1.63 | 1.63 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.681 | 2.681 | 2.681 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.539 | 4.539 | 4.539 | 1 |
| record_by_id (after stop) | latency max | ms | 29.399 | 29.399 | 29.399 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.149 | 10.149 | 10.149 | 1 |
| record_by_id (after stop) | latency p95 | ms | 17.935 | 17.935 | 17.935 | 1 |
| record_by_id (after stop) | latency p99 | ms | 29.399 | 29.399 | 29.399 | 1 |
| record_by_id (before recording) | latency max | ms | 35.024 | 35.024 | 35.024 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.238 | 3.238 | 3.238 | 1 |
| record_by_id (before recording) | latency p95 | ms | 14.537 | 14.537 | 14.537 | 1 |
| record_by_id (before recording) | latency p99 | ms | 35.024 | 35.024 | 35.024 | 1 |
| record_by_id (recording) | latency max | ms | 173.264 | 173.264 | 173.264 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.424 | 3.424 | 3.424 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.886 | 5.886 | 5.886 | 1 |
| record_by_id (recording) | latency p99 | ms | 59.567 | 59.567 | 59.567 | 1 |
| record_delete (recording) | latency max | ms | 422.077 | 422.077 | 422.077 | 1 |
| record_delete (recording) | latency p50 | ms | 18.131 | 18.131 | 18.131 | 1 |
| record_delete (recording) | latency p95 | ms | 199.838 | 199.838 | 199.838 | 1 |
| record_delete (recording) | latency p99 | ms | 422.077 | 422.077 | 422.077 | 1 |
| recording | cgroup_current max | bytes | 966590464 | 966590464 | 966590464 | 1 |
| recording | cgroup_current p50 | bytes | 914178048 | 914178048 | 914178048 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642636 | 642636 | 642636 | 1 |
| recording | packets p50 | packets | 639237 | 639237 | 639237 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 224.283 | 224.283 | 224.283 | 1 |
| recording | start_delay p50 | ms | 37.517 | 37.517 | 37.517 | 1 |
| recording | start_request max | ms | 207.802 | 207.802 | 207.802 | 1 |
| recording | start_request p50 | ms | 22.437 | 22.437 | 22.437 | 1 |
| recording | stop_delay max | ms | 46.035 | 46.035 | 46.035 | 1 |
| recording | stop_delay p50 | ms | -2.869 | -2.869 | -2.869 | 1 |
| recording | stop_request max | ms | 54.434 | 54.434 | 54.434 | 1 |
| recording | stop_request p50 | ms | 1.058 | 1.058 | 1.058 | 1 |
| recording | truncated_bytes max | bytes | 180 | 180 | 180 | 1 |
| recording | truncated_bytes p50 | bytes | 110 | 110 | 110 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 618.585 | 618.585 | 618.585 | 1 |
| records_list (after stop) | latency p50 | ms | 258.008 | 258.008 | 258.008 | 1 |
| records_list (after stop) | latency p95 | ms | 612.793 | 612.793 | 612.793 | 1 |
| records_list (after stop) | latency p99 | ms | 618.585 | 618.585 | 618.585 | 1 |
| records_list (before recording) | latency max | ms | 280.996 | 280.996 | 280.996 | 1 |
| records_list (before recording) | latency p50 | ms | 231.574 | 231.574 | 231.574 | 1 |
| records_list (before recording) | latency p95 | ms | 276.607 | 276.607 | 276.607 | 1 |
| records_list (before recording) | latency p99 | ms | 280.996 | 280.996 | 280.996 | 1 |
| records_list (recording) | latency max | ms | 362.205 | 362.205 | 362.205 | 1 |
| records_list (recording) | latency p50 | ms | 235.855 | 235.855 | 235.855 | 1 |
| records_list (recording) | latency p95 | ms | 277.392 | 277.392 | 277.392 | 1 |
| records_list (recording) | latency p99 | ms | 319.414 | 319.414 | 319.414 | 1 |
| whole_run | cgroup_peak | bytes | 991977472 | 991977472 | 991977472 | 1 |
| whole_run | cpu_ms | ms | 210480 | 210480 | 210480 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 404447232 | 404447232 | 404447232 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
