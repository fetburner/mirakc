# A (x86_64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:07:37+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.263 | 11.263 | 11.263 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.609 | 4.609 | 4.609 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.949 | 10.949 | 10.949 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.263 | 11.263 | 11.263 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.541 | 3.541 | 3.541 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.557 | 1.557 | 1.557 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.697 | 2.697 | 2.697 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.541 | 3.541 | 3.541 | 1 |
| programs_by_service (recording) | latency max | ms | 67.286 | 67.286 | 67.286 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.871 | 1.871 | 1.871 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.473 | 3.473 | 3.473 | 1 |
| programs_by_service (recording) | latency p99 | ms | 6.133 | 6.133 | 6.133 | 1 |
| record_by_id (after stop) | latency max | ms | 440.217 | 440.217 | 440.217 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.504 | 10.504 | 10.504 | 1 |
| record_by_id (after stop) | latency p95 | ms | 392.056 | 392.056 | 392.056 | 1 |
| record_by_id (after stop) | latency p99 | ms | 440.217 | 440.217 | 440.217 | 1 |
| record_by_id (before recording) | latency max | ms | 85.428 | 85.428 | 85.428 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.268 | 3.268 | 3.268 | 1 |
| record_by_id (before recording) | latency p95 | ms | 8.24 | 8.24 | 8.24 | 1 |
| record_by_id (before recording) | latency p99 | ms | 85.428 | 85.428 | 85.428 | 1 |
| record_by_id (recording) | latency max | ms | 466.829 | 466.829 | 466.829 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.503 | 3.503 | 3.503 | 1 |
| record_by_id (recording) | latency p95 | ms | 14.851 | 14.851 | 14.851 | 1 |
| record_by_id (recording) | latency p99 | ms | 29.398 | 29.398 | 29.398 | 1 |
| record_delete (recording) | latency max | ms | 754.173 | 754.173 | 754.173 | 1 |
| record_delete (recording) | latency p50 | ms | 21.607 | 21.607 | 21.607 | 1 |
| record_delete (recording) | latency p95 | ms | 570.798 | 570.798 | 570.798 | 1 |
| record_delete (recording) | latency p99 | ms | 754.173 | 754.173 | 754.173 | 1 |
| recording | cgroup_current max | bytes | 824233984 | 824233984 | 824233984 | 1 |
| recording | cgroup_current p50 | bytes | 799879168 | 799879168 | 799879168 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640893 | 640893 | 640893 | 1 |
| recording | packets p50 | packets | 639324 | 639324 | 639324 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 544.123 | 544.123 | 544.123 | 1 |
| recording | start_delay p50 | ms | 35.38 | 35.38 | 35.38 | 1 |
| recording | start_request max | ms | 519.714 | 519.714 | 519.714 | 1 |
| recording | start_request p50 | ms | 15.602 | 15.602 | 15.602 | 1 |
| recording | stop_delay max | ms | 194.9 | 194.9 | 194.9 | 1 |
| recording | stop_delay p50 | ms | -2.408 | -2.408 | -2.408 | 1 |
| recording | stop_request max | ms | 204.577 | 204.577 | 204.577 | 1 |
| recording | stop_request p50 | ms | 0.925 | 0.925 | 0.925 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 104 | 104 | 104 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1373.751 | 1373.751 | 1373.751 | 1 |
| records_list (after stop) | latency p50 | ms | 687.645 | 687.645 | 687.645 | 1 |
| records_list (after stop) | latency p95 | ms | 1286.784 | 1286.784 | 1286.784 | 1 |
| records_list (after stop) | latency p99 | ms | 1373.751 | 1373.751 | 1373.751 | 1 |
| records_list (before recording) | latency max | ms | 730.821 | 730.821 | 730.821 | 1 |
| records_list (before recording) | latency p50 | ms | 587.736 | 587.736 | 587.736 | 1 |
| records_list (before recording) | latency p95 | ms | 698.781 | 698.781 | 698.781 | 1 |
| records_list (before recording) | latency p99 | ms | 730.821 | 730.821 | 730.821 | 1 |
| records_list (recording) | latency max | ms | 782.711 | 782.711 | 782.711 | 1 |
| records_list (recording) | latency p50 | ms | 617.02 | 617.02 | 617.02 | 1 |
| records_list (recording) | latency p95 | ms | 744.73 | 744.73 | 744.73 | 1 |
| records_list (recording) | latency p99 | ms | 764.154 | 764.154 | 764.154 | 1 |
| whole_run | cgroup_peak | bytes | 884621312 | 884621312 | 884621312 | 1 |
| whole_run | cpu_ms | ms | 309620 | 309620 | 309620 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 303321088 | 303321088 | 303321088 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
