# A (aarch64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:00:10+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.643 | 10.643 | 10.643 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.367 | 6.367 | 6.367 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.23 | 10.23 | 10.23 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.643 | 10.643 | 10.643 | 1 |
| programs_by_service (before recording) | latency max | ms | 9.111 | 9.111 | 9.111 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.696 | 1.696 | 1.696 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.129 | 2.129 | 2.129 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 9.111 | 9.111 | 9.111 | 1 |
| programs_by_service (recording) | latency max | ms | 4.415 | 4.415 | 4.415 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.851 | 1.851 | 1.851 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.481 | 2.481 | 2.481 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.681 | 3.681 | 3.681 | 1 |
| record_by_id (after stop) | latency max | ms | 892.51 | 892.51 | 892.51 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.545 | 8.545 | 8.545 | 1 |
| record_by_id (after stop) | latency p95 | ms | 359.992 | 359.992 | 359.992 | 1 |
| record_by_id (after stop) | latency p99 | ms | 892.51 | 892.51 | 892.51 | 1 |
| record_by_id (before recording) | latency max | ms | 247.941 | 247.941 | 247.941 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.523 | 2.523 | 2.523 | 1 |
| record_by_id (before recording) | latency p95 | ms | 179.253 | 179.253 | 179.253 | 1 |
| record_by_id (before recording) | latency p99 | ms | 247.941 | 247.941 | 247.941 | 1 |
| record_by_id (recording) | latency max | ms | 429.535 | 429.535 | 429.535 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.548 | 2.548 | 2.548 | 1 |
| record_by_id (recording) | latency p95 | ms | 286.754 | 286.754 | 286.754 | 1 |
| record_by_id (recording) | latency p99 | ms | 394.587 | 394.587 | 394.587 | 1 |
| record_delete (recording) | latency max | ms | 415.11 | 415.11 | 415.11 | 1 |
| record_delete (recording) | latency p50 | ms | 13.77 | 13.77 | 13.77 | 1 |
| record_delete (recording) | latency p95 | ms | 321.529 | 321.529 | 321.529 | 1 |
| record_delete (recording) | latency p99 | ms | 415.11 | 415.11 | 415.11 | 1 |
| recording | cgroup_current max | bytes | 842702848 | 842702848 | 842702848 | 1 |
| recording | cgroup_current p50 | bytes | 814268416 | 814268416 | 814268416 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644204 | 644204 | 644204 | 1 |
| recording | packets p50 | packets | 639847 | 639847 | 639847 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 390.175 | 390.175 | 390.175 | 1 |
| recording | start_delay p50 | ms | 22.911 | 22.911 | 22.911 | 1 |
| recording | start_request max | ms | 396.023 | 396.023 | 396.023 | 1 |
| recording | start_request p50 | ms | 72.667 | 72.667 | 72.667 | 1 |
| recording | stop_delay max | ms | 391.361 | 391.361 | 391.361 | 1 |
| recording | stop_delay p50 | ms | -3.135 | -3.135 | -3.135 | 1 |
| recording | stop_request max | ms | 405.466 | 405.466 | 405.466 | 1 |
| recording | stop_request p50 | ms | 0.472 | 0.472 | 0.472 | 1 |
| recording | truncated_bytes max | bytes | 176 | 176 | 176 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 927.818 | 927.818 | 927.818 | 1 |
| records_list (after stop) | latency p50 | ms | 458.166 | 458.166 | 458.166 | 1 |
| records_list (after stop) | latency p95 | ms | 927.364 | 927.364 | 927.364 | 1 |
| records_list (after stop) | latency p99 | ms | 927.818 | 927.818 | 927.818 | 1 |
| records_list (before recording) | latency max | ms | 721.633 | 721.633 | 721.633 | 1 |
| records_list (before recording) | latency p50 | ms | 424.763 | 424.763 | 424.763 | 1 |
| records_list (before recording) | latency p95 | ms | 509.948 | 509.948 | 509.948 | 1 |
| records_list (before recording) | latency p99 | ms | 721.633 | 721.633 | 721.633 | 1 |
| records_list (recording) | latency max | ms | 571.152 | 571.152 | 571.152 | 1 |
| records_list (recording) | latency p50 | ms | 455.171 | 455.171 | 455.171 | 1 |
| records_list (recording) | latency p95 | ms | 541.614 | 541.614 | 541.614 | 1 |
| records_list (recording) | latency p99 | ms | 553.963 | 553.963 | 553.963 | 1 |
| whole_run | cgroup_peak | bytes | 895422464 | 895422464 | 895422464 | 1 |
| whole_run | cpu_ms | ms | 259100 | 259100 | 259100 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 306720768 | 306720768 | 306720768 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
