# A-prime (x86_64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:24:40+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 25.908 | 25.908 | 25.908 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.34 | 7.34 | 7.34 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 15.62 | 15.62 | 15.62 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 25.908 | 25.908 | 25.908 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.399 | 5.399 | 5.399 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.695 | 1.695 | 1.695 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 4.371 | 4.371 | 4.371 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.399 | 5.399 | 5.399 | 1 |
| programs_by_service (recording) | latency max | ms | 13.814 | 13.814 | 13.814 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.765 | 1.765 | 1.765 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.291 | 3.291 | 3.291 | 1 |
| programs_by_service (recording) | latency p99 | ms | 7.689 | 7.689 | 7.689 | 1 |
| record_by_id (after stop) | latency max | ms | 125.711 | 125.711 | 125.711 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.322 | 8.322 | 8.322 | 1 |
| record_by_id (after stop) | latency p95 | ms | 65.649 | 65.649 | 65.649 | 1 |
| record_by_id (after stop) | latency p99 | ms | 125.711 | 125.711 | 125.711 | 1 |
| record_by_id (before recording) | latency max | ms | 103.422 | 103.422 | 103.422 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.184 | 3.184 | 3.184 | 1 |
| record_by_id (before recording) | latency p95 | ms | 7.366 | 7.366 | 7.366 | 1 |
| record_by_id (before recording) | latency p99 | ms | 103.422 | 103.422 | 103.422 | 1 |
| record_by_id (recording) | latency max | ms | 153.997 | 153.997 | 153.997 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.97 | 2.97 | 2.97 | 1 |
| record_by_id (recording) | latency p95 | ms | 8.651 | 8.651 | 8.651 | 1 |
| record_by_id (recording) | latency p99 | ms | 72.134 | 72.134 | 72.134 | 1 |
| record_delete (recording) | latency max | ms | 128.453 | 128.453 | 128.453 | 1 |
| record_delete (recording) | latency p50 | ms | 16.514 | 16.514 | 16.514 | 1 |
| record_delete (recording) | latency p95 | ms | 100.052 | 100.052 | 100.052 | 1 |
| record_delete (recording) | latency p99 | ms | 128.453 | 128.453 | 128.453 | 1 |
| recording | cgroup_current max | bytes | 1045463040 | 1045463040 | 1045463040 | 1 |
| recording | cgroup_current p50 | bytes | 968089600 | 968089600 | 968089600 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641764 | 641764 | 641764 | 1 |
| recording | packets p50 | packets | 639585.5 | 639585.5 | 639585.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 145.208 | 145.208 | 145.208 | 1 |
| recording | start_delay p50 | ms | 42.698 | 42.698 | 42.698 | 1 |
| recording | start_request max | ms | 198.126 | 198.126 | 198.126 | 1 |
| recording | start_request p50 | ms | 31.193 | 31.193 | 31.193 | 1 |
| recording | stop_delay max | ms | 116.195 | 116.195 | 116.195 | 1 |
| recording | stop_delay p50 | ms | -4.924 | -4.924 | -4.924 | 1 |
| recording | stop_request max | ms | 203.021 | 203.021 | 203.021 | 1 |
| recording | stop_request p50 | ms | 2.535 | 2.535 | 2.535 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 138 | 138 | 138 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 465.54 | 465.54 | 465.54 | 1 |
| records_list (after stop) | latency p50 | ms | 191.886 | 191.886 | 191.886 | 1 |
| records_list (after stop) | latency p95 | ms | 324.853 | 324.853 | 324.853 | 1 |
| records_list (after stop) | latency p99 | ms | 465.54 | 465.54 | 465.54 | 1 |
| records_list (before recording) | latency max | ms | 336.197 | 336.197 | 336.197 | 1 |
| records_list (before recording) | latency p50 | ms | 167.597 | 167.597 | 167.597 | 1 |
| records_list (before recording) | latency p95 | ms | 226.593 | 226.593 | 226.593 | 1 |
| records_list (before recording) | latency p99 | ms | 336.197 | 336.197 | 336.197 | 1 |
| records_list (recording) | latency max | ms | 508.604 | 508.604 | 508.604 | 1 |
| records_list (recording) | latency p50 | ms | 169.924 | 169.924 | 169.924 | 1 |
| records_list (recording) | latency p95 | ms | 204.684 | 204.684 | 204.684 | 1 |
| records_list (recording) | latency p99 | ms | 272.108 | 272.108 | 272.108 | 1 |
| schedule_add (after stop) | latency max | ms | 321.874 | 321.874 | 321.874 | 1 |
| schedule_add (after stop) | latency p50 | ms | 19.698 | 19.698 | 19.698 | 1 |
| schedule_add (after stop) | latency p95 | ms | 181.267 | 181.267 | 181.267 | 1 |
| schedule_add (after stop) | latency p99 | ms | 321.874 | 321.874 | 321.874 | 1 |
| schedule_add (before recording) | latency max | ms | 267.457 | 267.457 | 267.457 | 1 |
| schedule_add (before recording) | latency p50 | ms | 6.251 | 6.251 | 6.251 | 1 |
| schedule_add (before recording) | latency p95 | ms | 47.163 | 47.163 | 47.163 | 1 |
| schedule_add (before recording) | latency p99 | ms | 254.212 | 254.212 | 254.212 | 1 |
| schedule_add (recording) | latency max | ms | 359.91 | 359.91 | 359.91 | 1 |
| schedule_add (recording) | latency p50 | ms | 6.289 | 6.289 | 6.289 | 1 |
| schedule_add (recording) | latency p95 | ms | 53.147 | 53.147 | 53.147 | 1 |
| schedule_add (recording) | latency p99 | ms | 294.484 | 294.484 | 294.484 | 1 |
| whole_run | cgroup_peak | bytes | 1093562368 | 1093562368 | 1093562368 | 1 |
| whole_run | cpu_ms | ms | 200040 | 200040 | 200040 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 542240768 | 542240768 | 542240768 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
