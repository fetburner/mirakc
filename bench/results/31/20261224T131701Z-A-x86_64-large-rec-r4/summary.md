# A (x86_64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T13:17:01+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 7.023 | 7.023 | 7.023 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.163 | 3.163 | 3.163 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.433 | 5.433 | 5.433 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 7.023 | 7.023 | 7.023 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.26 | 2.26 | 2.26 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.383 | 1.383 | 1.383 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.929 | 1.929 | 1.929 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.26 | 2.26 | 2.26 | 1 |
| programs_by_service (recording) | latency max | ms | 9.173 | 9.173 | 9.173 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.517 | 1.517 | 1.517 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.967 | 1.967 | 1.967 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.125 | 3.125 | 3.125 | 1 |
| record_by_id (after stop) | latency max | ms | 467.141 | 467.141 | 467.141 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.665 | 5.665 | 5.665 | 1 |
| record_by_id (after stop) | latency p95 | ms | 179.472 | 179.472 | 179.472 | 1 |
| record_by_id (after stop) | latency p99 | ms | 467.141 | 467.141 | 467.141 | 1 |
| record_by_id (before recording) | latency max | ms | 26.634 | 26.634 | 26.634 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.434 | 1.434 | 1.434 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.722 | 2.722 | 2.722 | 1 |
| record_by_id (before recording) | latency p99 | ms | 26.634 | 26.634 | 26.634 | 1 |
| record_by_id (recording) | latency max | ms | 466.273 | 466.273 | 466.273 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.451 | 1.451 | 1.451 | 1 |
| record_by_id (recording) | latency p95 | ms | 9.259 | 9.259 | 9.259 | 1 |
| record_by_id (recording) | latency p99 | ms | 52.434 | 52.434 | 52.434 | 1 |
| record_delete (recording) | latency max | ms | 374.642 | 374.642 | 374.642 | 1 |
| record_delete (recording) | latency p50 | ms | 12.456 | 12.456 | 12.456 | 1 |
| record_delete (recording) | latency p95 | ms | 261.977 | 261.977 | 261.977 | 1 |
| record_delete (recording) | latency p99 | ms | 374.642 | 374.642 | 374.642 | 1 |
| recording | cgroup_current max | bytes | 859521024 | 859521024 | 859521024 | 1 |
| recording | cgroup_current p50 | bytes | 850575360 | 850575360 | 850575360 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 639411 | 639411 | 639411 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 69.581 | 69.581 | 69.581 | 1 |
| recording | start_delay p50 | ms | 24.838 | 24.838 | 24.838 | 1 |
| recording | start_request max | ms | 124.85 | 124.85 | 124.85 | 1 |
| recording | start_request p50 | ms | 9.988 | 9.988 | 9.988 | 1 |
| recording | stop_delay max | ms | 160.692 | 160.692 | 160.692 | 1 |
| recording | stop_delay p50 | ms | -2.203 | -2.203 | -2.203 | 1 |
| recording | stop_request max | ms | 166.088 | 166.088 | 166.088 | 1 |
| recording | stop_request p50 | ms | 1.091 | 1.091 | 1.091 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 56 | 56 | 56 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 762.984 | 762.984 | 762.984 | 1 |
| records_list (after stop) | latency p50 | ms | 307.314 | 307.314 | 307.314 | 1 |
| records_list (after stop) | latency p95 | ms | 613.029 | 613.029 | 613.029 | 1 |
| records_list (after stop) | latency p99 | ms | 762.984 | 762.984 | 762.984 | 1 |
| records_list (before recording) | latency max | ms | 388.693 | 388.693 | 388.693 | 1 |
| records_list (before recording) | latency p50 | ms | 356.545 | 356.545 | 356.545 | 1 |
| records_list (before recording) | latency p95 | ms | 381.069 | 381.069 | 381.069 | 1 |
| records_list (before recording) | latency p99 | ms | 388.693 | 388.693 | 388.693 | 1 |
| records_list (recording) | latency max | ms | 450.864 | 450.864 | 450.864 | 1 |
| records_list (recording) | latency p50 | ms | 364.349 | 364.349 | 364.349 | 1 |
| records_list (recording) | latency p95 | ms | 394.177 | 394.177 | 394.177 | 1 |
| records_list (recording) | latency p99 | ms | 435.847 | 435.847 | 435.847 | 1 |
| whole_run | cgroup_peak | bytes | 926072832 | 926072832 | 926072832 | 1 |
| whole_run | cpu_ms | ms | 279990 | 279990 | 279990 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 322199552 | 322199552 | 322199552 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
