# B-wal-1m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:29:00+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 137.55 | 137.55 | 137.55 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.572 | 6.572 | 6.572 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.751 | 13.751 | 13.751 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 137.55 | 137.55 | 137.55 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.622 | 2.622 | 2.622 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.41 | 1.41 | 1.41 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.935 | 1.935 | 1.935 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.622 | 2.622 | 2.622 | 1 |
| programs_by_service (recording) | latency max | ms | 6.637 | 6.637 | 6.637 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.69 | 1.69 | 1.69 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.455 | 2.455 | 2.455 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.209 | 3.209 | 3.209 | 1 |
| record_by_id (after stop) | latency max | ms | 15.057 | 15.057 | 15.057 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.276 | 8.276 | 8.276 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.275 | 14.275 | 14.275 | 1 |
| record_by_id (after stop) | latency p99 | ms | 15.057 | 15.057 | 15.057 | 1 |
| record_by_id (before recording) | latency max | ms | 9.311 | 9.311 | 9.311 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.341 | 3.341 | 3.341 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.655 | 4.655 | 4.655 | 1 |
| record_by_id (before recording) | latency p99 | ms | 9.311 | 9.311 | 9.311 | 1 |
| record_by_id (recording) | latency max | ms | 614.756 | 614.756 | 614.756 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.289 | 3.289 | 3.289 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.876 | 4.876 | 4.876 | 1 |
| record_by_id (recording) | latency p99 | ms | 39.638 | 39.638 | 39.638 | 1 |
| record_delete (recording) | latency max | ms | 131.596 | 131.596 | 131.596 | 1 |
| record_delete (recording) | latency p50 | ms | 12.337 | 12.337 | 12.337 | 1 |
| record_delete (recording) | latency p95 | ms | 125.093 | 125.093 | 125.093 | 1 |
| record_delete (recording) | latency p99 | ms | 131.596 | 131.596 | 131.596 | 1 |
| recording | cgroup_current max | bytes | 967790592 | 967790592 | 967790592 | 1 |
| recording | cgroup_current p50 | bytes | 944738304 | 944738304 | 944738304 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640021 | 640021 | 640021 | 1 |
| recording | packets p50 | packets | 639237 | 639237 | 639237 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 102.912 | 102.912 | 102.912 | 1 |
| recording | start_delay p50 | ms | 24.189 | 24.189 | 24.189 | 1 |
| recording | start_request max | ms | 135.584 | 135.584 | 135.584 | 1 |
| recording | start_request p50 | ms | 6.773 | 6.773 | 6.773 | 1 |
| recording | stop_delay max | ms | 33.29 | 33.29 | 33.29 | 1 |
| recording | stop_delay p50 | ms | -3.443 | -3.443 | -3.443 | 1 |
| recording | stop_request max | ms | 36.017 | 36.017 | 36.017 | 1 |
| recording | stop_request p50 | ms | 1.236 | 1.236 | 1.236 | 1 |
| recording | truncated_bytes max | bytes | 148 | 148 | 148 | 1 |
| recording | truncated_bytes p50 | bytes | 74 | 74 | 74 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 645.947 | 645.947 | 645.947 | 1 |
| records_list (after stop) | latency p50 | ms | 111.965 | 111.965 | 111.965 | 1 |
| records_list (after stop) | latency p95 | ms | 223.815 | 223.815 | 223.815 | 1 |
| records_list (after stop) | latency p99 | ms | 645.947 | 645.947 | 645.947 | 1 |
| records_list (before recording) | latency max | ms | 215.293 | 215.293 | 215.293 | 1 |
| records_list (before recording) | latency p50 | ms | 95.665 | 95.665 | 95.665 | 1 |
| records_list (before recording) | latency p95 | ms | 109.06 | 109.06 | 109.06 | 1 |
| records_list (before recording) | latency p99 | ms | 215.293 | 215.293 | 215.293 | 1 |
| records_list (recording) | latency max | ms | 837.953 | 837.953 | 837.953 | 1 |
| records_list (recording) | latency p50 | ms | 96.301 | 96.301 | 96.301 | 1 |
| records_list (recording) | latency p95 | ms | 105.104 | 105.104 | 105.104 | 1 |
| records_list (recording) | latency p99 | ms | 169.65 | 169.65 | 169.65 | 1 |
| schedule_add (after stop) | latency max | ms | 665.268 | 665.268 | 665.268 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.644 | 6.644 | 6.644 | 1 |
| schedule_add (after stop) | latency p95 | ms | 144.485 | 144.485 | 144.485 | 1 |
| schedule_add (after stop) | latency p99 | ms | 665.268 | 665.268 | 665.268 | 1 |
| schedule_add (before recording) | latency max | ms | 136.038 | 136.038 | 136.038 | 1 |
| schedule_add (before recording) | latency p50 | ms | 13.936 | 13.936 | 13.936 | 1 |
| schedule_add (before recording) | latency p95 | ms | 128.599 | 128.599 | 128.599 | 1 |
| schedule_add (before recording) | latency p99 | ms | 129.513 | 129.513 | 129.513 | 1 |
| schedule_add (recording) | latency max | ms | 749.409 | 749.409 | 749.409 | 1 |
| schedule_add (recording) | latency p50 | ms | 14.718 | 14.718 | 14.718 | 1 |
| schedule_add (recording) | latency p95 | ms | 129.476 | 129.476 | 129.476 | 1 |
| schedule_add (recording) | latency p99 | ms | 145.283 | 145.283 | 145.283 | 1 |
| whole_run | cgroup_peak | bytes | 1021034496 | 1021034496 | 1021034496 | 1 |
| whole_run | cpu_ms | ms | 135820 | 135820 | 135820 | 1 |
| whole_run | database_file_updates | count | 24 | 24 | 24 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 453873664 | 453873664 | 453873664 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
