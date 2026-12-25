# A-prime (x86_64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:49:19+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 7.058 | 7.058 | 7.058 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.284 | 2.284 | 2.284 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.934 | 5.934 | 5.934 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 7.058 | 7.058 | 7.058 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.998 | 5.998 | 5.998 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.903 | 0.903 | 0.903 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.449 | 2.449 | 2.449 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.998 | 5.998 | 5.998 | 1 |
| programs_by_service (recording) | latency max | ms | 9.268 | 9.268 | 9.268 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.026 | 1.026 | 1.026 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.525 | 1.525 | 1.525 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.583 | 4.583 | 4.583 | 1 |
| record_by_id (after stop) | latency max | ms | 129.24 | 129.24 | 129.24 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.885 | 4.885 | 4.885 | 1 |
| record_by_id (after stop) | latency p95 | ms | 35.945 | 35.945 | 35.945 | 1 |
| record_by_id (after stop) | latency p99 | ms | 129.24 | 129.24 | 129.24 | 1 |
| record_by_id (before recording) | latency max | ms | 240.057 | 240.057 | 240.057 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.531 | 1.531 | 1.531 | 1 |
| record_by_id (before recording) | latency p95 | ms | 7.41 | 7.41 | 7.41 | 1 |
| record_by_id (before recording) | latency p99 | ms | 240.057 | 240.057 | 240.057 | 1 |
| record_by_id (recording) | latency max | ms | 418.121 | 418.121 | 418.121 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.616 | 1.616 | 1.616 | 1 |
| record_by_id (recording) | latency p95 | ms | 11.433 | 11.433 | 11.433 | 1 |
| record_by_id (recording) | latency p99 | ms | 314.802 | 314.802 | 314.802 | 1 |
| record_delete (recording) | latency max | ms | 252.212 | 252.212 | 252.212 | 1 |
| record_delete (recording) | latency p50 | ms | 13.512 | 13.512 | 13.512 | 1 |
| record_delete (recording) | latency p95 | ms | 145.023 | 145.023 | 145.023 | 1 |
| record_delete (recording) | latency p99 | ms | 252.212 | 252.212 | 252.212 | 1 |
| recording | cgroup_current max | bytes | 1175441408 | 1175441408 | 1175441408 | 1 |
| recording | cgroup_current p50 | bytes | 1173209088 | 1173209088 | 1173209088 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641764 | 641764 | 641764 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 167.996 | 167.996 | 167.996 | 1 |
| recording | start_delay p50 | ms | 29.708 | 29.708 | 29.708 | 1 |
| recording | start_request max | ms | 248.604 | 248.604 | 248.604 | 1 |
| recording | start_request p50 | ms | 31.179 | 31.179 | 31.179 | 1 |
| recording | stop_delay max | ms | 13.37 | 13.37 | 13.37 | 1 |
| recording | stop_delay p50 | ms | -3.986 | -3.986 | -3.986 | 1 |
| recording | stop_request max | ms | 17.378 | 17.378 | 17.378 | 1 |
| recording | stop_request p50 | ms | 0.307 | 0.307 | 0.307 | 1 |
| recording | truncated_bytes max | bytes | 172 | 172 | 172 | 1 |
| recording | truncated_bytes p50 | bytes | 114 | 114 | 114 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 336.684 | 336.684 | 336.684 | 1 |
| records_list (after stop) | latency p50 | ms | 170.61 | 170.61 | 170.61 | 1 |
| records_list (after stop) | latency p95 | ms | 272.707 | 272.707 | 272.707 | 1 |
| records_list (after stop) | latency p99 | ms | 336.684 | 336.684 | 336.684 | 1 |
| records_list (before recording) | latency max | ms | 348.569 | 348.569 | 348.569 | 1 |
| records_list (before recording) | latency p50 | ms | 154.37 | 154.37 | 154.37 | 1 |
| records_list (before recording) | latency p95 | ms | 180.534 | 180.534 | 180.534 | 1 |
| records_list (before recording) | latency p99 | ms | 348.569 | 348.569 | 348.569 | 1 |
| records_list (recording) | latency max | ms | 497.469 | 497.469 | 497.469 | 1 |
| records_list (recording) | latency p50 | ms | 156.679 | 156.679 | 156.679 | 1 |
| records_list (recording) | latency p95 | ms | 192.881 | 192.881 | 192.881 | 1 |
| records_list (recording) | latency p99 | ms | 326.691 | 326.691 | 326.691 | 1 |
| schedule_add (after stop) | latency max | ms | 203.104 | 203.104 | 203.104 | 1 |
| schedule_add (after stop) | latency p50 | ms | 25.143 | 25.143 | 25.143 | 1 |
| schedule_add (after stop) | latency p95 | ms | 169.074 | 169.074 | 169.074 | 1 |
| schedule_add (after stop) | latency p99 | ms | 203.104 | 203.104 | 203.104 | 1 |
| schedule_add (before recording) | latency max | ms | 230.911 | 230.911 | 230.911 | 1 |
| schedule_add (before recording) | latency p50 | ms | 14.026 | 14.026 | 14.026 | 1 |
| schedule_add (before recording) | latency p95 | ms | 38.242 | 38.242 | 38.242 | 1 |
| schedule_add (before recording) | latency p99 | ms | 198.51 | 198.51 | 198.51 | 1 |
| schedule_add (recording) | latency max | ms | 438.735 | 438.735 | 438.735 | 1 |
| schedule_add (recording) | latency p50 | ms | 20.932 | 20.932 | 20.932 | 1 |
| schedule_add (recording) | latency p95 | ms | 48.469 | 48.469 | 48.469 | 1 |
| schedule_add (recording) | latency p99 | ms | 366.714 | 366.714 | 366.714 | 1 |
| whole_run | cgroup_peak | bytes | 1239048192 | 1239048192 | 1239048192 | 1 |
| whole_run | cpu_ms | ms | 176760 | 176760 | 176760 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 652951552 | 652951552 | 652951552 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
