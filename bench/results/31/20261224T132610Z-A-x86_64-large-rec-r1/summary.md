# A (x86_64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T13:26:10+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.906 | 11.906 | 11.906 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.781 | 4.781 | 4.781 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.766 | 9.766 | 9.766 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.906 | 11.906 | 11.906 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.243 | 4.243 | 4.243 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 2.054 | 2.054 | 2.054 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.85 | 3.85 | 3.85 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.243 | 4.243 | 4.243 | 1 |
| programs_by_service (recording) | latency max | ms | 66.675 | 66.675 | 66.675 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.981 | 1.981 | 1.981 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.995 | 2.995 | 2.995 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.632 | 4.632 | 4.632 | 1 |
| record_by_id (after stop) | latency max | ms | 343.099 | 343.099 | 343.099 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.557 | 8.557 | 8.557 | 1 |
| record_by_id (after stop) | latency p95 | ms | 326.398 | 326.398 | 326.398 | 1 |
| record_by_id (after stop) | latency p99 | ms | 343.099 | 343.099 | 343.099 | 1 |
| record_by_id (before recording) | latency max | ms | 118.281 | 118.281 | 118.281 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.709 | 2.709 | 2.709 | 1 |
| record_by_id (before recording) | latency p95 | ms | 92.96 | 92.96 | 92.96 | 1 |
| record_by_id (before recording) | latency p99 | ms | 118.281 | 118.281 | 118.281 | 1 |
| record_by_id (recording) | latency max | ms | 166.189 | 166.189 | 166.189 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.074 | 3.074 | 3.074 | 1 |
| record_by_id (recording) | latency p95 | ms | 92.533 | 92.533 | 92.533 | 1 |
| record_by_id (recording) | latency p99 | ms | 136.864 | 136.864 | 136.864 | 1 |
| record_delete (recording) | latency max | ms | 496.325 | 496.325 | 496.325 | 1 |
| record_delete (recording) | latency p50 | ms | 17.663 | 17.663 | 17.663 | 1 |
| record_delete (recording) | latency p95 | ms | 460.147 | 460.147 | 460.147 | 1 |
| record_delete (recording) | latency p99 | ms | 496.325 | 496.325 | 496.325 | 1 |
| recording | cgroup_current max | bytes | 843145216 | 843145216 | 843145216 | 1 |
| recording | cgroup_current p50 | bytes | 815095808 | 815095808 | 815095808 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 645250 | 645250 | 645250 | 1 |
| recording | packets p50 | packets | 639847 | 639847 | 639847 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 508.462 | 508.462 | 508.462 | 1 |
| recording | start_delay p50 | ms | 36.259 | 36.259 | 36.259 | 1 |
| recording | start_request max | ms | 492.431 | 492.431 | 492.431 | 1 |
| recording | start_request p50 | ms | 17.522 | 17.522 | 17.522 | 1 |
| recording | stop_delay max | ms | 426.746 | 426.746 | 426.746 | 1 |
| recording | stop_delay p50 | ms | -3.221 | -3.221 | -3.221 | 1 |
| recording | stop_request max | ms | 427.406 | 427.406 | 427.406 | 1 |
| recording | stop_request p50 | ms | 6.518 | 6.518 | 6.518 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 104 | 104 | 104 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1103.269 | 1103.269 | 1103.269 | 1 |
| records_list (after stop) | latency p50 | ms | 584.357 | 584.357 | 584.357 | 1 |
| records_list (after stop) | latency p95 | ms | 1056.07 | 1056.07 | 1056.07 | 1 |
| records_list (after stop) | latency p99 | ms | 1103.269 | 1103.269 | 1103.269 | 1 |
| records_list (before recording) | latency max | ms | 626.295 | 626.295 | 626.295 | 1 |
| records_list (before recording) | latency p50 | ms | 523.827 | 523.827 | 523.827 | 1 |
| records_list (before recording) | latency p95 | ms | 614.509 | 614.509 | 614.509 | 1 |
| records_list (before recording) | latency p99 | ms | 626.295 | 626.295 | 626.295 | 1 |
| records_list (recording) | latency max | ms | 922.876 | 922.876 | 922.876 | 1 |
| records_list (recording) | latency p50 | ms | 548.524 | 548.524 | 548.524 | 1 |
| records_list (recording) | latency p95 | ms | 648.644 | 648.644 | 648.644 | 1 |
| records_list (recording) | latency p99 | ms | 670.109 | 670.109 | 670.109 | 1 |
| whole_run | cgroup_peak | bytes | 891863040 | 891863040 | 891863040 | 1 |
| whole_run | cpu_ms | ms | 283480 | 283480 | 283480 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 38 | 38 | 38 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 331063296 | 331063296 | 331063296 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
