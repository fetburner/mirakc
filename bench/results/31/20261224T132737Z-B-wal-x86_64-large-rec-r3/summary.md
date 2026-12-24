# B-wal (x86_64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:27:37+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 5.316 | 5.316 | 5.316 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.661 | 2.661 | 2.661 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.847 | 4.847 | 4.847 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 5.316 | 5.316 | 5.316 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.191 | 5.191 | 5.191 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.005 | 1.005 | 1.005 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.351 | 1.351 | 1.351 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.002 | 5.002 | 5.002 | 1 |
| programs_by_service (recording) | latency max | ms | 2.967 | 2.967 | 2.967 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.222 | 1.222 | 1.222 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.548 | 1.548 | 1.548 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.449 | 2.449 | 2.449 | 1 |
| record_by_id (after stop) | latency max | ms | 8.178 | 8.178 | 8.178 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.228 | 5.228 | 5.228 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.943 | 7.943 | 7.943 | 1 |
| record_by_id (after stop) | latency p99 | ms | 8.178 | 8.178 | 8.178 | 1 |
| record_by_id (before recording) | latency max | ms | 10.373 | 10.373 | 10.373 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.308 | 2.308 | 2.308 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.623 | 3.623 | 3.623 | 1 |
| record_by_id (before recording) | latency p99 | ms | 9.044 | 9.044 | 9.044 | 1 |
| record_by_id (recording) | latency max | ms | 40.513 | 40.513 | 40.513 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.46 | 2.46 | 2.46 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.22 | 3.22 | 3.22 | 1 |
| record_by_id (recording) | latency p99 | ms | 4.877 | 4.877 | 4.877 | 1 |
| record_delete (recording) | latency max | ms | 108.681 | 108.681 | 108.681 | 1 |
| record_delete (recording) | latency p50 | ms | 8.969 | 8.969 | 8.969 | 1 |
| record_delete (recording) | latency p95 | ms | 53.805 | 53.805 | 53.805 | 1 |
| record_delete (recording) | latency p99 | ms | 108.681 | 108.681 | 108.681 | 1 |
| recording | cgroup_current max | bytes | 1044721664 | 1044721664 | 1044721664 | 1 |
| recording | cgroup_current p50 | bytes | 963280896 | 963280896 | 963280896 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639150 | 639150 | 639150 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 52.611 | 52.611 | 52.611 | 1 |
| recording | start_delay p50 | ms | 25.6 | 25.6 | 25.6 | 1 |
| recording | start_request max | ms | 109.842 | 109.842 | 109.842 | 1 |
| recording | start_request p50 | ms | 4.153 | 4.153 | 4.153 | 1 |
| recording | stop_delay max | ms | 42.64 | 42.64 | 42.64 | 1 |
| recording | stop_delay p50 | ms | -6.432 | -6.432 | -6.432 | 1 |
| recording | stop_request max | ms | 50.689 | 50.689 | 50.689 | 1 |
| recording | stop_request p50 | ms | 0.71 | 0.71 | 0.71 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 86 | 86 | 86 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 202.433 | 202.433 | 202.433 | 1 |
| records_list (after stop) | latency p50 | ms | 93.443 | 93.443 | 93.443 | 1 |
| records_list (after stop) | latency p95 | ms | 125.213 | 125.213 | 125.213 | 1 |
| records_list (after stop) | latency p99 | ms | 202.433 | 202.433 | 202.433 | 1 |
| records_list (before recording) | latency max | ms | 105.598 | 105.598 | 105.598 | 1 |
| records_list (before recording) | latency p50 | ms | 80.885 | 80.885 | 80.885 | 1 |
| records_list (before recording) | latency p95 | ms | 87.86 | 87.86 | 87.86 | 1 |
| records_list (before recording) | latency p99 | ms | 104.951 | 104.951 | 104.951 | 1 |
| records_list (recording) | latency max | ms | 126.522 | 126.522 | 126.522 | 1 |
| records_list (recording) | latency p50 | ms | 81.858 | 81.858 | 81.858 | 1 |
| records_list (recording) | latency p95 | ms | 90.539 | 90.539 | 90.539 | 1 |
| records_list (recording) | latency p99 | ms | 110.614 | 110.614 | 110.614 | 1 |
| whole_run | cgroup_peak | bytes | 1071489024 | 1071489024 | 1071489024 | 1 |
| whole_run | cpu_ms | ms | 127110 | 127110 | 127110 | 1 |
| whole_run | database_file_updates | count | 7 | 7 | 7 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 511827968 | 511827968 | 511827968 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
