# B-wal (x86_64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:52:14+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.624 | 10.624 | 10.624 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.62 | 3.62 | 3.62 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.68 | 7.68 | 7.68 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.624 | 10.624 | 10.624 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.709 | 3.709 | 3.709 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.354 | 1.354 | 1.354 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.058 | 2.058 | 2.058 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.709 | 3.709 | 3.709 | 1 |
| programs_by_service (recording) | latency max | ms | 10.635 | 10.635 | 10.635 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.587 | 1.587 | 1.587 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.407 | 2.407 | 2.407 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.18 | 3.18 | 3.18 | 1 |
| record_by_id (after stop) | latency max | ms | 23.152 | 23.152 | 23.152 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.934 | 7.934 | 7.934 | 1 |
| record_by_id (after stop) | latency p95 | ms | 11.865 | 11.865 | 11.865 | 1 |
| record_by_id (after stop) | latency p99 | ms | 23.152 | 23.152 | 23.152 | 1 |
| record_by_id (before recording) | latency max | ms | 9.704 | 9.704 | 9.704 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.62 | 2.62 | 2.62 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.731 | 3.731 | 3.731 | 1 |
| record_by_id (before recording) | latency p99 | ms | 9.704 | 9.704 | 9.704 | 1 |
| record_by_id (recording) | latency max | ms | 840.983 | 840.983 | 840.983 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.63 | 2.63 | 2.63 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.058 | 4.058 | 4.058 | 1 |
| record_by_id (recording) | latency p99 | ms | 70.129 | 70.129 | 70.129 | 1 |
| record_delete (recording) | latency max | ms | 404.177 | 404.177 | 404.177 | 1 |
| record_delete (recording) | latency p50 | ms | 4.713 | 4.713 | 4.713 | 1 |
| record_delete (recording) | latency p95 | ms | 136.708 | 136.708 | 136.708 | 1 |
| record_delete (recording) | latency p99 | ms | 404.177 | 404.177 | 404.177 | 1 |
| recording | cgroup_current max | bytes | 843485184 | 843485184 | 843485184 | 1 |
| recording | cgroup_current p50 | bytes | 824705024 | 824705024 | 824705024 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 643682 | 643682 | 643682 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 413.288 | 413.288 | 413.288 | 1 |
| recording | start_delay p50 | ms | 40.709 | 40.709 | 40.709 | 1 |
| recording | start_request max | ms | 382.475 | 382.475 | 382.475 | 1 |
| recording | start_request p50 | ms | 8.339 | 8.339 | 8.339 | 1 |
| recording | stop_delay max | ms | 47.788 | 47.788 | 47.788 | 1 |
| recording | stop_delay p50 | ms | -5.015 | -5.015 | -5.015 | 1 |
| recording | stop_request max | ms | 55.786 | 55.786 | 55.786 | 1 |
| recording | stop_request p50 | ms | 0.578 | 0.578 | 0.578 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 86 | 86 | 86 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 318.327 | 318.327 | 318.327 | 1 |
| records_list (after stop) | latency p50 | ms | 122.454 | 122.454 | 122.454 | 1 |
| records_list (after stop) | latency p95 | ms | 284.119 | 284.119 | 284.119 | 1 |
| records_list (after stop) | latency p99 | ms | 318.327 | 318.327 | 318.327 | 1 |
| records_list (before recording) | latency max | ms | 275.921 | 275.921 | 275.921 | 1 |
| records_list (before recording) | latency p50 | ms | 103.606 | 103.606 | 103.606 | 1 |
| records_list (before recording) | latency p95 | ms | 114.76 | 114.76 | 114.76 | 1 |
| records_list (before recording) | latency p99 | ms | 275.921 | 275.921 | 275.921 | 1 |
| records_list (recording) | latency max | ms | 1485.413 | 1485.413 | 1485.413 | 1 |
| records_list (recording) | latency p50 | ms | 104.289 | 104.289 | 104.289 | 1 |
| records_list (recording) | latency p95 | ms | 113.108 | 113.108 | 113.108 | 1 |
| records_list (recording) | latency p99 | ms | 199.389 | 199.389 | 199.389 | 1 |
| whole_run | cgroup_peak | bytes | 898134016 | 898134016 | 898134016 | 1 |
| whole_run | cpu_ms | ms | 138530 | 138530 | 138530 | 1 |
| whole_run | database_file_updates | count | 5 | 5 | 5 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 336171008 | 336171008 | 336171008 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
