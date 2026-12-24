# B-wal (aarch64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:22:05+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 131.853 | 131.853 | 131.853 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.413 | 6.413 | 6.413 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 14.116 | 14.116 | 14.116 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 131.853 | 131.853 | 131.853 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.664 | 2.664 | 2.664 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.342 | 1.342 | 1.342 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.029 | 2.029 | 2.029 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.664 | 2.664 | 2.664 | 1 |
| programs_by_service (recording) | latency max | ms | 4.056 | 4.056 | 4.056 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.654 | 1.654 | 1.654 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.508 | 2.508 | 2.508 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.926 | 2.926 | 2.926 | 1 |
| record_by_id (after stop) | latency max | ms | 374.597 | 374.597 | 374.597 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.011 | 8.011 | 8.011 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.86 | 14.86 | 14.86 | 1 |
| record_by_id (after stop) | latency p99 | ms | 374.597 | 374.597 | 374.597 | 1 |
| record_by_id (before recording) | latency max | ms | 75.078 | 75.078 | 75.078 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.907 | 2.907 | 2.907 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.127 | 4.127 | 4.127 | 1 |
| record_by_id (before recording) | latency p99 | ms | 75.078 | 75.078 | 75.078 | 1 |
| record_by_id (recording) | latency max | ms | 763.96 | 763.96 | 763.96 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.961 | 2.961 | 2.961 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.18 | 4.18 | 4.18 | 1 |
| record_by_id (recording) | latency p99 | ms | 61.686 | 61.686 | 61.686 | 1 |
| record_delete (recording) | latency max | ms | 289.5 | 289.5 | 289.5 | 1 |
| record_delete (recording) | latency p50 | ms | 11.934 | 11.934 | 11.934 | 1 |
| record_delete (recording) | latency p95 | ms | 125.292 | 125.292 | 125.292 | 1 |
| record_delete (recording) | latency p99 | ms | 289.5 | 289.5 | 289.5 | 1 |
| recording | cgroup_current max | bytes | 852275200 | 852275200 | 852275200 | 1 |
| recording | cgroup_current p50 | bytes | 840884224 | 840884224 | 840884224 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 90.634 | 90.634 | 90.634 | 1 |
| recording | start_delay p50 | ms | 23.957 | 23.957 | 23.957 | 1 |
| recording | start_request max | ms | 137.362 | 137.362 | 137.362 | 1 |
| recording | start_request p50 | ms | 8.593 | 8.593 | 8.593 | 1 |
| recording | stop_delay max | ms | 56.556 | 56.556 | 56.556 | 1 |
| recording | stop_delay p50 | ms | -6.216 | -6.216 | -6.216 | 1 |
| recording | stop_request max | ms | 63.066 | 63.066 | 63.066 | 1 |
| recording | stop_request p50 | ms | 1.547 | 1.547 | 1.547 | 1 |
| recording | truncated_bytes max | bytes | 132 | 132 | 132 | 1 |
| recording | truncated_bytes p50 | bytes | 56 | 56 | 56 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 134.664 | 134.664 | 134.664 | 1 |
| records_list (after stop) | latency p50 | ms | 109.273 | 109.273 | 109.273 | 1 |
| records_list (after stop) | latency p95 | ms | 119.628 | 119.628 | 119.628 | 1 |
| records_list (after stop) | latency p99 | ms | 134.664 | 134.664 | 134.664 | 1 |
| records_list (before recording) | latency max | ms | 200.9 | 200.9 | 200.9 | 1 |
| records_list (before recording) | latency p50 | ms | 93.978 | 93.978 | 93.978 | 1 |
| records_list (before recording) | latency p95 | ms | 97.207 | 97.207 | 97.207 | 1 |
| records_list (before recording) | latency p99 | ms | 200.9 | 200.9 | 200.9 | 1 |
| records_list (recording) | latency max | ms | 460.698 | 460.698 | 460.698 | 1 |
| records_list (recording) | latency p50 | ms | 93.978 | 93.978 | 93.978 | 1 |
| records_list (recording) | latency p95 | ms | 98.344 | 98.344 | 98.344 | 1 |
| records_list (recording) | latency p99 | ms | 158.021 | 158.021 | 158.021 | 1 |
| schedule_add (after stop) | latency max | ms | 521.019 | 521.019 | 521.019 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.395 | 6.395 | 6.395 | 1 |
| schedule_add (after stop) | latency p95 | ms | 135.542 | 135.542 | 135.542 | 1 |
| schedule_add (after stop) | latency p99 | ms | 521.019 | 521.019 | 521.019 | 1 |
| schedule_add (before recording) | latency max | ms | 124.887 | 124.887 | 124.887 | 1 |
| schedule_add (before recording) | latency p50 | ms | 14.406 | 14.406 | 14.406 | 1 |
| schedule_add (before recording) | latency p95 | ms | 122.913 | 122.913 | 122.913 | 1 |
| schedule_add (before recording) | latency p99 | ms | 124.887 | 124.887 | 124.887 | 1 |
| schedule_add (recording) | latency max | ms | 894.026 | 894.026 | 894.026 | 1 |
| schedule_add (recording) | latency p50 | ms | 14.494 | 14.494 | 14.494 | 1 |
| schedule_add (recording) | latency p95 | ms | 124.888 | 124.888 | 124.888 | 1 |
| schedule_add (recording) | latency p99 | ms | 134.961 | 134.961 | 134.961 | 1 |
| whole_run | cgroup_peak | bytes | 911364096 | 911364096 | 911364096 | 1 |
| whole_run | cpu_ms | ms | 130580 | 130580 | 130580 | 1 |
| whole_run | database_file_updates | count | 24 | 24 | 24 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 332554240 | 332554240 | 332554240 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
