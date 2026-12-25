# A (x86_64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T07:50:52+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 5.422 | 5.422 | 5.422 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.531 | 2.531 | 2.531 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.931 | 4.931 | 4.931 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 5.422 | 5.422 | 5.422 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.039 | 4.039 | 4.039 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.139 | 1.139 | 1.139 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.329 | 2.329 | 2.329 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.039 | 4.039 | 4.039 | 1 |
| programs_by_service (recording) | latency max | ms | 3.606 | 3.606 | 3.606 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.172 | 1.172 | 1.172 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.544 | 1.544 | 1.544 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.817 | 2.817 | 2.817 | 1 |
| record_by_id (after stop) | latency max | ms | 200.413 | 200.413 | 200.413 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.851 | 4.851 | 4.851 | 1 |
| record_by_id (after stop) | latency p95 | ms | 182.928 | 182.928 | 182.928 | 1 |
| record_by_id (after stop) | latency p99 | ms | 200.413 | 200.413 | 200.413 | 1 |
| record_by_id (before recording) | latency max | ms | 16.618 | 16.618 | 16.618 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.19 | 1.19 | 1.19 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.578 | 2.578 | 2.578 | 1 |
| record_by_id (before recording) | latency p99 | ms | 16.618 | 16.618 | 16.618 | 1 |
| record_by_id (recording) | latency max | ms | 77.354 | 77.354 | 77.354 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.202 | 1.202 | 1.202 | 1 |
| record_by_id (recording) | latency p95 | ms | 9.84 | 9.84 | 9.84 | 1 |
| record_by_id (recording) | latency p99 | ms | 29.101 | 29.101 | 29.101 | 1 |
| record_delete (recording) | latency max | ms | 374.919 | 374.919 | 374.919 | 1 |
| record_delete (recording) | latency p50 | ms | 9.16 | 9.16 | 9.16 | 1 |
| record_delete (recording) | latency p95 | ms | 273.298 | 273.298 | 273.298 | 1 |
| record_delete (recording) | latency p99 | ms | 374.919 | 374.919 | 374.919 | 1 |
| recording | cgroup_current max | bytes | 832471040 | 832471040 | 832471040 | 1 |
| recording | cgroup_current p50 | bytes | 819605504 | 819605504 | 819605504 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642113 | 642113 | 642113 | 1 |
| recording | packets p50 | packets | 640196 | 640196 | 640196 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 294.846 | 294.846 | 294.846 | 1 |
| recording | start_delay p50 | ms | 26.009 | 26.009 | 26.009 | 1 |
| recording | start_request max | ms | 270.374 | 270.374 | 270.374 | 1 |
| recording | start_request p50 | ms | 12.328 | 12.328 | 12.328 | 1 |
| recording | stop_delay max | ms | 280.429 | 280.429 | 280.429 | 1 |
| recording | stop_delay p50 | ms | -5.556 | -5.556 | -5.556 | 1 |
| recording | stop_request max | ms | 288.33 | 288.33 | 288.33 | 1 |
| recording | stop_request p50 | ms | 3.815 | 3.815 | 3.815 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 56 | 56 | 56 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 657.27 | 657.27 | 657.27 | 1 |
| records_list (after stop) | latency p50 | ms | 280.299 | 280.299 | 280.299 | 1 |
| records_list (after stop) | latency p95 | ms | 573.018 | 573.018 | 573.018 | 1 |
| records_list (after stop) | latency p99 | ms | 657.27 | 657.27 | 657.27 | 1 |
| records_list (before recording) | latency max | ms | 367.971 | 367.971 | 367.971 | 1 |
| records_list (before recording) | latency p50 | ms | 323.168 | 323.168 | 323.168 | 1 |
| records_list (before recording) | latency p95 | ms | 356.424 | 356.424 | 356.424 | 1 |
| records_list (before recording) | latency p99 | ms | 367.971 | 367.971 | 367.971 | 1 |
| records_list (recording) | latency max | ms | 423.674 | 423.674 | 423.674 | 1 |
| records_list (recording) | latency p50 | ms | 349.654 | 349.654 | 349.654 | 1 |
| records_list (recording) | latency p95 | ms | 377.392 | 377.392 | 377.392 | 1 |
| records_list (recording) | latency p99 | ms | 399.914 | 399.914 | 399.914 | 1 |
| schedule_add (after stop) | latency max | ms | 341.4 | 341.4 | 341.4 | 1 |
| schedule_add (after stop) | latency p50 | ms | 52.697 | 52.697 | 52.697 | 1 |
| schedule_add (after stop) | latency p95 | ms | 282.238 | 282.238 | 282.238 | 1 |
| schedule_add (after stop) | latency p99 | ms | 341.4 | 341.4 | 341.4 | 1 |
| schedule_add (before recording) | latency max | ms | 327.048 | 327.048 | 327.048 | 1 |
| schedule_add (before recording) | latency p50 | ms | 88.179 | 88.179 | 88.179 | 1 |
| schedule_add (before recording) | latency p95 | ms | 195.806 | 195.806 | 195.806 | 1 |
| schedule_add (before recording) | latency p99 | ms | 272.272 | 272.272 | 272.272 | 1 |
| schedule_add (recording) | latency max | ms | 349.851 | 349.851 | 349.851 | 1 |
| schedule_add (recording) | latency p50 | ms | 113.154 | 113.154 | 113.154 | 1 |
| schedule_add (recording) | latency p95 | ms | 194.497 | 194.497 | 194.497 | 1 |
| schedule_add (recording) | latency p99 | ms | 324.24 | 324.24 | 324.24 | 1 |
| whole_run | cgroup_peak | bytes | 880115712 | 880115712 | 880115712 | 1 |
| whole_run | cpu_ms | ms | 283110 | 283110 | 283110 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 312819712 | 312819712 | 312819712 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
