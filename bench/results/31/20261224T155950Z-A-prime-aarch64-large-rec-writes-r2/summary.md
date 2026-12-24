# A-prime (aarch64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:59:50+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 112.789 | 112.789 | 112.789 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.415 | 6.415 | 6.415 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.774 | 12.774 | 12.774 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 112.789 | 112.789 | 112.789 | 1 |
| programs_by_service (before recording) | latency max | ms | 9.463 | 9.463 | 9.463 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.419 | 1.419 | 1.419 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 8.675 | 8.675 | 8.675 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 9.463 | 9.463 | 9.463 | 1 |
| programs_by_service (recording) | latency max | ms | 110.991 | 110.991 | 110.991 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.685 | 1.685 | 1.685 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.071 | 3.071 | 3.071 | 1 |
| programs_by_service (recording) | latency p99 | ms | 9.845 | 9.845 | 9.845 | 1 |
| record_by_id (after stop) | latency max | ms | 349.132 | 349.132 | 349.132 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.342 | 8.342 | 8.342 | 1 |
| record_by_id (after stop) | latency p95 | ms | 122.999 | 122.999 | 122.999 | 1 |
| record_by_id (after stop) | latency p99 | ms | 349.132 | 349.132 | 349.132 | 1 |
| record_by_id (before recording) | latency max | ms | 374.784 | 374.784 | 374.784 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.895 | 2.895 | 2.895 | 1 |
| record_by_id (before recording) | latency p95 | ms | 62.89 | 62.89 | 62.89 | 1 |
| record_by_id (before recording) | latency p99 | ms | 374.784 | 374.784 | 374.784 | 1 |
| record_by_id (recording) | latency max | ms | 548.044 | 548.044 | 548.044 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.765 | 2.765 | 2.765 | 1 |
| record_by_id (recording) | latency p95 | ms | 55.579 | 55.579 | 55.579 | 1 |
| record_by_id (recording) | latency p99 | ms | 354.379 | 354.379 | 354.379 | 1 |
| record_delete (recording) | latency max | ms | 387.384 | 387.384 | 387.384 | 1 |
| record_delete (recording) | latency p50 | ms | 21.776 | 21.776 | 21.776 | 1 |
| record_delete (recording) | latency p95 | ms | 139.164 | 139.164 | 139.164 | 1 |
| record_delete (recording) | latency p99 | ms | 387.384 | 387.384 | 387.384 | 1 |
| recording | cgroup_current max | bytes | 1119350784 | 1119350784 | 1119350784 | 1 |
| recording | cgroup_current p50 | bytes | 1081360384 | 1081360384 | 1081360384 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642636 | 642636 | 642636 | 1 |
| recording | packets p50 | packets | 639847 | 639847 | 639847 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 329.536 | 329.536 | 329.536 | 1 |
| recording | start_delay p50 | ms | 33.796 | 33.796 | 33.796 | 1 |
| recording | start_request max | ms | 330.653 | 330.653 | 330.653 | 1 |
| recording | start_request p50 | ms | 30.69 | 30.69 | 30.69 | 1 |
| recording | stop_delay max | ms | 119.079 | 119.079 | 119.079 | 1 |
| recording | stop_delay p50 | ms | 1.927 | 1.927 | 1.927 | 1 |
| recording | stop_request max | ms | 132.649 | 132.649 | 132.649 | 1 |
| recording | stop_request p50 | ms | 8.886 | 8.886 | 8.886 | 1 |
| recording | truncated_bytes max | bytes | 132 | 132 | 132 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 643.526 | 643.526 | 643.526 | 1 |
| records_list (after stop) | latency p50 | ms | 176.304 | 176.304 | 176.304 | 1 |
| records_list (after stop) | latency p95 | ms | 256.351 | 256.351 | 256.351 | 1 |
| records_list (after stop) | latency p99 | ms | 643.526 | 643.526 | 643.526 | 1 |
| records_list (before recording) | latency max | ms | 250.581 | 250.581 | 250.581 | 1 |
| records_list (before recording) | latency p50 | ms | 159.031 | 159.031 | 159.031 | 1 |
| records_list (before recording) | latency p95 | ms | 189.862 | 189.862 | 189.862 | 1 |
| records_list (before recording) | latency p99 | ms | 250.581 | 250.581 | 250.581 | 1 |
| records_list (recording) | latency max | ms | 1174.969 | 1174.969 | 1174.969 | 1 |
| records_list (recording) | latency p50 | ms | 158.157 | 158.157 | 158.157 | 1 |
| records_list (recording) | latency p95 | ms | 169.645 | 169.645 | 169.645 | 1 |
| records_list (recording) | latency p99 | ms | 289.844 | 289.844 | 289.844 | 1 |
| schedule_add (after stop) | latency max | ms | 524.202 | 524.202 | 524.202 | 1 |
| schedule_add (after stop) | latency p50 | ms | 16.253 | 16.253 | 16.253 | 1 |
| schedule_add (after stop) | latency p95 | ms | 276.864 | 276.864 | 276.864 | 1 |
| schedule_add (after stop) | latency p99 | ms | 524.202 | 524.202 | 524.202 | 1 |
| schedule_add (before recording) | latency max | ms | 364.611 | 364.611 | 364.611 | 1 |
| schedule_add (before recording) | latency p50 | ms | 15.85 | 15.85 | 15.85 | 1 |
| schedule_add (before recording) | latency p95 | ms | 134.11 | 134.11 | 134.11 | 1 |
| schedule_add (before recording) | latency p99 | ms | 266.232 | 266.232 | 266.232 | 1 |
| schedule_add (recording) | latency max | ms | 1049.882 | 1049.882 | 1049.882 | 1 |
| schedule_add (recording) | latency p50 | ms | 15.603 | 15.603 | 15.603 | 1 |
| schedule_add (recording) | latency p95 | ms | 111.834 | 111.834 | 111.834 | 1 |
| schedule_add (recording) | latency p99 | ms | 395.878 | 395.878 | 395.878 | 1 |
| whole_run | cgroup_peak | bytes | 1165385728 | 1165385728 | 1165385728 | 1 |
| whole_run | cpu_ms | ms | 181140 | 181140 | 181140 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 585932800 | 585932800 | 585932800 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
