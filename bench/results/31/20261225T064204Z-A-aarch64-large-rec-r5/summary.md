# A (aarch64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:42:05+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.915 | 10.915 | 10.915 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.382 | 6.382 | 6.382 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.179 | 10.179 | 10.179 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.915 | 10.915 | 10.915 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.712 | 4.712 | 4.712 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.916 | 1.916 | 1.916 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.808 | 3.808 | 3.808 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.712 | 4.712 | 4.712 | 1 |
| programs_by_service (recording) | latency max | ms | 7.89 | 7.89 | 7.89 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.1 | 2.1 | 2.1 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.949 | 2.949 | 2.949 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.427 | 4.427 | 4.427 | 1 |
| record_by_id (after stop) | latency max | ms | 1004.736 | 1004.736 | 1004.736 | 1 |
| record_by_id (after stop) | latency p50 | ms | 9.143 | 9.143 | 9.143 | 1 |
| record_by_id (after stop) | latency p95 | ms | 371.833 | 371.833 | 371.833 | 1 |
| record_by_id (after stop) | latency p99 | ms | 1004.736 | 1004.736 | 1004.736 | 1 |
| record_by_id (before recording) | latency max | ms | 319.161 | 319.161 | 319.161 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.701 | 2.701 | 2.701 | 1 |
| record_by_id (before recording) | latency p95 | ms | 140.806 | 140.806 | 140.806 | 1 |
| record_by_id (before recording) | latency p99 | ms | 319.161 | 319.161 | 319.161 | 1 |
| record_by_id (recording) | latency max | ms | 598.015 | 598.015 | 598.015 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.679 | 2.679 | 2.679 | 1 |
| record_by_id (recording) | latency p95 | ms | 45.066 | 45.066 | 45.066 | 1 |
| record_by_id (recording) | latency p99 | ms | 251.52 | 251.52 | 251.52 | 1 |
| record_delete (recording) | latency max | ms | 617.2 | 617.2 | 617.2 | 1 |
| record_delete (recording) | latency p50 | ms | 15.179 | 15.179 | 15.179 | 1 |
| record_delete (recording) | latency p95 | ms | 428.964 | 428.964 | 428.964 | 1 |
| record_delete (recording) | latency p99 | ms | 617.2 | 617.2 | 617.2 | 1 |
| recording | cgroup_current max | bytes | 837107712 | 837107712 | 837107712 | 1 |
| recording | cgroup_current p50 | bytes | 810934272 | 810934272 | 810934272 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 646645 | 646645 | 646645 | 1 |
| recording | packets p50 | packets | 639585.5 | 639585.5 | 639585.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 485.868 | 485.868 | 485.868 | 1 |
| recording | start_delay p50 | ms | 28.011 | 28.011 | 28.011 | 1 |
| recording | start_request max | ms | 612.281 | 612.281 | 612.281 | 1 |
| recording | start_request p50 | ms | 18.149 | 18.149 | 18.149 | 1 |
| recording | stop_delay max | ms | 151.212 | 151.212 | 151.212 | 1 |
| recording | stop_delay p50 | ms | -6.224 | -6.224 | -6.224 | 1 |
| recording | stop_request max | ms | 157.282 | 157.282 | 157.282 | 1 |
| recording | stop_request p50 | ms | 0.708 | 0.708 | 0.708 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 104 | 104 | 104 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1182.214 | 1182.214 | 1182.214 | 1 |
| records_list (after stop) | latency p50 | ms | 495.594 | 495.594 | 495.594 | 1 |
| records_list (after stop) | latency p95 | ms | 1010.501 | 1010.501 | 1010.501 | 1 |
| records_list (after stop) | latency p99 | ms | 1182.214 | 1182.214 | 1182.214 | 1 |
| records_list (before recording) | latency max | ms | 568.695 | 568.695 | 568.695 | 1 |
| records_list (before recording) | latency p50 | ms | 464.341 | 464.341 | 464.341 | 1 |
| records_list (before recording) | latency p95 | ms | 556.609 | 556.609 | 556.609 | 1 |
| records_list (before recording) | latency p99 | ms | 568.695 | 568.695 | 568.695 | 1 |
| records_list (recording) | latency max | ms | 660.334 | 660.334 | 660.334 | 1 |
| records_list (recording) | latency p50 | ms | 492.637 | 492.637 | 492.637 | 1 |
| records_list (recording) | latency p95 | ms | 556.319 | 556.319 | 556.319 | 1 |
| records_list (recording) | latency p99 | ms | 637.787 | 637.787 | 637.787 | 1 |
| whole_run | cgroup_peak | bytes | 889511936 | 889511936 | 889511936 | 1 |
| whole_run | cpu_ms | ms | 272200 | 272200 | 272200 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 305451008 | 305451008 | 305451008 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
