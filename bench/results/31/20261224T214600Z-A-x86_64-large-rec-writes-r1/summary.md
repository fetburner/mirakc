# A (x86_64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T21:46:00+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 237.383 | 237.383 | 237.383 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.437 | 2.437 | 2.437 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.63 | 7.63 | 7.63 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 237.383 | 237.383 | 237.383 | 1 |
| programs_by_service (before recording) | latency max | ms | 21.105 | 21.105 | 21.105 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.405 | 1.405 | 1.405 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.775 | 1.775 | 1.775 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 21.105 | 21.105 | 21.105 | 1 |
| programs_by_service (recording) | latency max | ms | 146.673 | 146.673 | 146.673 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.531 | 1.531 | 1.531 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.008 | 2.008 | 2.008 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.662 | 4.662 | 4.662 | 1 |
| record_by_id (after stop) | latency max | ms | 516.733 | 516.733 | 516.733 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.541 | 6.541 | 6.541 | 1 |
| record_by_id (after stop) | latency p95 | ms | 292.944 | 292.944 | 292.944 | 1 |
| record_by_id (after stop) | latency p99 | ms | 516.733 | 516.733 | 516.733 | 1 |
| record_by_id (before recording) | latency max | ms | 444.962 | 444.962 | 444.962 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.759 | 1.759 | 1.759 | 1 |
| record_by_id (before recording) | latency p95 | ms | 160.331 | 160.331 | 160.331 | 1 |
| record_by_id (before recording) | latency p99 | ms | 444.962 | 444.962 | 444.962 | 1 |
| record_by_id (recording) | latency max | ms | 1333.863 | 1333.863 | 1333.863 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.787 | 1.787 | 1.787 | 1 |
| record_by_id (recording) | latency p95 | ms | 331.078 | 331.078 | 331.078 | 1 |
| record_by_id (recording) | latency p99 | ms | 467.758 | 467.758 | 467.758 | 1 |
| record_delete (recording) | latency max | ms | 689.774 | 689.774 | 689.774 | 1 |
| record_delete (recording) | latency p50 | ms | 23.098 | 23.098 | 23.098 | 1 |
| record_delete (recording) | latency p95 | ms | 437.497 | 437.497 | 437.497 | 1 |
| record_delete (recording) | latency p99 | ms | 689.774 | 689.774 | 689.774 | 1 |
| recording | cgroup_current max | bytes | 864641024 | 864641024 | 864641024 | 1 |
| recording | cgroup_current p50 | bytes | 845922304 | 845922304 | 845922304 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642636 | 642636 | 642636 | 1 |
| recording | packets p50 | packets | 639585.5 | 639585.5 | 639585.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 708.969 | 708.969 | 708.969 | 1 |
| recording | start_delay p50 | ms | 24.613 | 24.613 | 24.613 | 1 |
| recording | start_request max | ms | 698.7 | 698.7 | 698.7 | 1 |
| recording | start_request p50 | ms | 24.102 | 24.102 | 24.102 | 1 |
| recording | stop_delay max | ms | 325.749 | 325.749 | 325.749 | 1 |
| recording | stop_delay p50 | ms | -0.546 | -0.546 | -0.546 | 1 |
| recording | stop_request max | ms | 331.683 | 331.683 | 331.683 | 1 |
| recording | stop_request p50 | ms | 6.203 | 6.203 | 6.203 | 1 |
| recording | truncated_bytes max | bytes | 180 | 180 | 180 | 1 |
| recording | truncated_bytes p50 | bytes | 110 | 110 | 110 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 902.102 | 902.102 | 902.102 | 1 |
| records_list (after stop) | latency p50 | ms | 492.437 | 492.437 | 492.437 | 1 |
| records_list (after stop) | latency p95 | ms | 840.206 | 840.206 | 840.206 | 1 |
| records_list (after stop) | latency p99 | ms | 902.102 | 902.102 | 902.102 | 1 |
| records_list (before recording) | latency max | ms | 553.879 | 553.879 | 553.879 | 1 |
| records_list (before recording) | latency p50 | ms | 435.637 | 435.637 | 435.637 | 1 |
| records_list (before recording) | latency p95 | ms | 502.748 | 502.748 | 502.748 | 1 |
| records_list (before recording) | latency p99 | ms | 553.879 | 553.879 | 553.879 | 1 |
| records_list (recording) | latency max | ms | 859.341 | 859.341 | 859.341 | 1 |
| records_list (recording) | latency p50 | ms | 462.061 | 462.061 | 462.061 | 1 |
| records_list (recording) | latency p95 | ms | 540.984 | 540.984 | 540.984 | 1 |
| records_list (recording) | latency p99 | ms | 633.361 | 633.361 | 633.361 | 1 |
| schedule_add (after stop) | latency max | ms | 768.803 | 768.803 | 768.803 | 1 |
| schedule_add (after stop) | latency p50 | ms | 246.387 | 246.387 | 246.387 | 1 |
| schedule_add (after stop) | latency p95 | ms | 704.725 | 704.725 | 704.725 | 1 |
| schedule_add (after stop) | latency p99 | ms | 768.803 | 768.803 | 768.803 | 1 |
| schedule_add (before recording) | latency max | ms | 800.742 | 800.742 | 800.742 | 1 |
| schedule_add (before recording) | latency p50 | ms | 208.868 | 208.868 | 208.868 | 1 |
| schedule_add (before recording) | latency p95 | ms | 322.55 | 322.55 | 322.55 | 1 |
| schedule_add (before recording) | latency p99 | ms | 800.742 | 800.742 | 800.742 | 1 |
| schedule_add (recording) | latency max | ms | 868.499 | 868.499 | 868.499 | 1 |
| schedule_add (recording) | latency p50 | ms | 220.246 | 220.246 | 220.246 | 1 |
| schedule_add (recording) | latency p95 | ms | 348.349 | 348.349 | 348.349 | 1 |
| schedule_add (recording) | latency p99 | ms | 642.814 | 642.814 | 642.814 | 1 |
| whole_run | cgroup_peak | bytes | 905842688 | 905842688 | 905842688 | 1 |
| whole_run | cpu_ms | ms | 270310 | 270310 | 270310 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 329437184 | 329437184 | 329437184 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
