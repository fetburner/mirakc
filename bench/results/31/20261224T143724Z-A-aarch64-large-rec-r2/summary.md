# A (aarch64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T14:37:24+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.118 | 11.118 | 11.118 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.28 | 4.28 | 4.28 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.429 | 10.429 | 10.429 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.118 | 11.118 | 11.118 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.822 | 2.822 | 2.822 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.834 | 1.834 | 1.834 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.308 | 2.308 | 2.308 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.822 | 2.822 | 2.822 | 1 |
| programs_by_service (recording) | latency max | ms | 12.599 | 12.599 | 12.599 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.976 | 1.976 | 1.976 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.675 | 2.675 | 2.675 | 1 |
| programs_by_service (recording) | latency p99 | ms | 9.691 | 9.691 | 9.691 | 1 |
| record_by_id (after stop) | latency max | ms | 435.256 | 435.256 | 435.256 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.247 | 7.247 | 7.247 | 1 |
| record_by_id (after stop) | latency p95 | ms | 409.741 | 409.741 | 409.741 | 1 |
| record_by_id (after stop) | latency p99 | ms | 435.256 | 435.256 | 435.256 | 1 |
| record_by_id (before recording) | latency max | ms | 409.521 | 409.521 | 409.521 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.542 | 2.542 | 2.542 | 1 |
| record_by_id (before recording) | latency p95 | ms | 407.636 | 407.636 | 407.636 | 1 |
| record_by_id (before recording) | latency p99 | ms | 409.521 | 409.521 | 409.521 | 1 |
| record_by_id (recording) | latency max | ms | 512.984 | 512.984 | 512.984 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.69 | 2.69 | 2.69 | 1 |
| record_by_id (recording) | latency p95 | ms | 266.301 | 266.301 | 266.301 | 1 |
| record_by_id (recording) | latency p99 | ms | 483.776 | 483.776 | 483.776 | 1 |
| record_delete (recording) | latency max | ms | 729.867 | 729.867 | 729.867 | 1 |
| record_delete (recording) | latency p50 | ms | 15.326 | 15.326 | 15.326 | 1 |
| record_delete (recording) | latency p95 | ms | 491.435 | 491.435 | 491.435 | 1 |
| record_delete (recording) | latency p99 | ms | 729.867 | 729.867 | 729.867 | 1 |
| recording | cgroup_current max | bytes | 835477504 | 835477504 | 835477504 | 1 |
| recording | cgroup_current p50 | bytes | 823869440 | 823869440 | 823869440 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644204 | 644204 | 644204 | 1 |
| recording | packets p50 | packets | 642287 | 642287 | 642287 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 511.42 | 511.42 | 511.42 | 1 |
| recording | start_delay p50 | ms | 23.198 | 23.198 | 23.198 | 1 |
| recording | start_request max | ms | 500.97 | 500.97 | 500.97 | 1 |
| recording | start_request p50 | ms | 12.4 | 12.4 | 12.4 | 1 |
| recording | stop_delay max | ms | 426.632 | 426.632 | 426.632 | 1 |
| recording | stop_delay p50 | ms | -0.057 | -0.057 | -0.057 | 1 |
| recording | stop_request max | ms | 443.715 | 443.715 | 443.715 | 1 |
| recording | stop_request p50 | ms | 10.583 | 10.583 | 10.583 | 1 |
| recording | truncated_bytes max | bytes | 180 | 180 | 180 | 1 |
| recording | truncated_bytes p50 | bytes | 122 | 122 | 122 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1015.217 | 1015.217 | 1015.217 | 1 |
| records_list (after stop) | latency p50 | ms | 536.447 | 536.447 | 536.447 | 1 |
| records_list (after stop) | latency p95 | ms | 1000.554 | 1000.554 | 1000.554 | 1 |
| records_list (after stop) | latency p99 | ms | 1015.217 | 1015.217 | 1015.217 | 1 |
| records_list (before recording) | latency max | ms | 604.36 | 604.36 | 604.36 | 1 |
| records_list (before recording) | latency p50 | ms | 504.331 | 504.331 | 504.331 | 1 |
| records_list (before recording) | latency p95 | ms | 596.656 | 596.656 | 596.656 | 1 |
| records_list (before recording) | latency p99 | ms | 604.36 | 604.36 | 604.36 | 1 |
| records_list (recording) | latency max | ms | 801.74 | 801.74 | 801.74 | 1 |
| records_list (recording) | latency p50 | ms | 534.045 | 534.045 | 534.045 | 1 |
| records_list (recording) | latency p95 | ms | 624.874 | 624.874 | 624.874 | 1 |
| records_list (recording) | latency p99 | ms | 767.147 | 767.147 | 767.147 | 1 |
| whole_run | cgroup_peak | bytes | 895033344 | 895033344 | 895033344 | 1 |
| whole_run | cpu_ms | ms | 280000 | 280000 | 280000 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 312614912 | 312614912 | 312614912 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
