# B-delete (aarch64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:40:12+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 134.341 | 134.341 | 134.341 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.64 | 6.64 | 6.64 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.427 | 13.427 | 13.427 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 134.341 | 134.341 | 134.341 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.58 | 2.58 | 2.58 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.361 | 1.361 | 1.361 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.209 | 2.209 | 2.209 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.58 | 2.58 | 2.58 | 1 |
| programs_by_service (recording) | latency max | ms | 4.701 | 4.701 | 4.701 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.783 | 1.783 | 1.783 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.62 | 2.62 | 2.62 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.295 | 3.295 | 3.295 | 1 |
| record_by_id (after stop) | latency max | ms | 488.191 | 488.191 | 488.191 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.453 | 8.453 | 8.453 | 1 |
| record_by_id (after stop) | latency p95 | ms | 17.309 | 17.309 | 17.309 | 1 |
| record_by_id (after stop) | latency p99 | ms | 488.191 | 488.191 | 488.191 | 1 |
| record_by_id (before recording) | latency max | ms | 56.892 | 56.892 | 56.892 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.228 | 3.228 | 3.228 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.801 | 4.801 | 4.801 | 1 |
| record_by_id (before recording) | latency p99 | ms | 56.892 | 56.892 | 56.892 | 1 |
| record_by_id (recording) | latency max | ms | 598.848 | 598.848 | 598.848 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.267 | 3.267 | 3.267 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.471 | 5.471 | 5.471 | 1 |
| record_by_id (recording) | latency p99 | ms | 66.884 | 66.884 | 66.884 | 1 |
| record_delete (recording) | latency max | ms | 148.875 | 148.875 | 148.875 | 1 |
| record_delete (recording) | latency p50 | ms | 16.045 | 16.045 | 16.045 | 1 |
| record_delete (recording) | latency p95 | ms | 132.802 | 132.802 | 132.802 | 1 |
| record_delete (recording) | latency p99 | ms | 148.875 | 148.875 | 148.875 | 1 |
| recording | cgroup_current max | bytes | 850714624 | 850714624 | 850714624 | 1 |
| recording | cgroup_current p50 | bytes | 828858368 | 828858368 | 828858368 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638627 | 638627 | 638627 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 149.472 | 149.472 | 149.472 | 1 |
| recording | start_delay p50 | ms | 27.149 | 27.149 | 27.149 | 1 |
| recording | start_request max | ms | 146.39 | 146.39 | 146.39 | 1 |
| recording | start_request p50 | ms | 9.059 | 9.059 | 9.059 | 1 |
| recording | stop_delay max | ms | 56.74 | 56.74 | 56.74 | 1 |
| recording | stop_delay p50 | ms | -4.457 | -4.457 | -4.457 | 1 |
| recording | stop_request max | ms | 61.81 | 61.81 | 61.81 | 1 |
| recording | stop_request p50 | ms | 1.467 | 1.467 | 1.467 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 94 | 94 | 94 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 734.851 | 734.851 | 734.851 | 1 |
| records_list (after stop) | latency p50 | ms | 117.257 | 117.257 | 117.257 | 1 |
| records_list (after stop) | latency p95 | ms | 206.049 | 206.049 | 206.049 | 1 |
| records_list (after stop) | latency p99 | ms | 734.851 | 734.851 | 734.851 | 1 |
| records_list (before recording) | latency max | ms | 212.26 | 212.26 | 212.26 | 1 |
| records_list (before recording) | latency p50 | ms | 98.324 | 98.324 | 98.324 | 1 |
| records_list (before recording) | latency p95 | ms | 101.098 | 101.098 | 101.098 | 1 |
| records_list (before recording) | latency p99 | ms | 212.26 | 212.26 | 212.26 | 1 |
| records_list (recording) | latency max | ms | 650.34 | 650.34 | 650.34 | 1 |
| records_list (recording) | latency p50 | ms | 96.72 | 96.72 | 96.72 | 1 |
| records_list (recording) | latency p95 | ms | 100.995 | 100.995 | 100.995 | 1 |
| records_list (recording) | latency p99 | ms | 197.798 | 197.798 | 197.798 | 1 |
| schedule_add (after stop) | latency max | ms | 692.719 | 692.719 | 692.719 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.882 | 6.882 | 6.882 | 1 |
| schedule_add (after stop) | latency p95 | ms | 165.471 | 165.471 | 165.471 | 1 |
| schedule_add (after stop) | latency p99 | ms | 692.719 | 692.719 | 692.719 | 1 |
| schedule_add (before recording) | latency max | ms | 143.346 | 143.346 | 143.346 | 1 |
| schedule_add (before recording) | latency p50 | ms | 16.385 | 16.385 | 16.385 | 1 |
| schedule_add (before recording) | latency p95 | ms | 126.572 | 126.572 | 126.572 | 1 |
| schedule_add (before recording) | latency p99 | ms | 143.346 | 143.346 | 143.346 | 1 |
| schedule_add (recording) | latency max | ms | 674.102 | 674.102 | 674.102 | 1 |
| schedule_add (recording) | latency p50 | ms | 16.731 | 16.731 | 16.731 | 1 |
| schedule_add (recording) | latency p95 | ms | 131.199 | 131.199 | 131.199 | 1 |
| schedule_add (recording) | latency p99 | ms | 147.938 | 147.938 | 147.938 | 1 |
| whole_run | cgroup_peak | bytes | 879546368 | 879546368 | 879546368 | 1 |
| whole_run | cpu_ms | ms | 135600 | 135600 | 135600 | 1 |
| whole_run | database_file_updates | count | 1255 | 1255 | 1255 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 332447744 | 332447744 | 332447744 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
