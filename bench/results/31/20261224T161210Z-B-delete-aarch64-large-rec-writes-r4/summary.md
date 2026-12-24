# B-delete (aarch64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T16:12:10+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.19 | 11.19 | 11.19 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.228 | 6.228 | 6.228 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.169 | 10.169 | 10.169 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.19 | 11.19 | 11.19 | 1 |
| programs_by_service (before recording) | latency max | ms | 116.383 | 116.383 | 116.383 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.379 | 1.379 | 1.379 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.126 | 2.126 | 2.126 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 116.383 | 116.383 | 116.383 | 1 |
| programs_by_service (recording) | latency max | ms | 4.755 | 4.755 | 4.755 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.6 | 1.6 | 1.6 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.131 | 2.131 | 2.131 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.637 | 2.637 | 2.637 | 1 |
| record_by_id (after stop) | latency max | ms | 556.992 | 556.992 | 556.992 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.174 | 8.174 | 8.174 | 1 |
| record_by_id (after stop) | latency p95 | ms | 72.222 | 72.222 | 72.222 | 1 |
| record_by_id (after stop) | latency p99 | ms | 556.992 | 556.992 | 556.992 | 1 |
| record_by_id (before recording) | latency max | ms | 5.718 | 5.718 | 5.718 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.496 | 3.496 | 3.496 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.497 | 5.497 | 5.497 | 1 |
| record_by_id (before recording) | latency p99 | ms | 5.718 | 5.718 | 5.718 | 1 |
| record_by_id (recording) | latency max | ms | 510.177 | 510.177 | 510.177 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.308 | 3.308 | 3.308 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.651 | 5.651 | 5.651 | 1 |
| record_by_id (recording) | latency p99 | ms | 61.108 | 61.108 | 61.108 | 1 |
| record_delete (recording) | latency max | ms | 194.662 | 194.662 | 194.662 | 1 |
| record_delete (recording) | latency p50 | ms | 12.472 | 12.472 | 12.472 | 1 |
| record_delete (recording) | latency p95 | ms | 120.674 | 120.674 | 120.674 | 1 |
| record_delete (recording) | latency p99 | ms | 194.662 | 194.662 | 194.662 | 1 |
| recording | cgroup_current max | bytes | 999436288 | 999436288 | 999436288 | 1 |
| recording | cgroup_current p50 | bytes | 977829888 | 977829888 | 977829888 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640021 | 640021 | 640021 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 99.263 | 99.263 | 99.263 | 1 |
| recording | start_delay p50 | ms | 25.999 | 25.999 | 25.999 | 1 |
| recording | start_request max | ms | 82.467 | 82.467 | 82.467 | 1 |
| recording | start_request p50 | ms | 7.988 | 7.988 | 7.988 | 1 |
| recording | stop_delay max | ms | 108.94 | 108.94 | 108.94 | 1 |
| recording | stop_delay p50 | ms | -4.987 | -4.987 | -4.987 | 1 |
| recording | stop_request max | ms | 117.673 | 117.673 | 117.673 | 1 |
| recording | stop_request p50 | ms | 2.147 | 2.147 | 2.147 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 608.36 | 608.36 | 608.36 | 1 |
| records_list (after stop) | latency p50 | ms | 111.487 | 111.487 | 111.487 | 1 |
| records_list (after stop) | latency p95 | ms | 137.973 | 137.973 | 137.973 | 1 |
| records_list (after stop) | latency p99 | ms | 608.36 | 608.36 | 608.36 | 1 |
| records_list (before recording) | latency max | ms | 201.851 | 201.851 | 201.851 | 1 |
| records_list (before recording) | latency p50 | ms | 95.625 | 95.625 | 95.625 | 1 |
| records_list (before recording) | latency p95 | ms | 107.747 | 107.747 | 107.747 | 1 |
| records_list (before recording) | latency p99 | ms | 201.851 | 201.851 | 201.851 | 1 |
| records_list (recording) | latency max | ms | 621.693 | 621.693 | 621.693 | 1 |
| records_list (recording) | latency p50 | ms | 96.706 | 96.706 | 96.706 | 1 |
| records_list (recording) | latency p95 | ms | 105.186 | 105.186 | 105.186 | 1 |
| records_list (recording) | latency p99 | ms | 133.277 | 133.277 | 133.277 | 1 |
| schedule_add (after stop) | latency max | ms | 617.664 | 617.664 | 617.664 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.237 | 6.237 | 6.237 | 1 |
| schedule_add (after stop) | latency p95 | ms | 134.453 | 134.453 | 134.453 | 1 |
| schedule_add (after stop) | latency p99 | ms | 617.664 | 617.664 | 617.664 | 1 |
| schedule_add (before recording) | latency max | ms | 141.073 | 141.073 | 141.073 | 1 |
| schedule_add (before recording) | latency p50 | ms | 13.619 | 13.619 | 13.619 | 1 |
| schedule_add (before recording) | latency p95 | ms | 125.938 | 125.938 | 125.938 | 1 |
| schedule_add (before recording) | latency p99 | ms | 141.073 | 141.073 | 141.073 | 1 |
| schedule_add (recording) | latency max | ms | 638.497 | 638.497 | 638.497 | 1 |
| schedule_add (recording) | latency p50 | ms | 14.629 | 14.629 | 14.629 | 1 |
| schedule_add (recording) | latency p95 | ms | 129.354 | 129.354 | 129.354 | 1 |
| schedule_add (recording) | latency p99 | ms | 139.044 | 139.044 | 139.044 | 1 |
| whole_run | cgroup_peak | bytes | 1059508224 | 1059508224 | 1059508224 | 1 |
| whole_run | cpu_ms | ms | 135190 | 135190 | 135190 | 1 |
| whole_run | database_file_updates | count | 1318 | 1318 | 1318 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 494510080 | 494510080 | 494510080 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
