# A-prime (x86_64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T13:37:13+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 24.151 | 24.151 | 24.151 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.417 | 4.417 | 4.417 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.435 | 13.435 | 13.435 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 24.151 | 24.151 | 24.151 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.197 | 3.197 | 3.197 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.315 | 1.315 | 1.315 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.21 | 2.21 | 2.21 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.197 | 3.197 | 3.197 | 1 |
| programs_by_service (recording) | latency max | ms | 65.778 | 65.778 | 65.778 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.632 | 1.632 | 1.632 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.805 | 2.805 | 2.805 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.917 | 3.917 | 3.917 | 1 |
| record_by_id (after stop) | latency max | ms | 33.838 | 33.838 | 33.838 | 1 |
| record_by_id (after stop) | latency p50 | ms | 9.647 | 9.647 | 9.647 | 1 |
| record_by_id (after stop) | latency p95 | ms | 32.233 | 32.233 | 32.233 | 1 |
| record_by_id (after stop) | latency p99 | ms | 33.838 | 33.838 | 33.838 | 1 |
| record_by_id (before recording) | latency max | ms | 79.631 | 79.631 | 79.631 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.199 | 3.199 | 3.199 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.335 | 4.335 | 4.335 | 1 |
| record_by_id (before recording) | latency p99 | ms | 79.631 | 79.631 | 79.631 | 1 |
| record_by_id (recording) | latency max | ms | 302.719 | 302.719 | 302.719 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.547 | 3.547 | 3.547 | 1 |
| record_by_id (recording) | latency p95 | ms | 8.547 | 8.547 | 8.547 | 1 |
| record_by_id (recording) | latency p99 | ms | 83.512 | 83.512 | 83.512 | 1 |
| record_delete (recording) | latency max | ms | 215.124 | 215.124 | 215.124 | 1 |
| record_delete (recording) | latency p50 | ms | 13.752 | 13.752 | 13.752 | 1 |
| record_delete (recording) | latency p95 | ms | 159.283 | 159.283 | 159.283 | 1 |
| record_delete (recording) | latency p99 | ms | 215.124 | 215.124 | 215.124 | 1 |
| recording | cgroup_current max | bytes | 1012252672 | 1012252672 | 1012252672 | 1 |
| recording | cgroup_current p50 | bytes | 979738624 | 979738624 | 979738624 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644204 | 644204 | 644204 | 1 |
| recording | packets p50 | packets | 639672.5 | 639672.5 | 639672.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 278.62 | 278.62 | 278.62 | 1 |
| recording | start_delay p50 | ms | 35.613 | 35.613 | 35.613 | 1 |
| recording | start_request max | ms | 258.318 | 258.318 | 258.318 | 1 |
| recording | start_request p50 | ms | 18.644 | 18.644 | 18.644 | 1 |
| recording | stop_delay max | ms | 89.264 | 89.264 | 89.264 | 1 |
| recording | stop_delay p50 | ms | -8.841 | -8.841 | -8.841 | 1 |
| recording | stop_request max | ms | 209.416 | 209.416 | 209.416 | 1 |
| recording | stop_request p50 | ms | 0.755 | 0.755 | 0.755 | 1 |
| recording | truncated_bytes max | bytes | 176 | 176 | 176 | 1 |
| recording | truncated_bytes p50 | bytes | 74 | 74 | 74 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 558.67 | 558.67 | 558.67 | 1 |
| records_list (after stop) | latency p50 | ms | 253.235 | 253.235 | 253.235 | 1 |
| records_list (after stop) | latency p95 | ms | 502.93 | 502.93 | 502.93 | 1 |
| records_list (after stop) | latency p99 | ms | 558.67 | 558.67 | 558.67 | 1 |
| records_list (before recording) | latency max | ms | 324.323 | 324.323 | 324.323 | 1 |
| records_list (before recording) | latency p50 | ms | 225.972 | 225.972 | 225.972 | 1 |
| records_list (before recording) | latency p95 | ms | 258.386 | 258.386 | 258.386 | 1 |
| records_list (before recording) | latency p99 | ms | 324.323 | 324.323 | 324.323 | 1 |
| records_list (recording) | latency max | ms | 377.265 | 377.265 | 377.265 | 1 |
| records_list (recording) | latency p50 | ms | 234.952 | 234.952 | 234.952 | 1 |
| records_list (recording) | latency p95 | ms | 277.55 | 277.55 | 277.55 | 1 |
| records_list (recording) | latency p99 | ms | 318.576 | 318.576 | 318.576 | 1 |
| whole_run | cgroup_peak | bytes | 1077415936 | 1077415936 | 1077415936 | 1 |
| whole_run | cpu_ms | ms | 208870 | 208870 | 208870 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 479121408 | 479121408 | 479121408 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
