# A-prime (x86_64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T13:32:23+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 16.513 | 16.513 | 16.513 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.261 | 7.261 | 7.261 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.804 | 12.804 | 12.804 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 16.513 | 16.513 | 16.513 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.351 | 4.351 | 4.351 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.739 | 1.739 | 1.739 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.959 | 2.959 | 2.959 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.351 | 4.351 | 4.351 | 1 |
| programs_by_service (recording) | latency max | ms | 10.137 | 10.137 | 10.137 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.734 | 1.734 | 1.734 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.637 | 2.637 | 2.637 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.848 | 3.848 | 3.848 | 1 |
| record_by_id (after stop) | latency max | ms | 159.248 | 159.248 | 159.248 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.924 | 6.924 | 6.924 | 1 |
| record_by_id (after stop) | latency p95 | ms | 98.083 | 98.083 | 98.083 | 1 |
| record_by_id (after stop) | latency p99 | ms | 159.248 | 159.248 | 159.248 | 1 |
| record_by_id (before recording) | latency max | ms | 48.524 | 48.524 | 48.524 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.068 | 3.068 | 3.068 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.616 | 4.616 | 4.616 | 1 |
| record_by_id (before recording) | latency p99 | ms | 48.524 | 48.524 | 48.524 | 1 |
| record_by_id (recording) | latency max | ms | 161.634 | 161.634 | 161.634 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.909 | 2.909 | 2.909 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.857 | 4.857 | 4.857 | 1 |
| record_by_id (recording) | latency p99 | ms | 52.132 | 52.132 | 52.132 | 1 |
| record_delete (recording) | latency max | ms | 239.717 | 239.717 | 239.717 | 1 |
| record_delete (recording) | latency p50 | ms | 17.908 | 17.908 | 17.908 | 1 |
| record_delete (recording) | latency p95 | ms | 109.609 | 109.609 | 109.609 | 1 |
| record_delete (recording) | latency p99 | ms | 239.717 | 239.717 | 239.717 | 1 |
| recording | cgroup_current max | bytes | 1050521600 | 1050521600 | 1050521600 | 1 |
| recording | cgroup_current p50 | bytes | 966250496 | 966250496 | 966250496 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641764 | 641764 | 641764 | 1 |
| recording | packets p50 | packets | 639149.5 | 639149.5 | 639149.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 156.56 | 156.56 | 156.56 | 1 |
| recording | start_delay p50 | ms | 40.514 | 40.514 | 40.514 | 1 |
| recording | start_request max | ms | 180.001 | 180.001 | 180.001 | 1 |
| recording | start_request p50 | ms | 30.011 | 30.011 | 30.011 | 1 |
| recording | stop_delay max | ms | 5.016 | 5.016 | 5.016 | 1 |
| recording | stop_delay p50 | ms | -3.496 | -3.496 | -3.496 | 1 |
| recording | stop_request max | ms | 8.331 | 8.331 | 8.331 | 1 |
| recording | stop_request p50 | ms | 0.685 | 0.685 | 0.685 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 82 | 82 | 82 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 449.675 | 449.675 | 449.675 | 1 |
| records_list (after stop) | latency p50 | ms | 186.881 | 186.881 | 186.881 | 1 |
| records_list (after stop) | latency p95 | ms | 418.863 | 418.863 | 418.863 | 1 |
| records_list (after stop) | latency p99 | ms | 449.675 | 449.675 | 449.675 | 1 |
| records_list (before recording) | latency max | ms | 272.184 | 272.184 | 272.184 | 1 |
| records_list (before recording) | latency p50 | ms | 166.023 | 166.023 | 166.023 | 1 |
| records_list (before recording) | latency p95 | ms | 219.511 | 219.511 | 219.511 | 1 |
| records_list (before recording) | latency p99 | ms | 272.184 | 272.184 | 272.184 | 1 |
| records_list (recording) | latency max | ms | 544.082 | 544.082 | 544.082 | 1 |
| records_list (recording) | latency p50 | ms | 166.278 | 166.278 | 166.278 | 1 |
| records_list (recording) | latency p95 | ms | 197.966 | 197.966 | 197.966 | 1 |
| records_list (recording) | latency p99 | ms | 269.35 | 269.35 | 269.35 | 1 |
| whole_run | cgroup_peak | bytes | 1095745536 | 1095745536 | 1095745536 | 1 |
| whole_run | cpu_ms | ms | 187750 | 187750 | 187750 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 502525952 | 502525952 | 502525952 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
