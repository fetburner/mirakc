# A-prime (aarch64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T21:16:07+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 13.073 | 13.073 | 13.073 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.672 | 3.672 | 3.672 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.892 | 12.892 | 12.892 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 13.073 | 13.073 | 13.073 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.237 | 3.237 | 3.237 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.263 | 1.263 | 1.263 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.942 | 1.942 | 1.942 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.237 | 3.237 | 3.237 | 1 |
| programs_by_service (recording) | latency max | ms | 10.314 | 10.314 | 10.314 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.593 | 1.593 | 1.593 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.613 | 2.613 | 2.613 | 1 |
| programs_by_service (recording) | latency p99 | ms | 8.88 | 8.88 | 8.88 | 1 |
| record_by_id (after stop) | latency max | ms | 181.813 | 181.813 | 181.813 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.214 | 8.214 | 8.214 | 1 |
| record_by_id (after stop) | latency p95 | ms | 132.005 | 132.005 | 132.005 | 1 |
| record_by_id (after stop) | latency p99 | ms | 181.813 | 181.813 | 181.813 | 1 |
| record_by_id (before recording) | latency max | ms | 411.984 | 411.984 | 411.984 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.637 | 2.637 | 2.637 | 1 |
| record_by_id (before recording) | latency p95 | ms | 38.711 | 38.711 | 38.711 | 1 |
| record_by_id (before recording) | latency p99 | ms | 411.984 | 411.984 | 411.984 | 1 |
| record_by_id (recording) | latency max | ms | 420.542 | 420.542 | 420.542 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.681 | 2.681 | 2.681 | 1 |
| record_by_id (recording) | latency p95 | ms | 20.226 | 20.226 | 20.226 | 1 |
| record_by_id (recording) | latency p99 | ms | 353.016 | 353.016 | 353.016 | 1 |
| record_delete (recording) | latency max | ms | 453.753 | 453.753 | 453.753 | 1 |
| record_delete (recording) | latency p50 | ms | 19.316 | 19.316 | 19.316 | 1 |
| record_delete (recording) | latency p95 | ms | 142.373 | 142.373 | 142.373 | 1 |
| record_delete (recording) | latency p99 | ms | 453.753 | 453.753 | 453.753 | 1 |
| recording | cgroup_current max | bytes | 1138921472 | 1138921472 | 1138921472 | 1 |
| recording | cgroup_current p50 | bytes | 1093742592 | 1093742592 | 1093742592 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641590 | 641590 | 641590 | 1 |
| recording | packets p50 | packets | 639760 | 639760 | 639760 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 328.272 | 328.272 | 328.272 | 1 |
| recording | start_delay p50 | ms | 32.931 | 32.931 | 32.931 | 1 |
| recording | start_request max | ms | 444.959 | 444.959 | 444.959 | 1 |
| recording | start_request p50 | ms | 27.419 | 27.419 | 27.419 | 1 |
| recording | stop_delay max | ms | 121.979 | 121.979 | 121.979 | 1 |
| recording | stop_delay p50 | ms | -1.331 | -1.331 | -1.331 | 1 |
| recording | stop_request max | ms | 134.324 | 134.324 | 134.324 | 1 |
| recording | stop_request p50 | ms | 8.712 | 8.712 | 8.712 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 791.895 | 791.895 | 791.895 | 1 |
| records_list (after stop) | latency p50 | ms | 174.024 | 174.024 | 174.024 | 1 |
| records_list (after stop) | latency p95 | ms | 768.822 | 768.822 | 768.822 | 1 |
| records_list (after stop) | latency p99 | ms | 791.895 | 791.895 | 791.895 | 1 |
| records_list (before recording) | latency max | ms | 258.324 | 258.324 | 258.324 | 1 |
| records_list (before recording) | latency p50 | ms | 156.078 | 156.078 | 156.078 | 1 |
| records_list (before recording) | latency p95 | ms | 165.118 | 165.118 | 165.118 | 1 |
| records_list (before recording) | latency p99 | ms | 258.324 | 258.324 | 258.324 | 1 |
| records_list (recording) | latency max | ms | 734.997 | 734.997 | 734.997 | 1 |
| records_list (recording) | latency p50 | ms | 155.86 | 155.86 | 155.86 | 1 |
| records_list (recording) | latency p95 | ms | 163.71 | 163.71 | 163.71 | 1 |
| records_list (recording) | latency p99 | ms | 414.717 | 414.717 | 414.717 | 1 |
| schedule_add (after stop) | latency max | ms | 651.378 | 651.378 | 651.378 | 1 |
| schedule_add (after stop) | latency p50 | ms | 25.445 | 25.445 | 25.445 | 1 |
| schedule_add (after stop) | latency p95 | ms | 276.724 | 276.724 | 276.724 | 1 |
| schedule_add (after stop) | latency p99 | ms | 651.378 | 651.378 | 651.378 | 1 |
| schedule_add (before recording) | latency max | ms | 405.037 | 405.037 | 405.037 | 1 |
| schedule_add (before recording) | latency p50 | ms | 15.091 | 15.091 | 15.091 | 1 |
| schedule_add (before recording) | latency p95 | ms | 29.937 | 29.937 | 29.937 | 1 |
| schedule_add (before recording) | latency p99 | ms | 215.366 | 215.366 | 215.366 | 1 |
| schedule_add (recording) | latency max | ms | 573.587 | 573.587 | 573.587 | 1 |
| schedule_add (recording) | latency p50 | ms | 15.022 | 15.022 | 15.022 | 1 |
| schedule_add (recording) | latency p95 | ms | 30.789 | 30.789 | 30.789 | 1 |
| schedule_add (recording) | latency p99 | ms | 424.055 | 424.055 | 424.055 | 1 |
| whole_run | cgroup_peak | bytes | 1187434496 | 1187434496 | 1187434496 | 1 |
| whole_run | cpu_ms | ms | 177730 | 177730 | 177730 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 590528512 | 590528512 | 590528512 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
