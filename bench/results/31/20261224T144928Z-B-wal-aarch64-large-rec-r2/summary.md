# B-wal (aarch64-large-rec-r2)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:49:28+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 136.812 | 136.812 | 136.812 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.399 | 6.399 | 6.399 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.42 | 10.42 | 10.42 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 136.812 | 136.812 | 136.812 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.657 | 2.657 | 2.657 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.339 | 1.339 | 1.339 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.72 | 1.72 | 1.72 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.657 | 2.657 | 2.657 | 1 |
| programs_by_service (recording) | latency max | ms | 6.609 | 6.609 | 6.609 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.614 | 1.614 | 1.614 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.219 | 2.219 | 2.219 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.597 | 3.597 | 3.597 | 1 |
| record_by_id (after stop) | latency max | ms | 124.787 | 124.787 | 124.787 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.715 | 8.715 | 8.715 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.028 | 14.028 | 14.028 | 1 |
| record_by_id (after stop) | latency p99 | ms | 124.787 | 124.787 | 124.787 | 1 |
| record_by_id (before recording) | latency max | ms | 4.826 | 4.826 | 4.826 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.949 | 2.949 | 2.949 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.914 | 3.914 | 3.914 | 1 |
| record_by_id (before recording) | latency p99 | ms | 4.826 | 4.826 | 4.826 | 1 |
| record_by_id (recording) | latency max | ms | 92.251 | 92.251 | 92.251 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.998 | 2.998 | 2.998 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.045 | 4.045 | 4.045 | 1 |
| record_by_id (recording) | latency p99 | ms | 11.817 | 11.817 | 11.817 | 1 |
| record_delete (recording) | latency max | ms | 136.993 | 136.993 | 136.993 | 1 |
| record_delete (recording) | latency p50 | ms | 6.821 | 6.821 | 6.821 | 1 |
| record_delete (recording) | latency p95 | ms | 130.2 | 130.2 | 130.2 | 1 |
| record_delete (recording) | latency p99 | ms | 136.993 | 136.993 | 136.993 | 1 |
| recording | cgroup_current max | bytes | 1017131008 | 1017131008 | 1017131008 | 1 |
| recording | cgroup_current p50 | bytes | 1005248512 | 1005248512 | 1005248512 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639324 | 639324 | 639324 | 1 |
| recording | packets p50 | packets | 638888.5 | 638888.5 | 638888.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 107.31 | 107.31 | 107.31 | 1 |
| recording | start_delay p50 | ms | 25.531 | 25.531 | 25.531 | 1 |
| recording | start_request max | ms | 86.821 | 86.821 | 86.821 | 1 |
| recording | start_request p50 | ms | 5.664 | 5.664 | 5.664 | 1 |
| recording | stop_delay max | ms | 15.595 | 15.595 | 15.595 | 1 |
| recording | stop_delay p50 | ms | -4.347 | -4.347 | -4.347 | 1 |
| recording | stop_request max | ms | 17.533 | 17.533 | 17.533 | 1 |
| recording | stop_request p50 | ms | 1.495 | 1.495 | 1.495 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 236.184 | 236.184 | 236.184 | 1 |
| records_list (after stop) | latency p50 | ms | 115.998 | 115.998 | 115.998 | 1 |
| records_list (after stop) | latency p95 | ms | 155.731 | 155.731 | 155.731 | 1 |
| records_list (after stop) | latency p99 | ms | 236.184 | 236.184 | 236.184 | 1 |
| records_list (before recording) | latency max | ms | 194.12 | 194.12 | 194.12 | 1 |
| records_list (before recording) | latency p50 | ms | 97.839 | 97.839 | 97.839 | 1 |
| records_list (before recording) | latency p95 | ms | 113.424 | 113.424 | 113.424 | 1 |
| records_list (before recording) | latency p99 | ms | 194.12 | 194.12 | 194.12 | 1 |
| records_list (recording) | latency max | ms | 232.175 | 232.175 | 232.175 | 1 |
| records_list (recording) | latency p50 | ms | 99.388 | 99.388 | 99.388 | 1 |
| records_list (recording) | latency p95 | ms | 108.496 | 108.496 | 108.496 | 1 |
| records_list (recording) | latency p99 | ms | 147.245 | 147.245 | 147.245 | 1 |
| whole_run | cgroup_peak | bytes | 1064284160 | 1064284160 | 1064284160 | 1 |
| whole_run | cpu_ms | ms | 136140 | 136140 | 136140 | 1 |
| whole_run | database_file_updates | count | 8 | 8 | 8 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 515805184 | 515805184 | 515805184 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
