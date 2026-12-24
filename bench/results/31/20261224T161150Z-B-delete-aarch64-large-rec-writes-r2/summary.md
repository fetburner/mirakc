# B-delete (aarch64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T16:11:50+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.912 | 11.912 | 11.912 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.571 | 6.571 | 6.571 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.174 | 11.174 | 11.174 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.912 | 11.912 | 11.912 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.107 | 5.107 | 5.107 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.561 | 1.561 | 1.561 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.095 | 2.095 | 2.095 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.107 | 5.107 | 5.107 | 1 |
| programs_by_service (recording) | latency max | ms | 123.493 | 123.493 | 123.493 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.691 | 1.691 | 1.691 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.338 | 2.338 | 2.338 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.399 | 4.399 | 4.399 | 1 |
| record_by_id (after stop) | latency max | ms | 41.052 | 41.052 | 41.052 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.849 | 8.849 | 8.849 | 1 |
| record_by_id (after stop) | latency p95 | ms | 12.684 | 12.684 | 12.684 | 1 |
| record_by_id (after stop) | latency p99 | ms | 41.052 | 41.052 | 41.052 | 1 |
| record_by_id (before recording) | latency max | ms | 74.925 | 74.925 | 74.925 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.711 | 3.711 | 3.711 | 1 |
| record_by_id (before recording) | latency p95 | ms | 6.347 | 6.347 | 6.347 | 1 |
| record_by_id (before recording) | latency p99 | ms | 74.925 | 74.925 | 74.925 | 1 |
| record_by_id (recording) | latency max | ms | 739.629 | 739.629 | 739.629 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.674 | 3.674 | 3.674 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.148 | 6.148 | 6.148 | 1 |
| record_by_id (recording) | latency p99 | ms | 75.703 | 75.703 | 75.703 | 1 |
| record_delete (recording) | latency max | ms | 336.791 | 336.791 | 336.791 | 1 |
| record_delete (recording) | latency p50 | ms | 12.917 | 12.917 | 12.917 | 1 |
| record_delete (recording) | latency p95 | ms | 131.743 | 131.743 | 131.743 | 1 |
| record_delete (recording) | latency p99 | ms | 336.791 | 336.791 | 336.791 | 1 |
| recording | cgroup_current max | bytes | 1025396736 | 1025396736 | 1025396736 | 1 |
| recording | cgroup_current p50 | bytes | 957935616 | 957935616 | 957935616 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639498 | 639498 | 639498 | 1 |
| recording | packets p50 | packets | 638540 | 638540 | 638540 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 359.018 | 359.018 | 359.018 | 1 |
| recording | start_delay p50 | ms | 25.282 | 25.282 | 25.282 | 1 |
| recording | start_request max | ms | 343.65 | 343.65 | 343.65 | 1 |
| recording | start_request p50 | ms | 7.88 | 7.88 | 7.88 | 1 |
| recording | stop_delay max | ms | 8.542 | 8.542 | 8.542 | 1 |
| recording | stop_delay p50 | ms | -4.381 | -4.381 | -4.381 | 1 |
| recording | stop_request max | ms | 18.248 | 18.248 | 18.248 | 1 |
| recording | stop_request p50 | ms | 0.696 | 0.696 | 0.696 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 573.359 | 573.359 | 573.359 | 1 |
| records_list (after stop) | latency p50 | ms | 116.082 | 116.082 | 116.082 | 1 |
| records_list (after stop) | latency p95 | ms | 197.146 | 197.146 | 197.146 | 1 |
| records_list (after stop) | latency p99 | ms | 573.359 | 573.359 | 573.359 | 1 |
| records_list (before recording) | latency max | ms | 221.251 | 221.251 | 221.251 | 1 |
| records_list (before recording) | latency p50 | ms | 98.276 | 98.276 | 98.276 | 1 |
| records_list (before recording) | latency p95 | ms | 110.898 | 110.898 | 110.898 | 1 |
| records_list (before recording) | latency p99 | ms | 221.251 | 221.251 | 221.251 | 1 |
| records_list (recording) | latency max | ms | 699.017 | 699.017 | 699.017 | 1 |
| records_list (recording) | latency p50 | ms | 98.825 | 98.825 | 98.825 | 1 |
| records_list (recording) | latency p95 | ms | 106.724 | 106.724 | 106.724 | 1 |
| records_list (recording) | latency p99 | ms | 134.081 | 134.081 | 134.081 | 1 |
| schedule_add (after stop) | latency max | ms | 570.707 | 570.707 | 570.707 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.844 | 6.844 | 6.844 | 1 |
| schedule_add (after stop) | latency p95 | ms | 88.019 | 88.019 | 88.019 | 1 |
| schedule_add (after stop) | latency p99 | ms | 570.707 | 570.707 | 570.707 | 1 |
| schedule_add (before recording) | latency max | ms | 135.653 | 135.653 | 135.653 | 1 |
| schedule_add (before recording) | latency p50 | ms | 6.042 | 6.042 | 6.042 | 1 |
| schedule_add (before recording) | latency p95 | ms | 128.766 | 128.766 | 128.766 | 1 |
| schedule_add (before recording) | latency p99 | ms | 134.997 | 134.997 | 134.997 | 1 |
| schedule_add (recording) | latency max | ms | 874.898 | 874.898 | 874.898 | 1 |
| schedule_add (recording) | latency p50 | ms | 16.718 | 16.718 | 16.718 | 1 |
| schedule_add (recording) | latency p95 | ms | 134.914 | 134.914 | 134.914 | 1 |
| schedule_add (recording) | latency p99 | ms | 154.925 | 154.925 | 154.925 | 1 |
| whole_run | cgroup_peak | bytes | 1051041792 | 1051041792 | 1051041792 | 1 |
| whole_run | cpu_ms | ms | 138900 | 138900 | 138900 | 1 |
| whole_run | database_file_updates | count | 1442 | 1442 | 1442 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 487600128 | 487600128 | 487600128 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
