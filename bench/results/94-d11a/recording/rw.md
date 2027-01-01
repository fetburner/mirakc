# rw (x86_64)

- binary: mirakc 4.0.0-dev.0 fd518d57fd5a81898e58d2e967c17c553bfc8d26
- started at: 2027-01-01T22:59:00+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 3 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 3 |
| programs_by_service (after stop) | latency max | ms | 6.877 | 6.588 | 8.962 | 3 |
| programs_by_service (after stop) | latency p50 | ms | 3.142 | 3.11 | 3.693 | 3 |
| programs_by_service (after stop) | latency p95 | ms | 6.785 | 6.447 | 7.757 | 3 |
| programs_by_service (after stop) | latency p99 | ms | 6.877 | 6.588 | 8.962 | 3 |
| programs_by_service (before recording) | latency max | ms | 12.468 | 8.663 | 12.73 | 3 |
| programs_by_service (before recording) | latency p50 | ms | 1.511 | 1.51 | 1.617 | 3 |
| programs_by_service (before recording) | latency p95 | ms | 2.138 | 1.913 | 2.205 | 3 |
| programs_by_service (before recording) | latency p99 | ms | 5.302 | 4.996 | 5.353 | 3 |
| programs_by_service (recording) | latency max | ms | 28.635 | 10.897 | 29.1 | 3 |
| programs_by_service (recording) | latency p50 | ms | 1.509 | 1.472 | 1.614 | 3 |
| programs_by_service (recording) | latency p95 | ms | 2.075 | 1.909 | 2.431 | 3 |
| programs_by_service (recording) | latency p99 | ms | 6.412 | 4.028 | 11.984 | 3 |
| record_by_id (after stop) | latency max | ms | 15.246 | 14.322 | 16.825 | 3 |
| record_by_id (after stop) | latency p50 | ms | 4.585 | 3.695 | 5.954 | 3 |
| record_by_id (after stop) | latency p95 | ms | 7.533 | 6.515 | 11.391 | 3 |
| record_by_id (after stop) | latency p99 | ms | 15.246 | 14.322 | 16.825 | 3 |
| record_by_id (before recording) | latency max | ms | 22.96 | 21.611 | 34.721 | 3 |
| record_by_id (before recording) | latency p50 | ms | 1.44 | 1.426 | 1.533 | 3 |
| record_by_id (before recording) | latency p95 | ms | 2.044 | 1.974 | 2.41 | 3 |
| record_by_id (before recording) | latency p99 | ms | 16.266 | 4.417 | 17.964 | 3 |
| record_by_id (recording) | latency max | ms | 35.255 | 16.798 | 38.84 | 3 |
| record_by_id (recording) | latency p50 | ms | 1.46 | 1.336 | 1.532 | 3 |
| record_by_id (recording) | latency p95 | ms | 2.187 | 1.897 | 2.42 | 3 |
| record_by_id (recording) | latency p99 | ms | 15.796 | 8.412 | 22.728 | 3 |
| record_delete (recording) | latency max | ms | 24.909 | 18.853 | 33.53 | 3 |
| record_delete (recording) | latency p50 | ms | 2.853 | 2.766 | 3.284 | 3 |
| record_delete (recording) | latency p95 | ms | 9.199 | 8.865 | 19.09 | 3 |
| record_delete (recording) | latency p99 | ms | 24.909 | 18.853 | 33.53 | 3 |
| recording | cgroup_current max | bytes | 287244288 | 268742656 | 290885632 | 3 |
| recording | cgroup_current p50 | bytes | 286236672 | 267890688 | 289656832 | 3 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 3 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 3 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 3 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 3 |
| recording | packets max | packets | 212817 | 212817 | 213166 | 3 |
| recording | packets p50 | packets | 212817 | 212643 | 212817 | 3 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 3 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 3 |
| recording | start_delay max | ms | 32.349 | 31.086 | 41.94 | 3 |
| recording | start_delay p50 | ms | 27.36 | 25.915 | 30.134 | 3 |
| recording | start_request max | ms | 16.551 | 12.404 | 33.261 | 3 |
| recording | start_request p50 | ms | 8.125 | 7.914 | 9.314 | 3 |
| recording | stop_delay max | ms | 0.458 | -0.452 | 3.404 | 3 |
| recording | stop_delay p50 | ms | -8.08 | -10.009 | -6.839 | 3 |
| recording | stop_request max | ms | 3.524 | 1.91 | 5.896 | 3 |
| recording | stop_request p50 | ms | 1.174 | 0.685 | 1.6 | 3 |
| recording | truncated_bytes max | bytes | 132 | 132 | 132 | 3 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 132 | 3 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 3 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 3 |
| records_list (after stop) | latency max | ms | 22.187 | 21.16 | 23.57 | 3 |
| records_list (after stop) | latency p50 | ms | 15.526 | 15.049 | 15.965 | 3 |
| records_list (after stop) | latency p95 | ms | 20.219 | 20.08 | 21.159 | 3 |
| records_list (after stop) | latency p99 | ms | 22.187 | 21.16 | 23.57 | 3 |
| records_list (before recording) | latency max | ms | 27.279 | 19.651 | 32.486 | 3 |
| records_list (before recording) | latency p50 | ms | 11.577 | 11.503 | 12.441 | 3 |
| records_list (before recording) | latency p95 | ms | 14.938 | 14.286 | 16.028 | 3 |
| records_list (before recording) | latency p99 | ms | 18.947 | 16.866 | 21.842 | 3 |
| records_list (recording) | latency max | ms | 40.267 | 30.027 | 51.119 | 3 |
| records_list (recording) | latency p50 | ms | 11.475 | 11.116 | 12.397 | 3 |
| records_list (recording) | latency p95 | ms | 14.983 | 14.061 | 15.739 | 3 |
| records_list (recording) | latency p99 | ms | 20.717 | 18.933 | 24.792 | 3 |
| whole_run | cgroup_peak | bytes | 310620160 | 292143104 | 314241024 | 3 |
| whole_run | cpu_ms | ms | 19840 | 19570 | 20710 | 3 |
| whole_run | database_file_updates | count | 0 | 0 | 0 | 3 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 3 |
| whole_run | epg_updates | count | 10 | 10 | 10 | 3 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 3 |
| whole_run | peak_rss | bytes | 107753472 | 89157632 | 110657536 | 3 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
