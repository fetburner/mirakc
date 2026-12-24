# A-prime (x86_64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T21:52:03+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 6.69 | 6.69 | 6.69 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.555 | 2.555 | 2.555 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.812 | 5.812 | 5.812 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 6.69 | 6.69 | 6.69 | 1 |
| programs_by_service (before recording) | latency max | ms | 10.088 | 10.088 | 10.088 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.034 | 1.034 | 1.034 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 9.291 | 9.291 | 9.291 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 10.088 | 10.088 | 10.088 | 1 |
| programs_by_service (recording) | latency max | ms | 13.399 | 13.399 | 13.399 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.342 | 1.342 | 1.342 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.035 | 3.035 | 3.035 | 1 |
| programs_by_service (recording) | latency p99 | ms | 11.422 | 11.422 | 11.422 | 1 |
| record_by_id (after stop) | latency max | ms | 311.909 | 311.909 | 311.909 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.674 | 5.674 | 5.674 | 1 |
| record_by_id (after stop) | latency p95 | ms | 181.657 | 181.657 | 181.657 | 1 |
| record_by_id (after stop) | latency p99 | ms | 311.909 | 311.909 | 311.909 | 1 |
| record_by_id (before recording) | latency max | ms | 539.403 | 539.403 | 539.403 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.081 | 2.081 | 2.081 | 1 |
| record_by_id (before recording) | latency p95 | ms | 12.051 | 12.051 | 12.051 | 1 |
| record_by_id (before recording) | latency p99 | ms | 539.403 | 539.403 | 539.403 | 1 |
| record_by_id (recording) | latency max | ms | 1361.239 | 1361.239 | 1361.239 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.097 | 2.097 | 2.097 | 1 |
| record_by_id (recording) | latency p95 | ms | 65.841 | 65.841 | 65.841 | 1 |
| record_by_id (recording) | latency p99 | ms | 518.591 | 518.591 | 518.591 | 1 |
| record_delete (recording) | latency max | ms | 961.012 | 961.012 | 961.012 | 1 |
| record_delete (recording) | latency p50 | ms | 28.652 | 28.652 | 28.652 | 1 |
| record_delete (recording) | latency p95 | ms | 221.666 | 221.666 | 221.666 | 1 |
| record_delete (recording) | latency p99 | ms | 961.012 | 961.012 | 961.012 | 1 |
| recording | cgroup_current max | bytes | 1207263232 | 1207263232 | 1207263232 | 1 |
| recording | cgroup_current p50 | bytes | 1112588288 | 1112588288 | 1112588288 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642461 | 642461 | 642461 | 1 |
| recording | packets p50 | packets | 639411.5 | 639411.5 | 639411.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 981.347 | 981.347 | 981.347 | 1 |
| recording | start_delay p50 | ms | 33.012 | 33.012 | 33.012 | 1 |
| recording | start_request max | ms | 989.372 | 989.372 | 989.372 | 1 |
| recording | start_request p50 | ms | 32.719 | 32.719 | 32.719 | 1 |
| recording | stop_delay max | ms | 144.648 | 144.648 | 144.648 | 1 |
| recording | stop_delay p50 | ms | -6.056 | -6.056 | -6.056 | 1 |
| recording | stop_request max | ms | 160.274 | 160.274 | 160.274 | 1 |
| recording | stop_request p50 | ms | 0.442 | 0.442 | 0.442 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 74 | 74 | 74 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 538.742 | 538.742 | 538.742 | 1 |
| records_list (after stop) | latency p50 | ms | 213.851 | 213.851 | 213.851 | 1 |
| records_list (after stop) | latency p95 | ms | 490.309 | 490.309 | 490.309 | 1 |
| records_list (after stop) | latency p99 | ms | 538.742 | 538.742 | 538.742 | 1 |
| records_list (before recording) | latency max | ms | 301.848 | 301.848 | 301.848 | 1 |
| records_list (before recording) | latency p50 | ms | 182.882 | 182.882 | 182.882 | 1 |
| records_list (before recording) | latency p95 | ms | 228.471 | 228.471 | 228.471 | 1 |
| records_list (before recording) | latency p99 | ms | 301.848 | 301.848 | 301.848 | 1 |
| records_list (recording) | latency max | ms | 572.68 | 572.68 | 572.68 | 1 |
| records_list (recording) | latency p50 | ms | 194.537 | 194.537 | 194.537 | 1 |
| records_list (recording) | latency p95 | ms | 255.256 | 255.256 | 255.256 | 1 |
| records_list (recording) | latency p99 | ms | 401.749 | 401.749 | 401.749 | 1 |
| schedule_add (after stop) | latency max | ms | 428.936 | 428.936 | 428.936 | 1 |
| schedule_add (after stop) | latency p50 | ms | 14.932 | 14.932 | 14.932 | 1 |
| schedule_add (after stop) | latency p95 | ms | 370.186 | 370.186 | 370.186 | 1 |
| schedule_add (after stop) | latency p99 | ms | 428.936 | 428.936 | 428.936 | 1 |
| schedule_add (before recording) | latency max | ms | 627.929 | 627.929 | 627.929 | 1 |
| schedule_add (before recording) | latency p50 | ms | 27.19 | 27.19 | 27.19 | 1 |
| schedule_add (before recording) | latency p95 | ms | 134.105 | 134.105 | 134.105 | 1 |
| schedule_add (before recording) | latency p99 | ms | 569.412 | 569.412 | 569.412 | 1 |
| schedule_add (recording) | latency max | ms | 1537.372 | 1537.372 | 1537.372 | 1 |
| schedule_add (recording) | latency p50 | ms | 11.138 | 11.138 | 11.138 | 1 |
| schedule_add (recording) | latency p95 | ms | 144.673 | 144.673 | 144.673 | 1 |
| schedule_add (recording) | latency p99 | ms | 488.895 | 488.895 | 488.895 | 1 |
| whole_run | cgroup_peak | bytes | 1236430848 | 1236430848 | 1236430848 | 1 |
| whole_run | cpu_ms | ms | 188760 | 188760 | 188760 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 663220224 | 663220224 | 663220224 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
