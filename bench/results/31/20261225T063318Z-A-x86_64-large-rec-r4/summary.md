# A (x86_64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:33:18+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.326 | 10.326 | 10.326 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.681 | 2.681 | 2.681 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.363 | 5.363 | 5.363 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.326 | 10.326 | 10.326 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.814 | 1.814 | 1.814 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.341 | 1.341 | 1.341 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.567 | 1.567 | 1.567 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.814 | 1.814 | 1.814 | 1 |
| programs_by_service (recording) | latency max | ms | 21.157 | 21.157 | 21.157 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.414 | 1.414 | 1.414 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.024 | 2.024 | 2.024 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.798 | 3.798 | 3.798 | 1 |
| record_by_id (after stop) | latency max | ms | 543.628 | 543.628 | 543.628 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.955 | 6.955 | 6.955 | 1 |
| record_by_id (after stop) | latency p95 | ms | 501.674 | 501.674 | 501.674 | 1 |
| record_by_id (after stop) | latency p99 | ms | 543.628 | 543.628 | 543.628 | 1 |
| record_by_id (before recording) | latency max | ms | 587.387 | 587.387 | 587.387 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.754 | 1.754 | 1.754 | 1 |
| record_by_id (before recording) | latency p95 | ms | 341.687 | 341.687 | 341.687 | 1 |
| record_by_id (before recording) | latency p99 | ms | 587.387 | 587.387 | 587.387 | 1 |
| record_by_id (recording) | latency max | ms | 864.293 | 864.293 | 864.293 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.902 | 1.902 | 1.902 | 1 |
| record_by_id (recording) | latency p95 | ms | 168.39 | 168.39 | 168.39 | 1 |
| record_by_id (recording) | latency p99 | ms | 518.5 | 518.5 | 518.5 | 1 |
| record_delete (recording) | latency max | ms | 571.131 | 571.131 | 571.131 | 1 |
| record_delete (recording) | latency p50 | ms | 11.442 | 11.442 | 11.442 | 1 |
| record_delete (recording) | latency p95 | ms | 501.332 | 501.332 | 501.332 | 1 |
| record_delete (recording) | latency p99 | ms | 571.131 | 571.131 | 571.131 | 1 |
| recording | cgroup_current max | bytes | 853098496 | 853098496 | 853098496 | 1 |
| recording | cgroup_current p50 | bytes | 849502208 | 849502208 | 849502208 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 652745 | 652745 | 652745 | 1 |
| recording | packets p50 | packets | 643507 | 643507 | 643507 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 591.591 | 591.591 | 591.591 | 1 |
| recording | start_delay p50 | ms | 34.614 | 34.614 | 34.614 | 1 |
| recording | start_request max | ms | 585.225 | 585.225 | 585.225 | 1 |
| recording | start_request p50 | ms | 68.793 | 68.793 | 68.793 | 1 |
| recording | stop_delay max | ms | 449.344 | 449.344 | 449.344 | 1 |
| recording | stop_delay p50 | ms | 2.107 | 2.107 | 2.107 | 1 |
| recording | stop_request max | ms | 467.789 | 467.789 | 467.789 | 1 |
| recording | stop_request p50 | ms | 12.482 | 12.482 | 12.482 | 1 |
| recording | truncated_bytes max | bytes | 164 | 164 | 164 | 1 |
| recording | truncated_bytes p50 | bytes | 84 | 84 | 84 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 931.449 | 931.449 | 931.449 | 1 |
| records_list (after stop) | latency p50 | ms | 558.642 | 558.642 | 558.642 | 1 |
| records_list (after stop) | latency p95 | ms | 875.702 | 875.702 | 875.702 | 1 |
| records_list (after stop) | latency p99 | ms | 931.449 | 931.449 | 931.449 | 1 |
| records_list (before recording) | latency max | ms | 572.367 | 572.367 | 572.367 | 1 |
| records_list (before recording) | latency p50 | ms | 547.205 | 547.205 | 547.205 | 1 |
| records_list (before recording) | latency p95 | ms | 559.59 | 559.59 | 559.59 | 1 |
| records_list (before recording) | latency p99 | ms | 572.367 | 572.367 | 572.367 | 1 |
| records_list (recording) | latency max | ms | 874.779 | 874.779 | 874.779 | 1 |
| records_list (recording) | latency p50 | ms | 549.252 | 549.252 | 549.252 | 1 |
| records_list (recording) | latency p95 | ms | 606.879 | 606.879 | 606.879 | 1 |
| records_list (recording) | latency p99 | ms | 761.599 | 761.599 | 761.599 | 1 |
| whole_run | cgroup_peak | bytes | 902467584 | 902467584 | 902467584 | 1 |
| whole_run | cpu_ms | ms | 264040 | 264040 | 264040 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 318636032 | 318636032 | 318636032 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
