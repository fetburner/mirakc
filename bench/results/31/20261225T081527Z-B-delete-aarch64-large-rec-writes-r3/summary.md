# B-delete (aarch64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:15:27+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 132.385 | 132.385 | 132.385 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.639 | 6.639 | 6.639 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.917 | 11.917 | 11.917 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 132.385 | 132.385 | 132.385 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.984 | 2.984 | 2.984 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.443 | 1.443 | 1.443 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.332 | 2.332 | 2.332 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.984 | 2.984 | 2.984 | 1 |
| programs_by_service (recording) | latency max | ms | 7.047 | 7.047 | 7.047 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.758 | 1.758 | 1.758 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.531 | 2.531 | 2.531 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.04 | 3.04 | 3.04 | 1 |
| record_by_id (after stop) | latency max | ms | 458.709 | 458.709 | 458.709 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.154 | 8.154 | 8.154 | 1 |
| record_by_id (after stop) | latency p95 | ms | 134.79 | 134.79 | 134.79 | 1 |
| record_by_id (after stop) | latency p99 | ms | 458.709 | 458.709 | 458.709 | 1 |
| record_by_id (before recording) | latency max | ms | 57.363 | 57.363 | 57.363 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.165 | 3.165 | 3.165 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.098 | 5.098 | 5.098 | 1 |
| record_by_id (before recording) | latency p99 | ms | 57.363 | 57.363 | 57.363 | 1 |
| record_by_id (recording) | latency max | ms | 483.272 | 483.272 | 483.272 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.307 | 3.307 | 3.307 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.844 | 6.844 | 6.844 | 1 |
| record_by_id (recording) | latency p99 | ms | 95.357 | 95.357 | 95.357 | 1 |
| record_delete (recording) | latency max | ms | 689.084 | 689.084 | 689.084 | 1 |
| record_delete (recording) | latency p50 | ms | 12.883 | 12.883 | 12.883 | 1 |
| record_delete (recording) | latency p95 | ms | 134.799 | 134.799 | 134.799 | 1 |
| record_delete (recording) | latency p99 | ms | 689.084 | 689.084 | 689.084 | 1 |
| recording | cgroup_current max | bytes | 847249408 | 847249408 | 847249408 | 1 |
| recording | cgroup_current p50 | bytes | 816955392 | 816955392 | 816955392 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639847 | 639847 | 639847 | 1 |
| recording | packets p50 | packets | 638714.5 | 638714.5 | 638714.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 710.809 | 710.809 | 710.809 | 1 |
| recording | start_delay p50 | ms | 26.313 | 26.313 | 26.313 | 1 |
| recording | start_request max | ms | 693.069 | 693.069 | 693.069 | 1 |
| recording | start_request p50 | ms | 7.873 | 7.873 | 7.873 | 1 |
| recording | stop_delay max | ms | 6.843 | 6.843 | 6.843 | 1 |
| recording | stop_delay p50 | ms | -5.621 | -5.621 | -5.621 | 1 |
| recording | stop_request max | ms | 16.931 | 16.931 | 16.931 | 1 |
| recording | stop_request p50 | ms | 2.049 | 2.049 | 2.049 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 501.23 | 501.23 | 501.23 | 1 |
| records_list (after stop) | latency p50 | ms | 113.176 | 113.176 | 113.176 | 1 |
| records_list (after stop) | latency p95 | ms | 183.001 | 183.001 | 183.001 | 1 |
| records_list (after stop) | latency p99 | ms | 501.23 | 501.23 | 501.23 | 1 |
| records_list (before recording) | latency max | ms | 335.466 | 335.466 | 335.466 | 1 |
| records_list (before recording) | latency p50 | ms | 96.616 | 96.616 | 96.616 | 1 |
| records_list (before recording) | latency p95 | ms | 101.828 | 101.828 | 101.828 | 1 |
| records_list (before recording) | latency p99 | ms | 335.466 | 335.466 | 335.466 | 1 |
| records_list (recording) | latency max | ms | 730.742 | 730.742 | 730.742 | 1 |
| records_list (recording) | latency p50 | ms | 96.117 | 96.117 | 96.117 | 1 |
| records_list (recording) | latency p95 | ms | 100.521 | 100.521 | 100.521 | 1 |
| records_list (recording) | latency p99 | ms | 166.34 | 166.34 | 166.34 | 1 |
| schedule_add (after stop) | latency max | ms | 476.819 | 476.819 | 476.819 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.88 | 6.88 | 6.88 | 1 |
| schedule_add (after stop) | latency p95 | ms | 138.958 | 138.958 | 138.958 | 1 |
| schedule_add (after stop) | latency p99 | ms | 476.819 | 476.819 | 476.819 | 1 |
| schedule_add (before recording) | latency max | ms | 207.505 | 207.505 | 207.505 | 1 |
| schedule_add (before recording) | latency p50 | ms | 15.197 | 15.197 | 15.197 | 1 |
| schedule_add (before recording) | latency p95 | ms | 124.828 | 124.828 | 124.828 | 1 |
| schedule_add (before recording) | latency p99 | ms | 207.505 | 207.505 | 207.505 | 1 |
| schedule_add (recording) | latency max | ms | 714.967 | 714.967 | 714.967 | 1 |
| schedule_add (recording) | latency p50 | ms | 16.519 | 16.519 | 16.519 | 1 |
| schedule_add (recording) | latency p95 | ms | 132.235 | 132.235 | 132.235 | 1 |
| schedule_add (recording) | latency p99 | ms | 145.474 | 145.474 | 145.474 | 1 |
| whole_run | cgroup_peak | bytes | 901349376 | 901349376 | 901349376 | 1 |
| whole_run | cpu_ms | ms | 134370 | 134370 | 134370 | 1 |
| whole_run | database_file_updates | count | 1258 | 1258 | 1258 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 330997760 | 330997760 | 330997760 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
