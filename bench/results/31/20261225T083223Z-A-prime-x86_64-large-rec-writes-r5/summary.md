# A-prime (x86_64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T08:32:23+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 237.259 | 237.259 | 237.259 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.816 | 3.816 | 3.816 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.441 | 12.441 | 12.441 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 237.259 | 237.259 | 237.259 | 1 |
| programs_by_service (before recording) | latency max | ms | 25.011 | 25.011 | 25.011 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.587 | 1.587 | 1.587 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 12.07 | 12.07 | 12.07 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 25.011 | 25.011 | 25.011 | 1 |
| programs_by_service (recording) | latency max | ms | 153.344 | 153.344 | 153.344 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.705 | 1.705 | 1.705 | 1 |
| programs_by_service (recording) | latency p95 | ms | 12.894 | 12.894 | 12.894 | 1 |
| programs_by_service (recording) | latency p99 | ms | 13.68 | 13.68 | 13.68 | 1 |
| record_by_id (after stop) | latency max | ms | 302.937 | 302.937 | 302.937 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.193 | 6.193 | 6.193 | 1 |
| record_by_id (after stop) | latency p95 | ms | 160.747 | 160.747 | 160.747 | 1 |
| record_by_id (after stop) | latency p99 | ms | 302.937 | 302.937 | 302.937 | 1 |
| record_by_id (before recording) | latency max | ms | 252.301 | 252.301 | 252.301 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.932 | 2.932 | 2.932 | 1 |
| record_by_id (before recording) | latency p95 | ms | 75.31 | 75.31 | 75.31 | 1 |
| record_by_id (before recording) | latency p99 | ms | 252.301 | 252.301 | 252.301 | 1 |
| record_by_id (recording) | latency max | ms | 1080.548 | 1080.548 | 1080.548 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.983 | 2.983 | 2.983 | 1 |
| record_by_id (recording) | latency p95 | ms | 130.862 | 130.862 | 130.862 | 1 |
| record_by_id (recording) | latency p99 | ms | 435.242 | 435.242 | 435.242 | 1 |
| record_delete (recording) | latency max | ms | 535.485 | 535.485 | 535.485 | 1 |
| record_delete (recording) | latency p50 | ms | 23.977 | 23.977 | 23.977 | 1 |
| record_delete (recording) | latency p95 | ms | 270.646 | 270.646 | 270.646 | 1 |
| record_delete (recording) | latency p99 | ms | 535.485 | 535.485 | 535.485 | 1 |
| recording | cgroup_current max | bytes | 1132900352 | 1132900352 | 1132900352 | 1 |
| recording | cgroup_current p50 | bytes | 1059426304 | 1059426304 | 1059426304 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 649782 | 649782 | 649782 | 1 |
| recording | packets p50 | packets | 640370 | 640370 | 640370 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 411.972 | 411.972 | 411.972 | 1 |
| recording | start_delay p50 | ms | 46.419 | 46.419 | 46.419 | 1 |
| recording | start_request max | ms | 440.476 | 440.476 | 440.476 | 1 |
| recording | start_request p50 | ms | 51.568 | 51.568 | 51.568 | 1 |
| recording | stop_delay max | ms | 420.232 | 420.232 | 420.232 | 1 |
| recording | stop_delay p50 | ms | -1.376 | -1.376 | -1.376 | 1 |
| recording | stop_request max | ms | 423.213 | 423.213 | 423.213 | 1 |
| recording | stop_request p50 | ms | 9.224 | 9.224 | 9.224 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 563.153 | 563.153 | 563.153 | 1 |
| records_list (after stop) | latency p50 | ms | 192.906 | 192.906 | 192.906 | 1 |
| records_list (after stop) | latency p95 | ms | 450.549 | 450.549 | 450.549 | 1 |
| records_list (after stop) | latency p99 | ms | 563.153 | 563.153 | 563.153 | 1 |
| records_list (before recording) | latency max | ms | 722.884 | 722.884 | 722.884 | 1 |
| records_list (before recording) | latency p50 | ms | 170.138 | 170.138 | 170.138 | 1 |
| records_list (before recording) | latency p95 | ms | 212.122 | 212.122 | 212.122 | 1 |
| records_list (before recording) | latency p99 | ms | 722.884 | 722.884 | 722.884 | 1 |
| records_list (recording) | latency max | ms | 636.353 | 636.353 | 636.353 | 1 |
| records_list (recording) | latency p50 | ms | 173.506 | 173.506 | 173.506 | 1 |
| records_list (recording) | latency p95 | ms | 238.669 | 238.669 | 238.669 | 1 |
| records_list (recording) | latency p99 | ms | 440.629 | 440.629 | 440.629 | 1 |
| schedule_add (after stop) | latency max | ms | 303.244 | 303.244 | 303.244 | 1 |
| schedule_add (after stop) | latency p50 | ms | 18.969 | 18.969 | 18.969 | 1 |
| schedule_add (after stop) | latency p95 | ms | 278.473 | 278.473 | 278.473 | 1 |
| schedule_add (after stop) | latency p99 | ms | 303.244 | 303.244 | 303.244 | 1 |
| schedule_add (before recording) | latency max | ms | 421.029 | 421.029 | 421.029 | 1 |
| schedule_add (before recording) | latency p50 | ms | 24.368 | 24.368 | 24.368 | 1 |
| schedule_add (before recording) | latency p95 | ms | 159.544 | 159.544 | 159.544 | 1 |
| schedule_add (before recording) | latency p99 | ms | 282.75 | 282.75 | 282.75 | 1 |
| schedule_add (recording) | latency max | ms | 1099.369 | 1099.369 | 1099.369 | 1 |
| schedule_add (recording) | latency p50 | ms | 36.542 | 36.542 | 36.542 | 1 |
| schedule_add (recording) | latency p95 | ms | 164.517 | 164.517 | 164.517 | 1 |
| schedule_add (recording) | latency p99 | ms | 373.053 | 373.053 | 373.053 | 1 |
| whole_run | cgroup_peak | bytes | 1181642752 | 1181642752 | 1181642752 | 1 |
| whole_run | cpu_ms | ms | 188360 | 188360 | 188360 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 588709888 | 588709888 | 588709888 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
