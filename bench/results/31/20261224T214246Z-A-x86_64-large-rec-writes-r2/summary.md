# A (x86_64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T21:42:47+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 18.51 | 18.51 | 18.51 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 9.873 | 9.873 | 9.873 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 17.632 | 17.632 | 17.632 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 18.51 | 18.51 | 18.51 | 1 |
| programs_by_service (before recording) | latency max | ms | 7.137 | 7.137 | 7.137 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 2.185 | 2.185 | 2.185 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 6.182 | 6.182 | 6.182 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 7.137 | 7.137 | 7.137 | 1 |
| programs_by_service (recording) | latency max | ms | 9.305 | 9.305 | 9.305 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.348 | 2.348 | 2.348 | 1 |
| programs_by_service (recording) | latency p95 | ms | 5.686 | 5.686 | 5.686 | 1 |
| programs_by_service (recording) | latency p99 | ms | 7.755 | 7.755 | 7.755 | 1 |
| record_by_id (after stop) | latency max | ms | 501.349 | 501.349 | 501.349 | 1 |
| record_by_id (after stop) | latency p50 | ms | 11.528 | 11.528 | 11.528 | 1 |
| record_by_id (after stop) | latency p95 | ms | 430.396 | 430.396 | 430.396 | 1 |
| record_by_id (after stop) | latency p99 | ms | 501.349 | 501.349 | 501.349 | 1 |
| record_by_id (before recording) | latency max | ms | 34.983 | 34.983 | 34.983 | 1 |
| record_by_id (before recording) | latency p50 | ms | 4.064 | 4.064 | 4.064 | 1 |
| record_by_id (before recording) | latency p95 | ms | 24.216 | 24.216 | 24.216 | 1 |
| record_by_id (before recording) | latency p99 | ms | 34.983 | 34.983 | 34.983 | 1 |
| record_by_id (recording) | latency max | ms | 78.659 | 78.659 | 78.659 | 1 |
| record_by_id (recording) | latency p50 | ms | 4.295 | 4.295 | 4.295 | 1 |
| record_by_id (recording) | latency p95 | ms | 34.223 | 34.223 | 34.223 | 1 |
| record_by_id (recording) | latency p99 | ms | 54.698 | 54.698 | 54.698 | 1 |
| record_delete (recording) | latency max | ms | 697.108 | 697.108 | 697.108 | 1 |
| record_delete (recording) | latency p50 | ms | 26.009 | 26.009 | 26.009 | 1 |
| record_delete (recording) | latency p95 | ms | 580.745 | 580.745 | 580.745 | 1 |
| record_delete (recording) | latency p99 | ms | 697.108 | 697.108 | 697.108 | 1 |
| recording | cgroup_current max | bytes | 846311424 | 846311424 | 846311424 | 1 |
| recording | cgroup_current p50 | bytes | 823799808 | 823799808 | 823799808 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642636 | 642636 | 642636 | 1 |
| recording | packets p50 | packets | 640631.5 | 640631.5 | 640631.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 695.909 | 695.909 | 695.909 | 1 |
| recording | start_delay p50 | ms | 36.812 | 36.812 | 36.812 | 1 |
| recording | start_request max | ms | 696.831 | 696.831 | 696.831 | 1 |
| recording | start_request p50 | ms | 22.635 | 22.635 | 22.635 | 1 |
| recording | stop_delay max | ms | 189.686 | 189.686 | 189.686 | 1 |
| recording | stop_delay p50 | ms | -5.326 | -5.326 | -5.326 | 1 |
| recording | stop_request max | ms | 193.874 | 193.874 | 193.874 | 1 |
| recording | stop_request p50 | ms | 2.226 | 2.226 | 2.226 | 1 |
| recording | truncated_bytes max | bytes | 180 | 180 | 180 | 1 |
| recording | truncated_bytes p50 | bytes | 102 | 102 | 102 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1322.33 | 1322.33 | 1322.33 | 1 |
| records_list (after stop) | latency p50 | ms | 694.818 | 694.818 | 694.818 | 1 |
| records_list (after stop) | latency p95 | ms | 1233.13 | 1233.13 | 1233.13 | 1 |
| records_list (after stop) | latency p99 | ms | 1322.33 | 1322.33 | 1322.33 | 1 |
| records_list (before recording) | latency max | ms | 742.408 | 742.408 | 742.408 | 1 |
| records_list (before recording) | latency p50 | ms | 600.185 | 600.185 | 600.185 | 1 |
| records_list (before recording) | latency p95 | ms | 680.195 | 680.195 | 680.195 | 1 |
| records_list (before recording) | latency p99 | ms | 742.408 | 742.408 | 742.408 | 1 |
| records_list (recording) | latency max | ms | 861.929 | 861.929 | 861.929 | 1 |
| records_list (recording) | latency p50 | ms | 624.527 | 624.527 | 624.527 | 1 |
| records_list (recording) | latency p95 | ms | 714.131 | 714.131 | 714.131 | 1 |
| records_list (recording) | latency p99 | ms | 782.431 | 782.431 | 782.431 | 1 |
| schedule_add (after stop) | latency max | ms | 1169.773 | 1169.773 | 1169.773 | 1 |
| schedule_add (after stop) | latency p50 | ms | 405.712 | 405.712 | 405.712 | 1 |
| schedule_add (after stop) | latency p95 | ms | 1057.254 | 1057.254 | 1057.254 | 1 |
| schedule_add (after stop) | latency p99 | ms | 1169.773 | 1169.773 | 1169.773 | 1 |
| schedule_add (before recording) | latency max | ms | 780.374 | 780.374 | 780.374 | 1 |
| schedule_add (before recording) | latency p50 | ms | 430.58 | 430.58 | 430.58 | 1 |
| schedule_add (before recording) | latency p95 | ms | 499.378 | 499.378 | 499.378 | 1 |
| schedule_add (before recording) | latency p99 | ms | 780.374 | 780.374 | 780.374 | 1 |
| schedule_add (recording) | latency max | ms | 927.162 | 927.162 | 927.162 | 1 |
| schedule_add (recording) | latency p50 | ms | 462.998 | 462.998 | 462.998 | 1 |
| schedule_add (recording) | latency p95 | ms | 536.116 | 536.116 | 536.116 | 1 |
| schedule_add (recording) | latency p99 | ms | 776.251 | 776.251 | 776.251 | 1 |
| whole_run | cgroup_peak | bytes | 896270336 | 896270336 | 896270336 | 1 |
| whole_run | cpu_ms | ms | 319040 | 319040 | 319040 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 38 | 38 | 38 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 314351616 | 314351616 | 314351616 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
