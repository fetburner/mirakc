# A (aarch64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T14:35:35+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.899 | 10.899 | 10.899 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.032 | 4.032 | 4.032 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.749 | 7.749 | 7.749 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.899 | 10.899 | 10.899 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.488 | 2.488 | 2.488 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.67 | 1.67 | 1.67 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.271 | 2.271 | 2.271 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.488 | 2.488 | 2.488 | 1 |
| programs_by_service (recording) | latency max | ms | 4.949 | 4.949 | 4.949 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.919 | 1.919 | 1.919 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.733 | 2.733 | 2.733 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.153 | 3.153 | 3.153 | 1 |
| record_by_id (after stop) | latency max | ms | 356.557 | 356.557 | 356.557 | 1 |
| record_by_id (after stop) | latency p50 | ms | 11.217 | 11.217 | 11.217 | 1 |
| record_by_id (after stop) | latency p95 | ms | 350.419 | 350.419 | 350.419 | 1 |
| record_by_id (after stop) | latency p99 | ms | 356.557 | 356.557 | 356.557 | 1 |
| record_by_id (before recording) | latency max | ms | 149.658 | 149.658 | 149.658 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.345 | 2.345 | 2.345 | 1 |
| record_by_id (before recording) | latency p95 | ms | 25.563 | 25.563 | 25.563 | 1 |
| record_by_id (before recording) | latency p99 | ms | 149.658 | 149.658 | 149.658 | 1 |
| record_by_id (recording) | latency max | ms | 304.703 | 304.703 | 304.703 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.63 | 2.63 | 2.63 | 1 |
| record_by_id (recording) | latency p95 | ms | 143.076 | 143.076 | 143.076 | 1 |
| record_by_id (recording) | latency p99 | ms | 152.778 | 152.778 | 152.778 | 1 |
| record_delete (recording) | latency max | ms | 434.607 | 434.607 | 434.607 | 1 |
| record_delete (recording) | latency p50 | ms | 14.344 | 14.344 | 14.344 | 1 |
| record_delete (recording) | latency p95 | ms | 332.104 | 332.104 | 332.104 | 1 |
| record_delete (recording) | latency p99 | ms | 434.607 | 434.607 | 434.607 | 1 |
| recording | cgroup_current max | bytes | 855207936 | 855207936 | 855207936 | 1 |
| recording | cgroup_current p50 | bytes | 840900608 | 840900608 | 840900608 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 643333 | 643333 | 643333 | 1 |
| recording | packets p50 | packets | 639847 | 639847 | 639847 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 358.673 | 358.673 | 358.673 | 1 |
| recording | start_delay p50 | ms | 26.678 | 26.678 | 26.678 | 1 |
| recording | start_request max | ms | 344.359 | 344.359 | 344.359 | 1 |
| recording | start_request p50 | ms | 24.856 | 24.856 | 24.856 | 1 |
| recording | stop_delay max | ms | 324.664 | 324.664 | 324.664 | 1 |
| recording | stop_delay p50 | ms | -3.892 | -3.892 | -3.892 | 1 |
| recording | stop_request max | ms | 328.246 | 328.246 | 328.246 | 1 |
| recording | stop_request p50 | ms | 0.781 | 0.781 | 0.781 | 1 |
| recording | truncated_bytes max | bytes | 160 | 160 | 160 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 918.909 | 918.909 | 918.909 | 1 |
| records_list (after stop) | latency p50 | ms | 470.959 | 470.959 | 470.959 | 1 |
| records_list (after stop) | latency p95 | ms | 887.077 | 887.077 | 887.077 | 1 |
| records_list (after stop) | latency p99 | ms | 918.909 | 918.909 | 918.909 | 1 |
| records_list (before recording) | latency max | ms | 519.981 | 519.981 | 519.981 | 1 |
| records_list (before recording) | latency p50 | ms | 436.313 | 436.313 | 436.313 | 1 |
| records_list (before recording) | latency p95 | ms | 470.261 | 470.261 | 470.261 | 1 |
| records_list (before recording) | latency p99 | ms | 519.981 | 519.981 | 519.981 | 1 |
| records_list (recording) | latency max | ms | 586.871 | 586.871 | 586.871 | 1 |
| records_list (recording) | latency p50 | ms | 467.672 | 467.672 | 467.672 | 1 |
| records_list (recording) | latency p95 | ms | 559.655 | 559.655 | 559.655 | 1 |
| records_list (recording) | latency p99 | ms | 576.255 | 576.255 | 576.255 | 1 |
| whole_run | cgroup_peak | bytes | 916508672 | 916508672 | 916508672 | 1 |
| whole_run | cpu_ms | ms | 268890 | 268890 | 268890 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 319422464 | 319422464 | 319422464 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
