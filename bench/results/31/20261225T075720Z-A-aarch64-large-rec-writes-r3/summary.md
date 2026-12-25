# A (aarch64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T07:57:20+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 14.177 | 14.177 | 14.177 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.424 | 6.424 | 6.424 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.193 | 12.193 | 12.193 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 14.177 | 14.177 | 14.177 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.299 | 4.299 | 4.299 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.962 | 1.962 | 1.962 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 4.091 | 4.091 | 4.091 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.299 | 4.299 | 4.299 | 1 |
| programs_by_service (recording) | latency max | ms | 15.304 | 15.304 | 15.304 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.075 | 2.075 | 2.075 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.886 | 2.886 | 2.886 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.542 | 3.542 | 3.542 | 1 |
| record_by_id (after stop) | latency max | ms | 456.453 | 456.453 | 456.453 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.133 | 8.133 | 8.133 | 1 |
| record_by_id (after stop) | latency p95 | ms | 402.657 | 402.657 | 402.657 | 1 |
| record_by_id (after stop) | latency p99 | ms | 456.453 | 456.453 | 456.453 | 1 |
| record_by_id (before recording) | latency max | ms | 411.846 | 411.846 | 411.846 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.611 | 2.611 | 2.611 | 1 |
| record_by_id (before recording) | latency p95 | ms | 371.517 | 371.517 | 371.517 | 1 |
| record_by_id (before recording) | latency p99 | ms | 411.846 | 411.846 | 411.846 | 1 |
| record_by_id (recording) | latency max | ms | 965.288 | 965.288 | 965.288 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.68 | 2.68 | 2.68 | 1 |
| record_by_id (recording) | latency p95 | ms | 256.236 | 256.236 | 256.236 | 1 |
| record_by_id (recording) | latency p99 | ms | 433.364 | 433.364 | 433.364 | 1 |
| record_delete (recording) | latency max | ms | 889.444 | 889.444 | 889.444 | 1 |
| record_delete (recording) | latency p50 | ms | 17.809 | 17.809 | 17.809 | 1 |
| record_delete (recording) | latency p95 | ms | 415.363 | 415.363 | 415.363 | 1 |
| record_delete (recording) | latency p99 | ms | 889.444 | 889.444 | 889.444 | 1 |
| recording | cgroup_current max | bytes | 861917184 | 861917184 | 861917184 | 1 |
| recording | cgroup_current p50 | bytes | 840065024 | 840065024 | 840065024 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 647342 | 647342 | 647342 | 1 |
| recording | packets p50 | packets | 641503 | 641503 | 641503 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 911.087 | 911.087 | 911.087 | 1 |
| recording | start_delay p50 | ms | 32.629 | 32.629 | 32.629 | 1 |
| recording | start_request max | ms | 900.32 | 900.32 | 900.32 | 1 |
| recording | start_request p50 | ms | 23.311 | 23.311 | 23.311 | 1 |
| recording | stop_delay max | ms | 272.385 | 272.385 | 272.385 | 1 |
| recording | stop_delay p50 | ms | 0.838 | 0.838 | 0.838 | 1 |
| recording | stop_request max | ms | 278.993 | 278.993 | 278.993 | 1 |
| recording | stop_request p50 | ms | 9.077 | 9.077 | 9.077 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1047.29 | 1047.29 | 1047.29 | 1 |
| records_list (after stop) | latency p50 | ms | 458.353 | 458.353 | 458.353 | 1 |
| records_list (after stop) | latency p95 | ms | 938.785 | 938.785 | 938.785 | 1 |
| records_list (after stop) | latency p99 | ms | 1047.29 | 1047.29 | 1047.29 | 1 |
| records_list (before recording) | latency max | ms | 531.848 | 531.848 | 531.848 | 1 |
| records_list (before recording) | latency p50 | ms | 432.384 | 432.384 | 432.384 | 1 |
| records_list (before recording) | latency p95 | ms | 486.92 | 486.92 | 486.92 | 1 |
| records_list (before recording) | latency p99 | ms | 531.848 | 531.848 | 531.848 | 1 |
| records_list (recording) | latency max | ms | 1305.399 | 1305.399 | 1305.399 | 1 |
| records_list (recording) | latency p50 | ms | 453.574 | 453.574 | 453.574 | 1 |
| records_list (recording) | latency p95 | ms | 569.372 | 569.372 | 569.372 | 1 |
| records_list (recording) | latency p99 | ms | 608.497 | 608.497 | 608.497 | 1 |
| schedule_add (after stop) | latency max | ms | 866.818 | 866.818 | 866.818 | 1 |
| schedule_add (after stop) | latency p50 | ms | 256.034 | 256.034 | 256.034 | 1 |
| schedule_add (after stop) | latency p95 | ms | 681.864 | 681.864 | 681.864 | 1 |
| schedule_add (after stop) | latency p99 | ms | 866.818 | 866.818 | 866.818 | 1 |
| schedule_add (before recording) | latency max | ms | 536.1 | 536.1 | 536.1 | 1 |
| schedule_add (before recording) | latency p50 | ms | 45.829 | 45.829 | 45.829 | 1 |
| schedule_add (before recording) | latency p95 | ms | 281.453 | 281.453 | 281.453 | 1 |
| schedule_add (before recording) | latency p99 | ms | 536.1 | 536.1 | 536.1 | 1 |
| schedule_add (recording) | latency max | ms | 792.991 | 792.991 | 792.991 | 1 |
| schedule_add (recording) | latency p50 | ms | 246.346 | 246.346 | 246.346 | 1 |
| schedule_add (recording) | latency p95 | ms | 329.937 | 329.937 | 329.937 | 1 |
| schedule_add (recording) | latency p99 | ms | 724.009 | 724.009 | 724.009 | 1 |
| whole_run | cgroup_peak | bytes | 927641600 | 927641600 | 927641600 | 1 |
| whole_run | cpu_ms | ms | 271420 | 271420 | 271420 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 323088384 | 323088384 | 323088384 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
