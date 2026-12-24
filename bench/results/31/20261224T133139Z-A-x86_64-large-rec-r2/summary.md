# A (x86_64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T13:31:39+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 13.558 | 13.558 | 13.558 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 5.402 | 5.402 | 5.402 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.119 | 12.119 | 12.119 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 13.558 | 13.558 | 13.558 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.367 | 3.367 | 3.367 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.935 | 1.935 | 1.935 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.307 | 3.307 | 3.307 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.367 | 3.367 | 3.367 | 1 |
| programs_by_service (recording) | latency max | ms | 13.711 | 13.711 | 13.711 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.243 | 2.243 | 2.243 | 1 |
| programs_by_service (recording) | latency p95 | ms | 4.259 | 4.259 | 4.259 | 1 |
| programs_by_service (recording) | latency p99 | ms | 5.623 | 5.623 | 5.623 | 1 |
| record_by_id (after stop) | latency max | ms | 413.726 | 413.726 | 413.726 | 1 |
| record_by_id (after stop) | latency p50 | ms | 11.753 | 11.753 | 11.753 | 1 |
| record_by_id (after stop) | latency p95 | ms | 341.683 | 341.683 | 341.683 | 1 |
| record_by_id (after stop) | latency p99 | ms | 413.726 | 413.726 | 413.726 | 1 |
| record_by_id (before recording) | latency max | ms | 37.534 | 37.534 | 37.534 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.858 | 3.858 | 3.858 | 1 |
| record_by_id (before recording) | latency p95 | ms | 14.018 | 14.018 | 14.018 | 1 |
| record_by_id (before recording) | latency p99 | ms | 37.534 | 37.534 | 37.534 | 1 |
| record_by_id (recording) | latency max | ms | 190.683 | 190.683 | 190.683 | 1 |
| record_by_id (recording) | latency p50 | ms | 4.019 | 4.019 | 4.019 | 1 |
| record_by_id (recording) | latency p95 | ms | 15 | 15 | 15 | 1 |
| record_by_id (recording) | latency p99 | ms | 63.18 | 63.18 | 63.18 | 1 |
| record_delete (recording) | latency max | ms | 845.693 | 845.693 | 845.693 | 1 |
| record_delete (recording) | latency p50 | ms | 28.383 | 28.383 | 28.383 | 1 |
| record_delete (recording) | latency p95 | ms | 586.245 | 586.245 | 586.245 | 1 |
| record_delete (recording) | latency p99 | ms | 845.693 | 845.693 | 845.693 | 1 |
| recording | cgroup_current max | bytes | 826134528 | 826134528 | 826134528 | 1 |
| recording | cgroup_current p50 | bytes | 815857664 | 815857664 | 815857664 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644553 | 644553 | 644553 | 1 |
| recording | packets p50 | packets | 640893 | 640893 | 640893 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 472.542 | 472.542 | 472.542 | 1 |
| recording | start_delay p50 | ms | 36.892 | 36.892 | 36.892 | 1 |
| recording | start_request max | ms | 440.712 | 440.712 | 440.712 | 1 |
| recording | start_request p50 | ms | 18.307 | 18.307 | 18.307 | 1 |
| recording | stop_delay max | ms | 563.478 | 563.478 | 563.478 | 1 |
| recording | stop_delay p50 | ms | -4.577 | -4.577 | -4.577 | 1 |
| recording | stop_request max | ms | 570.67 | 570.67 | 570.67 | 1 |
| recording | stop_request p50 | ms | 0.587 | 0.587 | 0.587 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 68 | 68 | 68 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1426.186 | 1426.186 | 1426.186 | 1 |
| records_list (after stop) | latency p50 | ms | 695.477 | 695.477 | 695.477 | 1 |
| records_list (after stop) | latency p95 | ms | 1325.909 | 1325.909 | 1325.909 | 1 |
| records_list (after stop) | latency p99 | ms | 1426.186 | 1426.186 | 1426.186 | 1 |
| records_list (before recording) | latency max | ms | 726.898 | 726.898 | 726.898 | 1 |
| records_list (before recording) | latency p50 | ms | 595.332 | 595.332 | 595.332 | 1 |
| records_list (before recording) | latency p95 | ms | 676.329 | 676.329 | 676.329 | 1 |
| records_list (before recording) | latency p99 | ms | 726.898 | 726.898 | 726.898 | 1 |
| records_list (recording) | latency max | ms | 834.019 | 834.019 | 834.019 | 1 |
| records_list (recording) | latency p50 | ms | 626.49 | 626.49 | 626.49 | 1 |
| records_list (recording) | latency p95 | ms | 751.481 | 751.481 | 751.481 | 1 |
| records_list (recording) | latency p99 | ms | 783.859 | 783.859 | 783.859 | 1 |
| whole_run | cgroup_peak | bytes | 874971136 | 874971136 | 874971136 | 1 |
| whole_run | cpu_ms | ms | 310990 | 310990 | 310990 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 38 | 38 | 38 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 302841856 | 302841856 | 302841856 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
