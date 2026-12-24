# A (aarch64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T14:39:47+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 12.769 | 12.769 | 12.769 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.249 | 4.249 | 4.249 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.866 | 10.866 | 10.866 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 12.769 | 12.769 | 12.769 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.66 | 2.66 | 2.66 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.538 | 1.538 | 1.538 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.519 | 2.519 | 2.519 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.66 | 2.66 | 2.66 | 1 |
| programs_by_service (recording) | latency max | ms | 23.227 | 23.227 | 23.227 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.206 | 2.206 | 2.206 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.812 | 2.812 | 2.812 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.152 | 4.152 | 4.152 | 1 |
| record_by_id (after stop) | latency max | ms | 685.058 | 685.058 | 685.058 | 1 |
| record_by_id (after stop) | latency p50 | ms | 11.027 | 11.027 | 11.027 | 1 |
| record_by_id (after stop) | latency p95 | ms | 449.267 | 449.267 | 449.267 | 1 |
| record_by_id (after stop) | latency p99 | ms | 685.058 | 685.058 | 685.058 | 1 |
| record_by_id (before recording) | latency max | ms | 458.75 | 458.75 | 458.75 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.683 | 2.683 | 2.683 | 1 |
| record_by_id (before recording) | latency p95 | ms | 174.841 | 174.841 | 174.841 | 1 |
| record_by_id (before recording) | latency p99 | ms | 458.75 | 458.75 | 458.75 | 1 |
| record_by_id (recording) | latency max | ms | 461.199 | 461.199 | 461.199 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.689 | 2.689 | 2.689 | 1 |
| record_by_id (recording) | latency p95 | ms | 358.012 | 358.012 | 358.012 | 1 |
| record_by_id (recording) | latency p99 | ms | 406.283 | 406.283 | 406.283 | 1 |
| record_delete (recording) | latency max | ms | 681.027 | 681.027 | 681.027 | 1 |
| record_delete (recording) | latency p50 | ms | 15.929 | 15.929 | 15.929 | 1 |
| record_delete (recording) | latency p95 | ms | 497.008 | 497.008 | 497.008 | 1 |
| record_delete (recording) | latency p99 | ms | 681.027 | 681.027 | 681.027 | 1 |
| recording | cgroup_current max | bytes | 826695680 | 826695680 | 826695680 | 1 |
| recording | cgroup_current p50 | bytes | 820768768 | 820768768 | 820768768 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 646296 | 646296 | 646296 | 1 |
| recording | packets p50 | packets | 642636 | 642636 | 642636 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 703.748 | 703.748 | 703.748 | 1 |
| recording | start_delay p50 | ms | 27.007 | 27.007 | 27.007 | 1 |
| recording | start_request max | ms | 690.993 | 690.993 | 690.993 | 1 |
| recording | start_request p50 | ms | 22.075 | 22.075 | 22.075 | 1 |
| recording | stop_delay max | ms | 462.804 | 462.804 | 462.804 | 1 |
| recording | stop_delay p50 | ms | 3.423 | 3.423 | 3.423 | 1 |
| recording | stop_request max | ms | 469.671 | 469.671 | 469.671 | 1 |
| recording | stop_request p50 | ms | 15.327 | 15.327 | 15.327 | 1 |
| recording | truncated_bytes max | bytes | 180 | 180 | 180 | 1 |
| recording | truncated_bytes p50 | bytes | 98 | 98 | 98 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1009.296 | 1009.296 | 1009.296 | 1 |
| records_list (after stop) | latency p50 | ms | 561.931 | 561.931 | 561.931 | 1 |
| records_list (after stop) | latency p95 | ms | 736.705 | 736.705 | 736.705 | 1 |
| records_list (after stop) | latency p99 | ms | 1009.296 | 1009.296 | 1009.296 | 1 |
| records_list (before recording) | latency max | ms | 811.957 | 811.957 | 811.957 | 1 |
| records_list (before recording) | latency p50 | ms | 507.356 | 507.356 | 507.356 | 1 |
| records_list (before recording) | latency p95 | ms | 748.37 | 748.37 | 748.37 | 1 |
| records_list (before recording) | latency p99 | ms | 811.957 | 811.957 | 811.957 | 1 |
| records_list (recording) | latency max | ms | 699.914 | 699.914 | 699.914 | 1 |
| records_list (recording) | latency p50 | ms | 556.716 | 556.716 | 556.716 | 1 |
| records_list (recording) | latency p95 | ms | 662.994 | 662.994 | 662.994 | 1 |
| records_list (recording) | latency p99 | ms | 673.33 | 673.33 | 673.33 | 1 |
| whole_run | cgroup_peak | bytes | 910839808 | 910839808 | 910839808 | 1 |
| whole_run | cpu_ms | ms | 285950 | 285950 | 285950 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 321646592 | 321646592 | 321646592 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
