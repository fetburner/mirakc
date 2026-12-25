# A (aarch64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:32:25+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.124 | 10.124 | 10.124 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.432 | 3.432 | 3.432 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.941 | 9.941 | 9.941 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.124 | 10.124 | 10.124 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.61 | 2.61 | 2.61 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.662 | 1.662 | 1.662 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.21 | 2.21 | 2.21 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.61 | 2.61 | 2.61 | 1 |
| programs_by_service (recording) | latency max | ms | 13.654 | 13.654 | 13.654 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.878 | 1.878 | 1.878 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.559 | 2.559 | 2.559 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.003 | 4.003 | 4.003 | 1 |
| record_by_id (after stop) | latency max | ms | 378.449 | 378.449 | 378.449 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.795 | 8.795 | 8.795 | 1 |
| record_by_id (after stop) | latency p95 | ms | 373.74 | 373.74 | 373.74 | 1 |
| record_by_id (after stop) | latency p99 | ms | 378.449 | 378.449 | 378.449 | 1 |
| record_by_id (before recording) | latency max | ms | 150.803 | 150.803 | 150.803 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.637 | 2.637 | 2.637 | 1 |
| record_by_id (before recording) | latency p95 | ms | 73.059 | 73.059 | 73.059 | 1 |
| record_by_id (before recording) | latency p99 | ms | 150.803 | 150.803 | 150.803 | 1 |
| record_by_id (recording) | latency max | ms | 246.826 | 246.826 | 246.826 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.549 | 2.549 | 2.549 | 1 |
| record_by_id (recording) | latency p95 | ms | 48.425 | 48.425 | 48.425 | 1 |
| record_by_id (recording) | latency p99 | ms | 158.551 | 158.551 | 158.551 | 1 |
| record_delete (recording) | latency max | ms | 727.1 | 727.1 | 727.1 | 1 |
| record_delete (recording) | latency p50 | ms | 14.842 | 14.842 | 14.842 | 1 |
| record_delete (recording) | latency p95 | ms | 439.561 | 439.561 | 439.561 | 1 |
| record_delete (recording) | latency p99 | ms | 727.1 | 727.1 | 727.1 | 1 |
| recording | cgroup_current max | bytes | 844775424 | 844775424 | 844775424 | 1 |
| recording | cgroup_current p50 | bytes | 827768832 | 827768832 | 827768832 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 647168 | 647168 | 647168 | 1 |
| recording | packets p50 | packets | 640196 | 640196 | 640196 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 484.469 | 484.469 | 484.469 | 1 |
| recording | start_delay p50 | ms | 28.318 | 28.318 | 28.318 | 1 |
| recording | start_request max | ms | 469.91 | 469.91 | 469.91 | 1 |
| recording | start_request p50 | ms | 74.05 | 74.05 | 74.05 | 1 |
| recording | stop_delay max | ms | 385.043 | 385.043 | 385.043 | 1 |
| recording | stop_delay p50 | ms | -3.54 | -3.54 | -3.54 | 1 |
| recording | stop_request max | ms | 387.362 | 387.362 | 387.362 | 1 |
| recording | stop_request p50 | ms | 3.527 | 3.527 | 3.527 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 984.497 | 984.497 | 984.497 | 1 |
| records_list (after stop) | latency p50 | ms | 491.079 | 491.079 | 491.079 | 1 |
| records_list (after stop) | latency p95 | ms | 859.367 | 859.367 | 859.367 | 1 |
| records_list (after stop) | latency p99 | ms | 984.497 | 984.497 | 984.497 | 1 |
| records_list (before recording) | latency max | ms | 572.126 | 572.126 | 572.126 | 1 |
| records_list (before recording) | latency p50 | ms | 466.901 | 466.901 | 466.901 | 1 |
| records_list (before recording) | latency p95 | ms | 542.981 | 542.981 | 542.981 | 1 |
| records_list (before recording) | latency p99 | ms | 572.126 | 572.126 | 572.126 | 1 |
| records_list (recording) | latency max | ms | 856.734 | 856.734 | 856.734 | 1 |
| records_list (recording) | latency p50 | ms | 493.272 | 493.272 | 493.272 | 1 |
| records_list (recording) | latency p95 | ms | 565.331 | 565.331 | 565.331 | 1 |
| records_list (recording) | latency p99 | ms | 600.296 | 600.296 | 600.296 | 1 |
| whole_run | cgroup_peak | bytes | 888549376 | 888549376 | 888549376 | 1 |
| whole_run | cpu_ms | ms | 277650 | 277650 | 277650 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 310185984 | 310185984 | 310185984 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
