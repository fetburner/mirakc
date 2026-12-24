# B-wal (x86_64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:33:59+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 169.433 | 169.433 | 169.433 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 8.121 | 8.121 | 8.121 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 14.069 | 14.069 | 14.069 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 169.433 | 169.433 | 169.433 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.333 | 5.333 | 5.333 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.61 | 1.61 | 1.61 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.173 | 3.173 | 3.173 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.333 | 5.333 | 5.333 | 1 |
| programs_by_service (recording) | latency max | ms | 11.366 | 11.366 | 11.366 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.962 | 1.962 | 1.962 | 1 |
| programs_by_service (recording) | latency p95 | ms | 4.043 | 4.043 | 4.043 | 1 |
| programs_by_service (recording) | latency p99 | ms | 5.736 | 5.736 | 5.736 | 1 |
| record_by_id (after stop) | latency max | ms | 80.539 | 80.539 | 80.539 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.394 | 10.394 | 10.394 | 1 |
| record_by_id (after stop) | latency p95 | ms | 16.96 | 16.96 | 16.96 | 1 |
| record_by_id (after stop) | latency p99 | ms | 80.539 | 80.539 | 80.539 | 1 |
| record_by_id (before recording) | latency max | ms | 41.822 | 41.822 | 41.822 | 1 |
| record_by_id (before recording) | latency p50 | ms | 4.421 | 4.421 | 4.421 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.829 | 5.829 | 5.829 | 1 |
| record_by_id (before recording) | latency p99 | ms | 41.822 | 41.822 | 41.822 | 1 |
| record_by_id (recording) | latency max | ms | 141.931 | 141.931 | 141.931 | 1 |
| record_by_id (recording) | latency p50 | ms | 5.057 | 5.057 | 5.057 | 1 |
| record_by_id (recording) | latency p95 | ms | 7.424 | 7.424 | 7.424 | 1 |
| record_by_id (recording) | latency p99 | ms | 19.829 | 19.829 | 19.829 | 1 |
| record_delete (recording) | latency max | ms | 111.534 | 111.534 | 111.534 | 1 |
| record_delete (recording) | latency p50 | ms | 7.27 | 7.27 | 7.27 | 1 |
| record_delete (recording) | latency p95 | ms | 86.851 | 86.851 | 86.851 | 1 |
| record_delete (recording) | latency p99 | ms | 111.534 | 111.534 | 111.534 | 1 |
| recording | cgroup_current max | bytes | 992579584 | 992579584 | 992579584 | 1 |
| recording | cgroup_current p50 | bytes | 953602048 | 953602048 | 953602048 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 67.798 | 67.798 | 67.798 | 1 |
| recording | start_delay p50 | ms | 36.551 | 36.551 | 36.551 | 1 |
| recording | start_request max | ms | 36.276 | 36.276 | 36.276 | 1 |
| recording | start_request p50 | ms | 5.647 | 5.647 | 5.647 | 1 |
| recording | stop_delay max | ms | 36.694 | 36.694 | 36.694 | 1 |
| recording | stop_delay p50 | ms | -7.024 | -7.024 | -7.024 | 1 |
| recording | stop_request max | ms | 37.548 | 37.548 | 37.548 | 1 |
| recording | stop_request p50 | ms | 1.194 | 1.194 | 1.194 | 1 |
| recording | truncated_bytes max | bytes | 132 | 132 | 132 | 1 |
| recording | truncated_bytes p50 | bytes | 36 | 36 | 36 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 420.908 | 420.908 | 420.908 | 1 |
| records_list (after stop) | latency p50 | ms | 168.497 | 168.497 | 168.497 | 1 |
| records_list (after stop) | latency p95 | ms | 319.482 | 319.482 | 319.482 | 1 |
| records_list (after stop) | latency p99 | ms | 420.908 | 420.908 | 420.908 | 1 |
| records_list (before recording) | latency max | ms | 275.351 | 275.351 | 275.351 | 1 |
| records_list (before recording) | latency p50 | ms | 137.859 | 137.859 | 137.859 | 1 |
| records_list (before recording) | latency p95 | ms | 158.14 | 158.14 | 158.14 | 1 |
| records_list (before recording) | latency p99 | ms | 275.351 | 275.351 | 275.351 | 1 |
| records_list (recording) | latency max | ms | 234.309 | 234.309 | 234.309 | 1 |
| records_list (recording) | latency p50 | ms | 141.927 | 141.927 | 141.927 | 1 |
| records_list (recording) | latency p95 | ms | 155.338 | 155.338 | 155.338 | 1 |
| records_list (recording) | latency p99 | ms | 200.003 | 200.003 | 200.003 | 1 |
| schedule_add (after stop) | latency max | ms | 509.46 | 509.46 | 509.46 | 1 |
| schedule_add (after stop) | latency p50 | ms | 13.997 | 13.997 | 13.997 | 1 |
| schedule_add (after stop) | latency p95 | ms | 189.454 | 189.454 | 189.454 | 1 |
| schedule_add (after stop) | latency p99 | ms | 509.46 | 509.46 | 509.46 | 1 |
| schedule_add (before recording) | latency max | ms | 286.77 | 286.77 | 286.77 | 1 |
| schedule_add (before recording) | latency p50 | ms | 1.501 | 1.501 | 1.501 | 1 |
| schedule_add (before recording) | latency p95 | ms | 20.053 | 20.053 | 20.053 | 1 |
| schedule_add (before recording) | latency p99 | ms | 274.185 | 274.185 | 274.185 | 1 |
| schedule_add (recording) | latency max | ms | 365.437 | 365.437 | 365.437 | 1 |
| schedule_add (recording) | latency p50 | ms | 4.811 | 4.811 | 4.811 | 1 |
| schedule_add (recording) | latency p95 | ms | 10.374 | 10.374 | 10.374 | 1 |
| schedule_add (recording) | latency p99 | ms | 81.166 | 81.166 | 81.166 | 1 |
| whole_run | cgroup_peak | bytes | 1018761216 | 1018761216 | 1018761216 | 1 |
| whole_run | cpu_ms | ms | 159510 | 159510 | 159510 | 1 |
| whole_run | database_file_updates | count | 29 | 29 | 29 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 469422080 | 469422080 | 469422080 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
