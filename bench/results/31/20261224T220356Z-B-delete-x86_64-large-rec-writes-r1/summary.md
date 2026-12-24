# B-delete (x86_64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T22:03:56+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 157.673 | 157.673 | 157.673 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.341 | 4.341 | 4.341 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 131.933 | 131.933 | 131.933 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 157.673 | 157.673 | 157.673 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.163 | 4.163 | 4.163 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.045 | 1.045 | 1.045 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.778 | 1.778 | 1.778 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.163 | 4.163 | 4.163 | 1 |
| programs_by_service (recording) | latency max | ms | 7.43 | 7.43 | 7.43 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.345 | 1.345 | 1.345 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.953 | 1.953 | 1.953 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.375 | 2.375 | 2.375 | 1 |
| record_by_id (after stop) | latency max | ms | 95.388 | 95.388 | 95.388 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.567 | 5.567 | 5.567 | 1 |
| record_by_id (after stop) | latency p95 | ms | 74.643 | 74.643 | 74.643 | 1 |
| record_by_id (after stop) | latency p99 | ms | 95.388 | 95.388 | 95.388 | 1 |
| record_by_id (before recording) | latency max | ms | 128.1 | 128.1 | 128.1 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.253 | 2.253 | 2.253 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.803 | 4.803 | 4.803 | 1 |
| record_by_id (before recording) | latency p99 | ms | 128.1 | 128.1 | 128.1 | 1 |
| record_by_id (recording) | latency max | ms | 329.061 | 329.061 | 329.061 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.541 | 2.541 | 2.541 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.021 | 5.021 | 5.021 | 1 |
| record_by_id (recording) | latency p99 | ms | 98.084 | 98.084 | 98.084 | 1 |
| record_delete (recording) | latency max | ms | 495.557 | 495.557 | 495.557 | 1 |
| record_delete (recording) | latency p50 | ms | 6.762 | 6.762 | 6.762 | 1 |
| record_delete (recording) | latency p95 | ms | 127.239 | 127.239 | 127.239 | 1 |
| record_delete (recording) | latency p99 | ms | 495.557 | 495.557 | 495.557 | 1 |
| recording | cgroup_current max | bytes | 889851904 | 889851904 | 889851904 | 1 |
| recording | cgroup_current p50 | bytes | 836718592 | 836718592 | 836718592 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 647168 | 647168 | 647168 | 1 |
| recording | packets p50 | packets | 638627 | 638627 | 638627 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 210.592 | 210.592 | 210.592 | 1 |
| recording | start_delay p50 | ms | 26.419 | 26.419 | 26.419 | 1 |
| recording | start_request max | ms | 498.667 | 498.667 | 498.667 | 1 |
| recording | start_request p50 | ms | 9.715 | 9.715 | 9.715 | 1 |
| recording | stop_delay max | ms | 31.094 | 31.094 | 31.094 | 1 |
| recording | stop_delay p50 | ms | -3.745 | -3.745 | -3.745 | 1 |
| recording | stop_request max | ms | 32.251 | 32.251 | 32.251 | 1 |
| recording | stop_request p50 | ms | 0.786 | 0.786 | 0.786 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 219.473 | 219.473 | 219.473 | 1 |
| records_list (after stop) | latency p50 | ms | 121.831 | 121.831 | 121.831 | 1 |
| records_list (after stop) | latency p95 | ms | 215.753 | 215.753 | 215.753 | 1 |
| records_list (after stop) | latency p99 | ms | 219.473 | 219.473 | 219.473 | 1 |
| records_list (before recording) | latency max | ms | 222.377 | 222.377 | 222.377 | 1 |
| records_list (before recording) | latency p50 | ms | 100.465 | 100.465 | 100.465 | 1 |
| records_list (before recording) | latency p95 | ms | 128.329 | 128.329 | 128.329 | 1 |
| records_list (before recording) | latency p99 | ms | 222.377 | 222.377 | 222.377 | 1 |
| records_list (recording) | latency max | ms | 621.419 | 621.419 | 621.419 | 1 |
| records_list (recording) | latency p50 | ms | 105.294 | 105.294 | 105.294 | 1 |
| records_list (recording) | latency p95 | ms | 118.284 | 118.284 | 118.284 | 1 |
| records_list (recording) | latency p99 | ms | 177.511 | 177.511 | 177.511 | 1 |
| schedule_add (after stop) | latency max | ms | 197.412 | 197.412 | 197.412 | 1 |
| schedule_add (after stop) | latency p50 | ms | 5.434 | 5.434 | 5.434 | 1 |
| schedule_add (after stop) | latency p95 | ms | 184.877 | 184.877 | 184.877 | 1 |
| schedule_add (after stop) | latency p99 | ms | 197.412 | 197.412 | 197.412 | 1 |
| schedule_add (before recording) | latency max | ms | 129.916 | 129.916 | 129.916 | 1 |
| schedule_add (before recording) | latency p50 | ms | 4.395 | 4.395 | 4.395 | 1 |
| schedule_add (before recording) | latency p95 | ms | 114.408 | 114.408 | 114.408 | 1 |
| schedule_add (before recording) | latency p99 | ms | 129.905 | 129.905 | 129.905 | 1 |
| schedule_add (recording) | latency max | ms | 355.46 | 355.46 | 355.46 | 1 |
| schedule_add (recording) | latency p50 | ms | 4.096 | 4.096 | 4.096 | 1 |
| schedule_add (recording) | latency p95 | ms | 140.171 | 140.171 | 140.171 | 1 |
| schedule_add (recording) | latency p99 | ms | 189.137 | 189.137 | 189.137 | 1 |
| whole_run | cgroup_peak | bytes | 907288576 | 907288576 | 907288576 | 1 |
| whole_run | cpu_ms | ms | 135020 | 135020 | 135020 | 1 |
| whole_run | database_file_updates | count | 1558 | 1558 | 1558 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 331337728 | 331337728 | 331337728 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
