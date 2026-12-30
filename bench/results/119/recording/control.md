# d3-readers0 (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T21:10:19+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 3 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 3 |
| programs_by_service (after stop) | latency max | ms | 6.702 | 3.936 | 24.303 | 3 |
| programs_by_service (after stop) | latency p50 | ms | 2.683 | 2.614 | 3.127 | 3 |
| programs_by_service (after stop) | latency p95 | ms | 6.702 | 3.698 | 7.626 | 3 |
| programs_by_service (after stop) | latency p99 | ms | 6.702 | 3.936 | 24.303 | 3 |
| programs_by_service (before recording) | latency max | ms | 7.347 | 7.314 | 22.765 | 3 |
| programs_by_service (before recording) | latency p50 | ms | 1.239 | 1.13 | 1.248 | 3 |
| programs_by_service (before recording) | latency p95 | ms | 1.681 | 1.533 | 1.732 | 3 |
| programs_by_service (before recording) | latency p99 | ms | 3.997 | 2.074 | 4.657 | 3 |
| programs_by_service (recording) | latency max | ms | 21.657 | 8.005 | 29.967 | 3 |
| programs_by_service (recording) | latency p50 | ms | 1.204 | 1.196 | 1.23 | 3 |
| programs_by_service (recording) | latency p95 | ms | 1.669 | 1.66 | 1.739 | 3 |
| programs_by_service (recording) | latency p99 | ms | 6.006 | 4.016 | 6.445 | 3 |
| record_by_id (after stop) | latency max | ms | 10.887 | 7.782 | 14.54 | 3 |
| record_by_id (after stop) | latency p50 | ms | 4.036 | 3.933 | 4.64 | 3 |
| record_by_id (after stop) | latency p95 | ms | 10.887 | 6.18 | 13.662 | 3 |
| record_by_id (after stop) | latency p99 | ms | 10.887 | 7.782 | 14.54 | 3 |
| record_by_id (before recording) | latency max | ms | 16.704 | 10.203 | 20.952 | 3 |
| record_by_id (before recording) | latency p50 | ms | 1.194 | 1.047 | 1.236 | 3 |
| record_by_id (before recording) | latency p95 | ms | 1.842 | 1.55 | 1.848 | 3 |
| record_by_id (before recording) | latency p99 | ms | 3.823 | 3.613 | 5.922 | 3 |
| record_by_id (recording) | latency max | ms | 38.224 | 37.453 | 285.338 | 3 |
| record_by_id (recording) | latency p50 | ms | 1.192 | 1.173 | 1.245 | 3 |
| record_by_id (recording) | latency p95 | ms | 1.773 | 1.725 | 1.916 | 3 |
| record_by_id (recording) | latency p99 | ms | 11.947 | 5.566 | 11.985 | 3 |
| record_delete (recording) | latency max | ms | 24.25 | 18.984 | 257.336 | 3 |
| record_delete (recording) | latency p50 | ms | 2.083 | 1.931 | 2.089 | 3 |
| record_delete (recording) | latency p95 | ms | 21.282 | 12.123 | 116.038 | 3 |
| record_delete (recording) | latency p99 | ms | 24.25 | 18.984 | 257.336 | 3 |
| recording | cgroup_current max | bytes | 252006400 | 251928576 | 252612608 | 3 |
| recording | cgroup_current p50 | bytes | 250957824 | 250834944 | 251027456 | 3 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 3 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 3 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 3 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 3 |
| recording | packets max | packets | 212817 | 212817 | 212992 | 3 |
| recording | packets p50 | packets | 212643 | 212643 | 212817 | 3 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 3 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 3 |
| recording | start_delay max | ms | 32.247 | 31.958 | 33.891 | 3 |
| recording | start_delay p50 | ms | 25.853 | 25.563 | 27.372 | 3 |
| recording | start_request max | ms | 23.564 | 13.964 | 27.745 | 3 |
| recording | start_request p50 | ms | 6.842 | 6.411 | 7.063 | 3 |
| recording | stop_delay max | ms | 5.963 | -1.614 | 6.755 | 3 |
| recording | stop_delay p50 | ms | -8.093 | -8.991 | -6.163 | 3 |
| recording | stop_request max | ms | 6.902 | 1.787 | 13.112 | 3 |
| recording | stop_request p50 | ms | 0.81 | 0.745 | 1.014 | 3 |
| recording | truncated_bytes max | bytes | 132 | 132 | 132 | 3 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 132 | 3 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 3 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 3 |
| records_list (after stop) | latency max | ms | 18.694 | 16.276 | 27.821 | 3 |
| records_list (after stop) | latency p50 | ms | 14.549 | 13.116 | 15.169 | 3 |
| records_list (after stop) | latency p95 | ms | 18.694 | 15.399 | 18.951 | 3 |
| records_list (after stop) | latency p99 | ms | 18.694 | 16.276 | 27.821 | 3 |
| records_list (before recording) | latency max | ms | 26.17 | 23.739 | 97.018 | 3 |
| records_list (before recording) | latency p50 | ms | 10.216 | 9.695 | 10.254 | 3 |
| records_list (before recording) | latency p95 | ms | 14.367 | 12.952 | 14.804 | 3 |
| records_list (before recording) | latency p99 | ms | 17.467 | 14.566 | 25.709 | 3 |
| records_list (recording) | latency max | ms | 157.428 | 148.055 | 254.841 | 3 |
| records_list (recording) | latency p50 | ms | 10.249 | 10.202 | 10.252 | 3 |
| records_list (recording) | latency p95 | ms | 13.826 | 13.617 | 14.251 | 3 |
| records_list (recording) | latency p99 | ms | 23.875 | 18.034 | 25.654 | 3 |
| whole_run | cgroup_peak | bytes | 275611648 | 275218432 | 275742720 | 3 |
| whole_run | cpu_ms | ms | 17480 | 17460 | 17500 | 3 |
| whole_run | database_file_updates | count | 1 | 1 | 1 | 3 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 3 |
| whole_run | epg_updates | count | 10 | 10 | 11 | 3 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 3 |
| whole_run | peak_rss | bytes | 70811648 | 70770688 | 71667712 | 3 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
