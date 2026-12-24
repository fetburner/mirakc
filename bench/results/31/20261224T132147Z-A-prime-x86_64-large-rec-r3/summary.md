# A-prime (x86_64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T13:21:47+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 97.545 | 97.545 | 97.545 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.615 | 2.615 | 2.615 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.636 | 10.636 | 10.636 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 97.545 | 97.545 | 97.545 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.666 | 3.666 | 3.666 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.016 | 1.016 | 1.016 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.722 | 1.722 | 1.722 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.666 | 3.666 | 3.666 | 1 |
| programs_by_service (recording) | latency max | ms | 50.595 | 50.595 | 50.595 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.193 | 1.193 | 1.193 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.497 | 1.497 | 1.497 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.789 | 1.789 | 1.789 | 1 |
| record_by_id (after stop) | latency max | ms | 91.505 | 91.505 | 91.505 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.738 | 4.738 | 4.738 | 1 |
| record_by_id (after stop) | latency p95 | ms | 12.107 | 12.107 | 12.107 | 1 |
| record_by_id (after stop) | latency p99 | ms | 91.505 | 91.505 | 91.505 | 1 |
| record_by_id (before recording) | latency max | ms | 22.35 | 22.35 | 22.35 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.395 | 1.395 | 1.395 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.584 | 2.584 | 2.584 | 1 |
| record_by_id (before recording) | latency p99 | ms | 22.35 | 22.35 | 22.35 | 1 |
| record_by_id (recording) | latency max | ms | 86.454 | 86.454 | 86.454 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.263 | 1.263 | 1.263 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.053 | 2.053 | 2.053 | 1 |
| record_by_id (recording) | latency p99 | ms | 18.402 | 18.402 | 18.402 | 1 |
| record_delete (recording) | latency max | ms | 109.979 | 109.979 | 109.979 | 1 |
| record_delete (recording) | latency p50 | ms | 2.029 | 2.029 | 2.029 | 1 |
| record_delete (recording) | latency p95 | ms | 91.068 | 91.068 | 91.068 | 1 |
| record_delete (recording) | latency p99 | ms | 109.979 | 109.979 | 109.979 | 1 |
| recording | cgroup_current max | bytes | 936267776 | 936267776 | 936267776 | 1 |
| recording | cgroup_current p50 | bytes | 891682816 | 891682816 | 891682816 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639847 | 639847 | 639847 | 1 |
| recording | packets p50 | packets | 638714 | 638714 | 638714 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 36.259 | 36.259 | 36.259 | 1 |
| recording | start_delay p50 | ms | 24.847 | 24.847 | 24.847 | 1 |
| recording | start_request max | ms | 110.339 | 110.339 | 110.339 | 1 |
| recording | start_request p50 | ms | 12.269 | 12.269 | 12.269 | 1 |
| recording | stop_delay max | ms | 1.103 | 1.103 | 1.103 | 1 |
| recording | stop_delay p50 | ms | -3.607 | -3.607 | -3.607 | 1 |
| recording | stop_request max | ms | 9.595 | 9.595 | 9.595 | 1 |
| recording | stop_request p50 | ms | 0.388 | 0.388 | 0.388 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 205.671 | 205.671 | 205.671 | 1 |
| records_list (after stop) | latency p50 | ms | 132.968 | 132.968 | 132.968 | 1 |
| records_list (after stop) | latency p95 | ms | 201.224 | 201.224 | 201.224 | 1 |
| records_list (after stop) | latency p99 | ms | 205.671 | 205.671 | 205.671 | 1 |
| records_list (before recording) | latency max | ms | 163.991 | 163.991 | 163.991 | 1 |
| records_list (before recording) | latency p50 | ms | 118.222 | 118.222 | 118.222 | 1 |
| records_list (before recording) | latency p95 | ms | 132.899 | 132.899 | 132.899 | 1 |
| records_list (before recording) | latency p99 | ms | 163.991 | 163.991 | 163.991 | 1 |
| records_list (recording) | latency max | ms | 188.912 | 188.912 | 188.912 | 1 |
| records_list (recording) | latency p50 | ms | 118.876 | 118.876 | 118.876 | 1 |
| records_list (recording) | latency p95 | ms | 123.47 | 123.47 | 123.47 | 1 |
| records_list (recording) | latency p99 | ms | 165.299 | 165.299 | 165.299 | 1 |
| whole_run | cgroup_peak | bytes | 989675520 | 989675520 | 989675520 | 1 |
| whole_run | cpu_ms | ms | 157380 | 157380 | 157380 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 400343040 | 400343040 | 400343040 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
