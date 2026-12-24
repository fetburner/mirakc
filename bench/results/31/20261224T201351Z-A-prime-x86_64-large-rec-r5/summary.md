# A-prime (x86_64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:13:51+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.361 | 11.361 | 11.361 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.216 | 7.216 | 7.216 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 8.761 | 8.761 | 8.761 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.361 | 11.361 | 11.361 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.944 | 2.944 | 2.944 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.207 | 1.207 | 1.207 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.167 | 2.167 | 2.167 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.944 | 2.944 | 2.944 | 1 |
| programs_by_service (recording) | latency max | ms | 14.587 | 14.587 | 14.587 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.609 | 1.609 | 1.609 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.569 | 2.569 | 2.569 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.838 | 4.838 | 4.838 | 1 |
| record_by_id (after stop) | latency max | ms | 68.099 | 68.099 | 68.099 | 1 |
| record_by_id (after stop) | latency p50 | ms | 9.424 | 9.424 | 9.424 | 1 |
| record_by_id (after stop) | latency p95 | ms | 38.188 | 38.188 | 38.188 | 1 |
| record_by_id (after stop) | latency p99 | ms | 68.099 | 68.099 | 68.099 | 1 |
| record_by_id (before recording) | latency max | ms | 27.838 | 27.838 | 27.838 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.332 | 3.332 | 3.332 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.758 | 4.758 | 4.758 | 1 |
| record_by_id (before recording) | latency p99 | ms | 27.838 | 27.838 | 27.838 | 1 |
| record_by_id (recording) | latency max | ms | 91.324 | 91.324 | 91.324 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.291 | 3.291 | 3.291 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.87 | 4.87 | 4.87 | 1 |
| record_by_id (recording) | latency p99 | ms | 44.726 | 44.726 | 44.726 | 1 |
| record_delete (recording) | latency max | ms | 382.223 | 382.223 | 382.223 | 1 |
| record_delete (recording) | latency p50 | ms | 16.851 | 16.851 | 16.851 | 1 |
| record_delete (recording) | latency p95 | ms | 190.282 | 190.282 | 190.282 | 1 |
| record_delete (recording) | latency p99 | ms | 382.223 | 382.223 | 382.223 | 1 |
| recording | cgroup_current max | bytes | 974422016 | 974422016 | 974422016 | 1 |
| recording | cgroup_current p50 | bytes | 940826624 | 940826624 | 940826624 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642287 | 642287 | 642287 | 1 |
| recording | packets p50 | packets | 638540 | 638540 | 638540 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 226.548 | 226.548 | 226.548 | 1 |
| recording | start_delay p50 | ms | 36.445 | 36.445 | 36.445 | 1 |
| recording | start_request max | ms | 212.286 | 212.286 | 212.286 | 1 |
| recording | start_request p50 | ms | 19.338 | 19.338 | 19.338 | 1 |
| recording | stop_delay max | ms | 126.963 | 126.963 | 126.963 | 1 |
| recording | stop_delay p50 | ms | -5.521 | -5.521 | -5.521 | 1 |
| recording | stop_request max | ms | 127.442 | 127.442 | 127.442 | 1 |
| recording | stop_request p50 | ms | 0.366 | 0.366 | 0.366 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 84 | 84 | 84 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 514.841 | 514.841 | 514.841 | 1 |
| records_list (after stop) | latency p50 | ms | 246.141 | 246.141 | 246.141 | 1 |
| records_list (after stop) | latency p95 | ms | 483.299 | 483.299 | 483.299 | 1 |
| records_list (after stop) | latency p99 | ms | 514.841 | 514.841 | 514.841 | 1 |
| records_list (before recording) | latency max | ms | 308.956 | 308.956 | 308.956 | 1 |
| records_list (before recording) | latency p50 | ms | 224.951 | 224.951 | 224.951 | 1 |
| records_list (before recording) | latency p95 | ms | 254.596 | 254.596 | 254.596 | 1 |
| records_list (before recording) | latency p99 | ms | 308.956 | 308.956 | 308.956 | 1 |
| records_list (recording) | latency max | ms | 333.399 | 333.399 | 333.399 | 1 |
| records_list (recording) | latency p50 | ms | 230.06 | 230.06 | 230.06 | 1 |
| records_list (recording) | latency p95 | ms | 256.047 | 256.047 | 256.047 | 1 |
| records_list (recording) | latency p99 | ms | 308.492 | 308.492 | 308.492 | 1 |
| whole_run | cgroup_peak | bytes | 995803136 | 995803136 | 995803136 | 1 |
| whole_run | cpu_ms | ms | 207330 | 207330 | 207330 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 437706752 | 437706752 | 437706752 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
