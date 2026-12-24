# B-wal-16m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:42:09+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 140.81 | 140.81 | 140.81 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.827 | 6.827 | 6.827 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 17.25 | 17.25 | 17.25 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 140.81 | 140.81 | 140.81 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.234 | 2.234 | 2.234 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.422 | 1.422 | 1.422 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.088 | 2.088 | 2.088 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.234 | 2.234 | 2.234 | 1 |
| programs_by_service (recording) | latency max | ms | 4.662 | 4.662 | 4.662 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.682 | 1.682 | 1.682 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.369 | 2.369 | 2.369 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.265 | 3.265 | 3.265 | 1 |
| record_by_id (after stop) | latency max | ms | 135.355 | 135.355 | 135.355 | 1 |
| record_by_id (after stop) | latency p50 | ms | 9.143 | 9.143 | 9.143 | 1 |
| record_by_id (after stop) | latency p95 | ms | 16.265 | 16.265 | 16.265 | 1 |
| record_by_id (after stop) | latency p99 | ms | 135.355 | 135.355 | 135.355 | 1 |
| record_by_id (before recording) | latency max | ms | 56.007 | 56.007 | 56.007 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.791 | 3.791 | 3.791 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.645 | 5.645 | 5.645 | 1 |
| record_by_id (before recording) | latency p99 | ms | 56.007 | 56.007 | 56.007 | 1 |
| record_by_id (recording) | latency max | ms | 653.023 | 653.023 | 653.023 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.583 | 3.583 | 3.583 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.454 | 5.454 | 5.454 | 1 |
| record_by_id (recording) | latency p99 | ms | 31.022 | 31.022 | 31.022 | 1 |
| record_delete (recording) | latency max | ms | 176.43 | 176.43 | 176.43 | 1 |
| record_delete (recording) | latency p50 | ms | 10.959 | 10.959 | 10.959 | 1 |
| record_delete (recording) | latency p95 | ms | 134.108 | 134.108 | 134.108 | 1 |
| record_delete (recording) | latency p99 | ms | 176.43 | 176.43 | 176.43 | 1 |
| recording | cgroup_current max | bytes | 1030959104 | 1030959104 | 1030959104 | 1 |
| recording | cgroup_current p50 | bytes | 1014050816 | 1014050816 | 1014050816 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639847 | 639847 | 639847 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 90.283 | 90.283 | 90.283 | 1 |
| recording | start_delay p50 | ms | 25.489 | 25.489 | 25.489 | 1 |
| recording | start_request max | ms | 139.02 | 139.02 | 139.02 | 1 |
| recording | start_request p50 | ms | 6.726 | 6.726 | 6.726 | 1 |
| recording | stop_delay max | ms | 21.733 | 21.733 | 21.733 | 1 |
| recording | stop_delay p50 | ms | -3.601 | -3.601 | -3.601 | 1 |
| recording | stop_request max | ms | 30.38 | 30.38 | 30.38 | 1 |
| recording | stop_request p50 | ms | 0.933 | 0.933 | 0.933 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 94 | 94 | 94 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 353.74 | 353.74 | 353.74 | 1 |
| records_list (after stop) | latency p50 | ms | 119.297 | 119.297 | 119.297 | 1 |
| records_list (after stop) | latency p95 | ms | 149.284 | 149.284 | 149.284 | 1 |
| records_list (after stop) | latency p99 | ms | 353.74 | 353.74 | 353.74 | 1 |
| records_list (before recording) | latency max | ms | 215.248 | 215.248 | 215.248 | 1 |
| records_list (before recording) | latency p50 | ms | 99.971 | 99.971 | 99.971 | 1 |
| records_list (before recording) | latency p95 | ms | 107.749 | 107.749 | 107.749 | 1 |
| records_list (before recording) | latency p99 | ms | 215.248 | 215.248 | 215.248 | 1 |
| records_list (recording) | latency max | ms | 476.627 | 476.627 | 476.627 | 1 |
| records_list (recording) | latency p50 | ms | 100.892 | 100.892 | 100.892 | 1 |
| records_list (recording) | latency p95 | ms | 110.417 | 110.417 | 110.417 | 1 |
| records_list (recording) | latency p99 | ms | 177.952 | 177.952 | 177.952 | 1 |
| schedule_add (after stop) | latency max | ms | 307.613 | 307.613 | 307.613 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.429 | 6.429 | 6.429 | 1 |
| schedule_add (after stop) | latency p95 | ms | 118.082 | 118.082 | 118.082 | 1 |
| schedule_add (after stop) | latency p99 | ms | 307.613 | 307.613 | 307.613 | 1 |
| schedule_add (before recording) | latency max | ms | 142.094 | 142.094 | 142.094 | 1 |
| schedule_add (before recording) | latency p50 | ms | 4.315 | 4.315 | 4.315 | 1 |
| schedule_add (before recording) | latency p95 | ms | 127.288 | 127.288 | 127.288 | 1 |
| schedule_add (before recording) | latency p99 | ms | 130.623 | 130.623 | 130.623 | 1 |
| schedule_add (recording) | latency max | ms | 784.432 | 784.432 | 784.432 | 1 |
| schedule_add (recording) | latency p50 | ms | 3.246 | 3.246 | 3.246 | 1 |
| schedule_add (recording) | latency p95 | ms | 133.98 | 133.98 | 133.98 | 1 |
| schedule_add (recording) | latency p99 | ms | 146.715 | 146.715 | 146.715 | 1 |
| whole_run | cgroup_peak | bytes | 1095032832 | 1095032832 | 1095032832 | 1 |
| whole_run | cpu_ms | ms | 139890 | 139890 | 139890 | 1 |
| whole_run | database_file_updates | count | 27 | 27 | 27 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 545894400 | 545894400 | 545894400 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
