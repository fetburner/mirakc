# A (x86_64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:19:06+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 19.248 | 19.248 | 19.248 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.899 | 4.899 | 4.899 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 19.086 | 19.086 | 19.086 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 19.248 | 19.248 | 19.248 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.11 | 5.11 | 5.11 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 2.296 | 2.296 | 2.296 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 4.02 | 4.02 | 4.02 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.11 | 5.11 | 5.11 | 1 |
| programs_by_service (recording) | latency max | ms | 17.809 | 17.809 | 17.809 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.696 | 2.696 | 2.696 | 1 |
| programs_by_service (recording) | latency p95 | ms | 6.603 | 6.603 | 6.603 | 1 |
| programs_by_service (recording) | latency p99 | ms | 8.066 | 8.066 | 8.066 | 1 |
| record_by_id (after stop) | latency max | ms | 461.111 | 461.111 | 461.111 | 1 |
| record_by_id (after stop) | latency p50 | ms | 15.879 | 15.879 | 15.879 | 1 |
| record_by_id (after stop) | latency p95 | ms | 434.844 | 434.844 | 434.844 | 1 |
| record_by_id (after stop) | latency p99 | ms | 461.111 | 461.111 | 461.111 | 1 |
| record_by_id (before recording) | latency max | ms | 39.912 | 39.912 | 39.912 | 1 |
| record_by_id (before recording) | latency p50 | ms | 4.06 | 4.06 | 4.06 | 1 |
| record_by_id (before recording) | latency p95 | ms | 9.855 | 9.855 | 9.855 | 1 |
| record_by_id (before recording) | latency p99 | ms | 39.912 | 39.912 | 39.912 | 1 |
| record_by_id (recording) | latency max | ms | 113.593 | 113.593 | 113.593 | 1 |
| record_by_id (recording) | latency p50 | ms | 4.855 | 4.855 | 4.855 | 1 |
| record_by_id (recording) | latency p95 | ms | 31.518 | 31.518 | 31.518 | 1 |
| record_by_id (recording) | latency p99 | ms | 95.759 | 95.759 | 95.759 | 1 |
| record_delete (recording) | latency max | ms | 895.273 | 895.273 | 895.273 | 1 |
| record_delete (recording) | latency p50 | ms | 23.083 | 23.083 | 23.083 | 1 |
| record_delete (recording) | latency p95 | ms | 567.486 | 567.486 | 567.486 | 1 |
| record_delete (recording) | latency p99 | ms | 895.273 | 895.273 | 895.273 | 1 |
| recording | cgroup_current max | bytes | 835481600 | 835481600 | 835481600 | 1 |
| recording | cgroup_current p50 | bytes | 800468992 | 800468992 | 800468992 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 645947 | 645947 | 645947 | 1 |
| recording | packets p50 | packets | 641764 | 641764 | 641764 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 769.196 | 769.196 | 769.196 | 1 |
| recording | start_delay p50 | ms | 39.091 | 39.091 | 39.091 | 1 |
| recording | start_request max | ms | 895.914 | 895.914 | 895.914 | 1 |
| recording | start_request p50 | ms | 24.04 | 24.04 | 24.04 | 1 |
| recording | stop_delay max | ms | 488.036 | 488.036 | 488.036 | 1 |
| recording | stop_delay p50 | ms | -1.052 | -1.052 | -1.052 | 1 |
| recording | stop_request max | ms | 501.029 | 501.029 | 501.029 | 1 |
| recording | stop_request p50 | ms | 7.415 | 7.415 | 7.415 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 62 | 62 | 62 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1144.244 | 1144.244 | 1144.244 | 1 |
| records_list (after stop) | latency p50 | ms | 699.474 | 699.474 | 699.474 | 1 |
| records_list (after stop) | latency p95 | ms | 870.396 | 870.396 | 870.396 | 1 |
| records_list (after stop) | latency p99 | ms | 1144.244 | 1144.244 | 1144.244 | 1 |
| records_list (before recording) | latency max | ms | 767.472 | 767.472 | 767.472 | 1 |
| records_list (before recording) | latency p50 | ms | 600.002 | 600.002 | 600.002 | 1 |
| records_list (before recording) | latency p95 | ms | 729.425 | 729.425 | 729.425 | 1 |
| records_list (before recording) | latency p99 | ms | 767.472 | 767.472 | 767.472 | 1 |
| records_list (recording) | latency max | ms | 848.29 | 848.29 | 848.29 | 1 |
| records_list (recording) | latency p50 | ms | 639.09 | 639.09 | 639.09 | 1 |
| records_list (recording) | latency p95 | ms | 773.162 | 773.162 | 773.162 | 1 |
| records_list (recording) | latency p99 | ms | 817.759 | 817.759 | 817.759 | 1 |
| schedule_add (after stop) | latency max | ms | 961.985 | 961.985 | 961.985 | 1 |
| schedule_add (after stop) | latency p50 | ms | 417.785 | 417.785 | 417.785 | 1 |
| schedule_add (after stop) | latency p95 | ms | 657.842 | 657.842 | 657.842 | 1 |
| schedule_add (after stop) | latency p99 | ms | 961.985 | 961.985 | 961.985 | 1 |
| schedule_add (before recording) | latency max | ms | 821.951 | 821.951 | 821.951 | 1 |
| schedule_add (before recording) | latency p50 | ms | 427.884 | 427.884 | 427.884 | 1 |
| schedule_add (before recording) | latency p95 | ms | 523.56 | 523.56 | 523.56 | 1 |
| schedule_add (before recording) | latency p99 | ms | 821.951 | 821.951 | 821.951 | 1 |
| schedule_add (recording) | latency max | ms | 931.982 | 931.982 | 931.982 | 1 |
| schedule_add (recording) | latency p50 | ms | 471.464 | 471.464 | 471.464 | 1 |
| schedule_add (recording) | latency p95 | ms | 573.423 | 573.423 | 573.423 | 1 |
| schedule_add (recording) | latency p99 | ms | 815.469 | 815.469 | 815.469 | 1 |
| whole_run | cgroup_peak | bytes | 884088832 | 884088832 | 884088832 | 1 |
| whole_run | cpu_ms | ms | 318950 | 318950 | 318950 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 38 | 38 | 38 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 304824320 | 304824320 | 304824320 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
