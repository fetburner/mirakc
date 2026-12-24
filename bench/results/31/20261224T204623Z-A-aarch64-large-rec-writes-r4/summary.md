# A (aarch64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:46:24+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 5.015 | 5.015 | 5.015 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.107 | 2.107 | 2.107 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.401 | 4.401 | 4.401 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 5.015 | 5.015 | 5.015 | 1 |
| programs_by_service (before recording) | latency max | ms | 9.827 | 9.827 | 9.827 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.116 | 1.116 | 1.116 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.552 | 1.552 | 1.552 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 9.827 | 9.827 | 9.827 | 1 |
| programs_by_service (recording) | latency max | ms | 4.805 | 4.805 | 4.805 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.248 | 1.248 | 1.248 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.573 | 1.573 | 1.573 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.621 | 2.621 | 2.621 | 1 |
| record_by_id (after stop) | latency max | ms | 249.912 | 249.912 | 249.912 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.933 | 4.933 | 4.933 | 1 |
| record_by_id (after stop) | latency p95 | ms | 246.461 | 246.461 | 246.461 | 1 |
| record_by_id (after stop) | latency p99 | ms | 249.912 | 249.912 | 249.912 | 1 |
| record_by_id (before recording) | latency max | ms | 270.082 | 270.082 | 270.082 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.478 | 1.478 | 1.478 | 1 |
| record_by_id (before recording) | latency p95 | ms | 10.765 | 10.765 | 10.765 | 1 |
| record_by_id (before recording) | latency p99 | ms | 270.082 | 270.082 | 270.082 | 1 |
| record_by_id (recording) | latency max | ms | 1019.54 | 1019.54 | 1019.54 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.438 | 1.438 | 1.438 | 1 |
| record_by_id (recording) | latency p95 | ms | 100.427 | 100.427 | 100.427 | 1 |
| record_by_id (recording) | latency p99 | ms | 290.125 | 290.125 | 290.125 | 1 |
| record_delete (recording) | latency max | ms | 379.718 | 379.718 | 379.718 | 1 |
| record_delete (recording) | latency p50 | ms | 10.79 | 10.79 | 10.79 | 1 |
| record_delete (recording) | latency p95 | ms | 315.07 | 315.07 | 315.07 | 1 |
| record_delete (recording) | latency p99 | ms | 379.718 | 379.718 | 379.718 | 1 |
| recording | cgroup_current max | bytes | 856666112 | 856666112 | 856666112 | 1 |
| recording | cgroup_current p50 | bytes | 849371136 | 849371136 | 849371136 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642810 | 642810 | 642810 | 1 |
| recording | packets p50 | packets | 639324 | 639324 | 639324 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 150.943 | 150.943 | 150.943 | 1 |
| recording | start_delay p50 | ms | 15.249 | 15.249 | 15.249 | 1 |
| recording | start_request max | ms | 356.659 | 356.659 | 356.659 | 1 |
| recording | start_request p50 | ms | 6.645 | 6.645 | 6.645 | 1 |
| recording | stop_delay max | ms | 158.937 | 158.937 | 158.937 | 1 |
| recording | stop_delay p50 | ms | -0.206 | -0.206 | -0.206 | 1 |
| recording | stop_request max | ms | 166.599 | 166.599 | 166.599 | 1 |
| recording | stop_request p50 | ms | 5.163 | 5.163 | 5.163 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 601.443 | 601.443 | 601.443 | 1 |
| records_list (after stop) | latency p50 | ms | 346.732 | 346.732 | 346.732 | 1 |
| records_list (after stop) | latency p95 | ms | 556.217 | 556.217 | 556.217 | 1 |
| records_list (after stop) | latency p99 | ms | 601.443 | 601.443 | 601.443 | 1 |
| records_list (before recording) | latency max | ms | 402.332 | 402.332 | 402.332 | 1 |
| records_list (before recording) | latency p50 | ms | 336.91 | 336.91 | 336.91 | 1 |
| records_list (before recording) | latency p95 | ms | 388.688 | 388.688 | 388.688 | 1 |
| records_list (before recording) | latency p99 | ms | 402.332 | 402.332 | 402.332 | 1 |
| records_list (recording) | latency max | ms | 446.009 | 446.009 | 446.009 | 1 |
| records_list (recording) | latency p50 | ms | 345.425 | 345.425 | 345.425 | 1 |
| records_list (recording) | latency p95 | ms | 385.222 | 385.222 | 385.222 | 1 |
| records_list (recording) | latency p99 | ms | 416.986 | 416.986 | 416.986 | 1 |
| schedule_add (after stop) | latency max | ms | 463.68 | 463.68 | 463.68 | 1 |
| schedule_add (after stop) | latency p50 | ms | 125.827 | 125.827 | 125.827 | 1 |
| schedule_add (after stop) | latency p95 | ms | 394.467 | 394.467 | 394.467 | 1 |
| schedule_add (after stop) | latency p99 | ms | 463.68 | 463.68 | 463.68 | 1 |
| schedule_add (before recording) | latency max | ms | 480.378 | 480.378 | 480.378 | 1 |
| schedule_add (before recording) | latency p50 | ms | 108.871 | 108.871 | 108.871 | 1 |
| schedule_add (before recording) | latency p95 | ms | 224.613 | 224.613 | 224.613 | 1 |
| schedule_add (before recording) | latency p99 | ms | 381.489 | 381.489 | 381.489 | 1 |
| schedule_add (recording) | latency max | ms | 531.068 | 531.068 | 531.068 | 1 |
| schedule_add (recording) | latency p50 | ms | 111.634 | 111.634 | 111.634 | 1 |
| schedule_add (recording) | latency p95 | ms | 217.139 | 217.139 | 217.139 | 1 |
| schedule_add (recording) | latency p99 | ms | 344.476 | 344.476 | 344.476 | 1 |
| whole_run | cgroup_peak | bytes | 906444800 | 906444800 | 906444800 | 1 |
| whole_run | cpu_ms | ms | 245200 | 245200 | 245200 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 317517824 | 317517824 | 317517824 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
