# B-delete-16m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:48:04+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 17.095 | 17.095 | 17.095 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 8.758 | 8.758 | 8.758 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 15.885 | 15.885 | 15.885 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 17.095 | 17.095 | 17.095 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.939 | 2.939 | 2.939 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.425 | 1.425 | 1.425 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.035 | 2.035 | 2.035 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.939 | 2.939 | 2.939 | 1 |
| programs_by_service (recording) | latency max | ms | 10.297 | 10.297 | 10.297 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.893 | 1.893 | 1.893 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.13 | 3.13 | 3.13 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.934 | 3.934 | 3.934 | 1 |
| record_by_id (after stop) | latency max | ms | 17.816 | 17.816 | 17.816 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.34 | 10.34 | 10.34 | 1 |
| record_by_id (after stop) | latency p95 | ms | 16.139 | 16.139 | 16.139 | 1 |
| record_by_id (after stop) | latency p99 | ms | 17.816 | 17.816 | 17.816 | 1 |
| record_by_id (before recording) | latency max | ms | 6.852 | 6.852 | 6.852 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.898 | 3.898 | 3.898 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.387 | 5.387 | 5.387 | 1 |
| record_by_id (before recording) | latency p99 | ms | 6.852 | 6.852 | 6.852 | 1 |
| record_by_id (recording) | latency max | ms | 61.259 | 61.259 | 61.259 | 1 |
| record_by_id (recording) | latency p50 | ms | 4.384 | 4.384 | 4.384 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.829 | 6.829 | 6.829 | 1 |
| record_by_id (recording) | latency p99 | ms | 16.898 | 16.898 | 16.898 | 1 |
| record_delete (recording) | latency max | ms | 210.153 | 210.153 | 210.153 | 1 |
| record_delete (recording) | latency p50 | ms | 9.374 | 9.374 | 9.374 | 1 |
| record_delete (recording) | latency p95 | ms | 53.748 | 53.748 | 53.748 | 1 |
| record_delete (recording) | latency p99 | ms | 210.153 | 210.153 | 210.153 | 1 |
| recording | cgroup_current max | bytes | 853098496 | 853098496 | 853098496 | 1 |
| recording | cgroup_current p50 | bytes | 835760128 | 835760128 | 835760128 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640544 | 640544 | 640544 | 1 |
| recording | packets p50 | packets | 639498.5 | 639498.5 | 639498.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 254.68 | 254.68 | 254.68 | 1 |
| recording | start_delay p50 | ms | 45.283 | 45.283 | 45.283 | 1 |
| recording | start_request max | ms | 224.725 | 224.725 | 224.725 | 1 |
| recording | start_request p50 | ms | 12.7 | 12.7 | 12.7 | 1 |
| recording | stop_delay max | ms | 87.404 | 87.404 | 87.404 | 1 |
| recording | stop_delay p50 | ms | -5.627 | -5.627 | -5.627 | 1 |
| recording | stop_request max | ms | 104.606 | 104.606 | 104.606 | 1 |
| recording | stop_request p50 | ms | 1.043 | 1.043 | 1.043 | 1 |
| recording | truncated_bytes max | bytes | 148 | 148 | 148 | 1 |
| recording | truncated_bytes p50 | bytes | 82 | 82 | 82 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 385.176 | 385.176 | 385.176 | 1 |
| records_list (after stop) | latency p50 | ms | 166.106 | 166.106 | 166.106 | 1 |
| records_list (after stop) | latency p95 | ms | 313.382 | 313.382 | 313.382 | 1 |
| records_list (after stop) | latency p99 | ms | 385.176 | 385.176 | 385.176 | 1 |
| records_list (before recording) | latency max | ms | 275.861 | 275.861 | 275.861 | 1 |
| records_list (before recording) | latency p50 | ms | 137.382 | 137.382 | 137.382 | 1 |
| records_list (before recording) | latency p95 | ms | 193.587 | 193.587 | 193.587 | 1 |
| records_list (before recording) | latency p99 | ms | 275.861 | 275.861 | 275.861 | 1 |
| records_list (recording) | latency max | ms | 314.943 | 314.943 | 314.943 | 1 |
| records_list (recording) | latency p50 | ms | 141.475 | 141.475 | 141.475 | 1 |
| records_list (recording) | latency p95 | ms | 155.856 | 155.856 | 155.856 | 1 |
| records_list (recording) | latency p99 | ms | 203.656 | 203.656 | 203.656 | 1 |
| schedule_add (after stop) | latency max | ms | 270.821 | 270.821 | 270.821 | 1 |
| schedule_add (after stop) | latency p50 | ms | 12.578 | 12.578 | 12.578 | 1 |
| schedule_add (after stop) | latency p95 | ms | 175.293 | 175.293 | 175.293 | 1 |
| schedule_add (after stop) | latency p99 | ms | 270.821 | 270.821 | 270.821 | 1 |
| schedule_add (before recording) | latency max | ms | 248.723 | 248.723 | 248.723 | 1 |
| schedule_add (before recording) | latency p50 | ms | 2.53 | 2.53 | 2.53 | 1 |
| schedule_add (before recording) | latency p95 | ms | 153.005 | 153.005 | 153.005 | 1 |
| schedule_add (before recording) | latency p99 | ms | 162.002 | 162.002 | 162.002 | 1 |
| schedule_add (recording) | latency max | ms | 293.275 | 293.275 | 293.275 | 1 |
| schedule_add (recording) | latency p50 | ms | 4.739 | 4.739 | 4.739 | 1 |
| schedule_add (recording) | latency p95 | ms | 12.354 | 12.354 | 12.354 | 1 |
| schedule_add (recording) | latency p99 | ms | 116.131 | 116.131 | 116.131 | 1 |
| whole_run | cgroup_peak | bytes | 908337152 | 908337152 | 908337152 | 1 |
| whole_run | cpu_ms | ms | 158600 | 158600 | 158600 | 1 |
| whole_run | database_file_updates | count | 1764 | 1764 | 1764 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 339066880 | 339066880 | 339066880 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
