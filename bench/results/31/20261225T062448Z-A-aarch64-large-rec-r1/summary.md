# A (aarch64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:24:48+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 117.952 | 117.952 | 117.952 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.089 | 2.089 | 2.089 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.172 | 4.172 | 4.172 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 117.952 | 117.952 | 117.952 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.402 | 4.402 | 4.402 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.981 | 0.981 | 0.981 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.332 | 1.332 | 1.332 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.402 | 4.402 | 4.402 | 1 |
| programs_by_service (recording) | latency max | ms | 9.609 | 9.609 | 9.609 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.159 | 1.159 | 1.159 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.451 | 1.451 | 1.451 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.098 | 3.098 | 3.098 | 1 |
| record_by_id (after stop) | latency max | ms | 408.217 | 408.217 | 408.217 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.998 | 4.998 | 4.998 | 1 |
| record_by_id (after stop) | latency p95 | ms | 328.529 | 328.529 | 328.529 | 1 |
| record_by_id (after stop) | latency p99 | ms | 408.217 | 408.217 | 408.217 | 1 |
| record_by_id (before recording) | latency max | ms | 183.057 | 183.057 | 183.057 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.341 | 1.341 | 1.341 | 1 |
| record_by_id (before recording) | latency p95 | ms | 37.059 | 37.059 | 37.059 | 1 |
| record_by_id (before recording) | latency p99 | ms | 183.057 | 183.057 | 183.057 | 1 |
| record_by_id (recording) | latency max | ms | 420.1 | 420.1 | 420.1 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.462 | 1.462 | 1.462 | 1 |
| record_by_id (recording) | latency p95 | ms | 18.777 | 18.777 | 18.777 | 1 |
| record_by_id (recording) | latency p99 | ms | 179.449 | 179.449 | 179.449 | 1 |
| record_delete (recording) | latency max | ms | 422.668 | 422.668 | 422.668 | 1 |
| record_delete (recording) | latency p50 | ms | 9.592 | 9.592 | 9.592 | 1 |
| record_delete (recording) | latency p95 | ms | 308.764 | 308.764 | 308.764 | 1 |
| record_delete (recording) | latency p99 | ms | 422.668 | 422.668 | 422.668 | 1 |
| recording | cgroup_current max | bytes | 840003584 | 840003584 | 840003584 | 1 |
| recording | cgroup_current p50 | bytes | 788934656 | 788934656 | 788934656 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644727 | 644727 | 644727 | 1 |
| recording | packets p50 | packets | 639498.5 | 639498.5 | 639498.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 320.922 | 320.922 | 320.922 | 1 |
| recording | start_delay p50 | ms | 15.803 | 15.803 | 15.803 | 1 |
| recording | start_request max | ms | 333.02 | 333.02 | 333.02 | 1 |
| recording | start_request p50 | ms | 8.736 | 8.736 | 8.736 | 1 |
| recording | stop_delay max | ms | 287.376 | 287.376 | 287.376 | 1 |
| recording | stop_delay p50 | ms | -5.364 | -5.364 | -5.364 | 1 |
| recording | stop_request max | ms | 297.59 | 297.59 | 297.59 | 1 |
| recording | stop_request p50 | ms | 0.37 | 0.37 | 0.37 | 1 |
| recording | truncated_bytes max | bytes | 180 | 180 | 180 | 1 |
| recording | truncated_bytes p50 | bytes | 66 | 66 | 66 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 658.045 | 658.045 | 658.045 | 1 |
| records_list (after stop) | latency p50 | ms | 339.301 | 339.301 | 339.301 | 1 |
| records_list (after stop) | latency p95 | ms | 621.749 | 621.749 | 621.749 | 1 |
| records_list (after stop) | latency p99 | ms | 658.045 | 658.045 | 658.045 | 1 |
| records_list (before recording) | latency max | ms | 392.404 | 392.404 | 392.404 | 1 |
| records_list (before recording) | latency p50 | ms | 328.176 | 328.176 | 328.176 | 1 |
| records_list (before recording) | latency p95 | ms | 370.985 | 370.985 | 370.985 | 1 |
| records_list (before recording) | latency p99 | ms | 392.404 | 392.404 | 392.404 | 1 |
| records_list (recording) | latency max | ms | 483.01 | 483.01 | 483.01 | 1 |
| records_list (recording) | latency p50 | ms | 336.338 | 336.338 | 336.338 | 1 |
| records_list (recording) | latency p95 | ms | 380.038 | 380.038 | 380.038 | 1 |
| records_list (recording) | latency p99 | ms | 422.11 | 422.11 | 422.11 | 1 |
| whole_run | cgroup_peak | bytes | 883646464 | 883646464 | 883646464 | 1 |
| whole_run | cpu_ms | ms | 239040 | 239040 | 239040 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 303333376 | 303333376 | 303333376 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
