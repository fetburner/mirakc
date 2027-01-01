# rw (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T18:21:18+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 3 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 3 |
| programs_by_service (after stop) | latency max | ms | 7.514 | 7.505 | 9.14 | 3 |
| programs_by_service (after stop) | latency p50 | ms | 2.884 | 2.861 | 3.489 | 3 |
| programs_by_service (after stop) | latency p95 | ms | 7.514 | 5.701 | 8.04 | 3 |
| programs_by_service (after stop) | latency p99 | ms | 7.514 | 7.505 | 9.14 | 3 |
| programs_by_service (before recording) | latency max | ms | 10.85 | 9.415 | 13.454 | 3 |
| programs_by_service (before recording) | latency p50 | ms | 1.36 | 1.322 | 1.39 | 3 |
| programs_by_service (before recording) | latency p95 | ms | 1.785 | 1.743 | 1.914 | 3 |
| programs_by_service (before recording) | latency p99 | ms | 5.557 | 5.256 | 6.886 | 3 |
| programs_by_service (recording) | latency max | ms | 17.69 | 15.907 | 22.304 | 3 |
| programs_by_service (recording) | latency p50 | ms | 1.386 | 1.334 | 1.452 | 3 |
| programs_by_service (recording) | latency p95 | ms | 1.836 | 1.801 | 2.168 | 3 |
| programs_by_service (recording) | latency p99 | ms | 8.187 | 8.067 | 9.915 | 3 |
| record_by_id (after stop) | latency max | ms | 8.769 | 8.109 | 22.82 | 3 |
| record_by_id (after stop) | latency p50 | ms | 4.303 | 3.674 | 4.329 | 3 |
| record_by_id (after stop) | latency p95 | ms | 8.079 | 7.022 | 12.353 | 3 |
| record_by_id (after stop) | latency p99 | ms | 8.769 | 8.109 | 22.82 | 3 |
| record_by_id (before recording) | latency max | ms | 22.455 | 21.872 | 35.814 | 3 |
| record_by_id (before recording) | latency p50 | ms | 1.269 | 1.261 | 1.387 | 3 |
| record_by_id (before recording) | latency p95 | ms | 1.928 | 1.856 | 2.177 | 3 |
| record_by_id (before recording) | latency p99 | ms | 13.11 | 11.63 | 16.037 | 3 |
| record_by_id (recording) | latency max | ms | 27.986 | 15.143 | 29.22 | 3 |
| record_by_id (recording) | latency p50 | ms | 1.329 | 1.289 | 1.457 | 3 |
| record_by_id (recording) | latency p95 | ms | 2.008 | 1.967 | 2.196 | 3 |
| record_by_id (recording) | latency p99 | ms | 12.601 | 7.332 | 20.149 | 3 |
| record_delete (recording) | latency max | ms | 24.671 | 18.501 | 26.808 | 3 |
| record_delete (recording) | latency p50 | ms | 2.453 | 2.269 | 2.496 | 3 |
| record_delete (recording) | latency p95 | ms | 22.253 | 8.245 | 26.497 | 3 |
| record_delete (recording) | latency p99 | ms | 24.671 | 18.501 | 26.808 | 3 |
| recording | cgroup_current max | bytes | 287936512 | 270467072 | 289353728 | 3 |
| recording | cgroup_current p50 | bytes | 286547968 | 269742080 | 288256000 | 3 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 3 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 3 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 3 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 3 |
| recording | packets max | packets | 212817 | 212817 | 212992 | 3 |
| recording | packets p50 | packets | 212643 | 212643 | 212817 | 3 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 3 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 3 |
| recording | start_delay max | ms | 34.027 | 33.81 | 36.1 | 3 |
| recording | start_delay p50 | ms | 27.447 | 27.014 | 27.573 | 3 |
| recording | start_request max | ms | 22.279 | 12.825 | 26.777 | 3 |
| recording | start_request p50 | ms | 8.277 | 7.684 | 8.344 | 3 |
| recording | stop_delay max | ms | 0.632 | 0.529 | 0.769 | 3 |
| recording | stop_delay p50 | ms | -6.641 | -13.516 | -5.968 | 3 |
| recording | stop_request max | ms | 1.689 | 1.684 | 17.858 | 3 |
| recording | stop_request p50 | ms | 0.728 | 0.505 | 0.819 | 3 |
| recording | truncated_bytes max | bytes | 132 | 132 | 132 | 3 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 132 | 3 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 3 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 3 |
| records_list (after stop) | latency max | ms | 27.885 | 24.691 | 33.981 | 3 |
| records_list (after stop) | latency p50 | ms | 15.393 | 15.045 | 15.734 | 3 |
| records_list (after stop) | latency p95 | ms | 21.142 | 18.316 | 26.939 | 3 |
| records_list (after stop) | latency p99 | ms | 27.885 | 24.691 | 33.981 | 3 |
| records_list (before recording) | latency max | ms | 28.5 | 25.639 | 44.367 | 3 |
| records_list (before recording) | latency p50 | ms | 10.826 | 10.025 | 10.984 | 3 |
| records_list (before recording) | latency p95 | ms | 14.17 | 13.974 | 14.382 | 3 |
| records_list (before recording) | latency p99 | ms | 17.776 | 17.074 | 18.038 | 3 |
| records_list (recording) | latency max | ms | 45.789 | 30.092 | 46.585 | 3 |
| records_list (recording) | latency p50 | ms | 11.226 | 10.466 | 11.389 | 3 |
| records_list (recording) | latency p95 | ms | 14.654 | 14.646 | 15.399 | 3 |
| records_list (recording) | latency p99 | ms | 21.053 | 19.652 | 26.142 | 3 |
| whole_run | cgroup_peak | bytes | 311001088 | 293978112 | 313098240 | 3 |
| whole_run | cpu_ms | ms | 18590 | 17950 | 19040 | 3 |
| whole_run | database_file_updates | count | 1 | 1 | 1 | 3 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 3 |
| whole_run | epg_updates | count | 10 | 10 | 11 | 3 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 3 |
| whole_run | peak_rss | bytes | 107888640 | 90116096 | 109441024 | 3 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
