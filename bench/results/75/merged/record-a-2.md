# fix (x86_64)

- binary: mirakc 4.0.0-dev.0 ace11693998b80abea3b64f2847d46e6c13030bc
- started at: 2026-12-26T11:54:02+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 7.273 | 7.273 | 7.273 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.288 | 3.288 | 3.288 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 6.809 | 6.809 | 6.809 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 7.273 | 7.273 | 7.273 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.065 | 3.065 | 3.065 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.5 | 1.5 | 1.5 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.146 | 2.146 | 2.146 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.782 | 2.782 | 2.782 | 1 |
| programs_by_service (recording) | latency max | ms | 10.539 | 10.539 | 10.539 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.632 | 1.632 | 1.632 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.306 | 2.306 | 2.306 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.772 | 2.772 | 2.772 | 1 |
| record_by_id (after stop) | latency max | ms | 11.202 | 11.202 | 11.202 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.042 | 3.042 | 3.042 | 1 |
| record_by_id (after stop) | latency p95 | ms | 3.99 | 3.99 | 3.99 | 1 |
| record_by_id (after stop) | latency p99 | ms | 11.202 | 11.202 | 11.202 | 1 |
| record_by_id (before recording) | latency max | ms | 4.938 | 4.938 | 4.938 | 1 |
| record_by_id (before recording) | latency p50 | ms | 0.751 | 0.751 | 0.751 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.097 | 1.097 | 1.097 | 1 |
| record_by_id (before recording) | latency p99 | ms | 1.36 | 1.36 | 1.36 | 1 |
| record_by_id (recording) | latency max | ms | 6.736 | 6.736 | 6.736 | 1 |
| record_by_id (recording) | latency p50 | ms | 0.682 | 0.682 | 0.682 | 1 |
| record_by_id (recording) | latency p95 | ms | 1.023 | 1.023 | 1.023 | 1 |
| record_by_id (recording) | latency p99 | ms | 1.48 | 1.48 | 1.48 | 1 |
| record_delete (recording) | latency max | ms | 19.342 | 19.342 | 19.342 | 1 |
| record_delete (recording) | latency p50 | ms | 1.76 | 1.76 | 1.76 | 1 |
| record_delete (recording) | latency p95 | ms | 19.208 | 19.208 | 19.208 | 1 |
| record_delete (recording) | latency p99 | ms | 19.342 | 19.342 | 19.342 | 1 |
| recording | cgroup_current max | bytes | 524218368 | 524218368 | 524218368 | 1 |
| recording | cgroup_current p50 | bytes | 522866688 | 522866688 | 522866688 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 425635 | 425635 | 425635 | 1 |
| recording | packets p50 | packets | 425461 | 425461 | 425461 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 44.908 | 44.908 | 44.908 | 1 |
| recording | start_delay p50 | ms | 27.532 | 27.532 | 27.532 | 1 |
| recording | start_request max | ms | 21.21 | 21.21 | 21.21 | 1 |
| recording | start_request p50 | ms | 6.634 | 6.634 | 6.634 | 1 |
| recording | stop_delay max | ms | 0.031 | 0.031 | 0.031 | 1 |
| recording | stop_delay p50 | ms | -2.67 | -2.67 | -2.67 | 1 |
| recording | stop_request max | ms | 2.727 | 2.727 | 2.727 | 1 |
| recording | stop_request p50 | ms | 0.37 | 0.37 | 0.37 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 48 | 48 | 48 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 10.038 | 10.038 | 10.038 | 1 |
| records_list (after stop) | latency p50 | ms | 3.407 | 3.407 | 3.407 | 1 |
| records_list (after stop) | latency p95 | ms | 6.818 | 6.818 | 6.818 | 1 |
| records_list (after stop) | latency p99 | ms | 10.038 | 10.038 | 10.038 | 1 |
| records_list (before recording) | latency max | ms | 4.738 | 4.738 | 4.738 | 1 |
| records_list (before recording) | latency p50 | ms | 2.685 | 2.685 | 2.685 | 1 |
| records_list (before recording) | latency p95 | ms | 3.516 | 3.516 | 3.516 | 1 |
| records_list (before recording) | latency p99 | ms | 4.623 | 4.623 | 4.623 | 1 |
| records_list (recording) | latency max | ms | 11.761 | 11.761 | 11.761 | 1 |
| records_list (recording) | latency p50 | ms | 2.412 | 2.412 | 2.412 | 1 |
| records_list (recording) | latency p95 | ms | 3.144 | 3.144 | 3.144 | 1 |
| records_list (recording) | latency p99 | ms | 4.164 | 4.164 | 4.164 | 1 |
| whole_run | cgroup_peak | bytes | 549019648 | 549019648 | 549019648 | 1 |
| whole_run | cpu_ms | ms | 18790 | 18790 | 18790 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 16 | 16 | 16 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 206041088 | 206041088 | 206041088 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
