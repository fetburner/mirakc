# A-prime (aarch64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T06:30:42+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.505 | 4.505 | 4.505 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.189 | 2.189 | 2.189 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.303 | 4.303 | 4.303 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.505 | 4.505 | 4.505 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.516 | 2.516 | 2.516 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.887 | 0.887 | 0.887 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.139 | 1.139 | 1.139 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.516 | 2.516 | 2.516 | 1 |
| programs_by_service (recording) | latency max | ms | 106.937 | 106.937 | 106.937 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.024 | 1.024 | 1.024 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.283 | 1.283 | 1.283 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.795 | 1.795 | 1.795 | 1 |
| record_by_id (after stop) | latency max | ms | 113.808 | 113.808 | 113.808 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.7 | 4.7 | 4.7 | 1 |
| record_by_id (after stop) | latency p95 | ms | 81.899 | 81.899 | 81.899 | 1 |
| record_by_id (after stop) | latency p99 | ms | 113.808 | 113.808 | 113.808 | 1 |
| record_by_id (before recording) | latency max | ms | 277.669 | 277.669 | 277.669 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.3 | 1.3 | 1.3 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.637 | 1.637 | 1.637 | 1 |
| record_by_id (before recording) | latency p99 | ms | 277.669 | 277.669 | 277.669 | 1 |
| record_by_id (recording) | latency max | ms | 268.837 | 268.837 | 268.837 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.386 | 1.386 | 1.386 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.281 | 3.281 | 3.281 | 1 |
| record_by_id (recording) | latency p99 | ms | 107.387 | 107.387 | 107.387 | 1 |
| record_delete (recording) | latency max | ms | 153.85 | 153.85 | 153.85 | 1 |
| record_delete (recording) | latency p50 | ms | 2.311 | 2.311 | 2.311 | 1 |
| record_delete (recording) | latency p95 | ms | 90.708 | 90.708 | 90.708 | 1 |
| record_delete (recording) | latency p99 | ms | 153.85 | 153.85 | 153.85 | 1 |
| recording | cgroup_current max | bytes | 968646656 | 968646656 | 968646656 | 1 |
| recording | cgroup_current p50 | bytes | 892108800 | 892108800 | 892108800 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640544 | 640544 | 640544 | 1 |
| recording | packets p50 | packets | 639324 | 639324 | 639324 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 81.753 | 81.753 | 81.753 | 1 |
| recording | start_delay p50 | ms | 20.445 | 20.445 | 20.445 | 1 |
| recording | start_request max | ms | 107.07 | 107.07 | 107.07 | 1 |
| recording | start_request p50 | ms | 21.333 | 21.333 | 21.333 | 1 |
| recording | stop_delay max | ms | 92.25 | 92.25 | 92.25 | 1 |
| recording | stop_delay p50 | ms | -6.149 | -6.149 | -6.149 | 1 |
| recording | stop_request max | ms | 92.95 | 92.95 | 92.95 | 1 |
| recording | stop_request p50 | ms | 0.238 | 0.238 | 0.238 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 64 | 64 | 64 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 267.253 | 267.253 | 267.253 | 1 |
| records_list (after stop) | latency p50 | ms | 126.845 | 126.845 | 126.845 | 1 |
| records_list (after stop) | latency p95 | ms | 231.661 | 231.661 | 231.661 | 1 |
| records_list (after stop) | latency p99 | ms | 267.253 | 267.253 | 267.253 | 1 |
| records_list (before recording) | latency max | ms | 129.679 | 129.679 | 129.679 | 1 |
| records_list (before recording) | latency p50 | ms | 121.443 | 121.443 | 121.443 | 1 |
| records_list (before recording) | latency p95 | ms | 125.292 | 125.292 | 125.292 | 1 |
| records_list (before recording) | latency p99 | ms | 129.679 | 129.679 | 129.679 | 1 |
| records_list (recording) | latency max | ms | 256.613 | 256.613 | 256.613 | 1 |
| records_list (recording) | latency p50 | ms | 121.37 | 121.37 | 121.37 | 1 |
| records_list (recording) | latency p95 | ms | 124.425 | 124.425 | 124.425 | 1 |
| records_list (recording) | latency p99 | ms | 167.808 | 167.808 | 167.808 | 1 |
| whole_run | cgroup_peak | bytes | 968884224 | 968884224 | 968884224 | 1 |
| whole_run | cpu_ms | ms | 159100 | 159100 | 159100 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 375201792 | 375201792 | 375201792 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
