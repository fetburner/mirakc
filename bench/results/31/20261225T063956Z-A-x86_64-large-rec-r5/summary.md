# A (x86_64-large-rec-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:39:57+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 7.821 | 7.821 | 7.821 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.108 | 4.108 | 4.108 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.468 | 7.468 | 7.468 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 7.821 | 7.821 | 7.821 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.438 | 2.438 | 2.438 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.695 | 1.695 | 1.695 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.295 | 2.295 | 2.295 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.438 | 2.438 | 2.438 | 1 |
| programs_by_service (recording) | latency max | ms | 157.152 | 157.152 | 157.152 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.835 | 1.835 | 1.835 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.946 | 2.946 | 2.946 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.148 | 4.148 | 4.148 | 1 |
| record_by_id (after stop) | latency max | ms | 422.563 | 422.563 | 422.563 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.791 | 7.791 | 7.791 | 1 |
| record_by_id (after stop) | latency p95 | ms | 301.061 | 301.061 | 301.061 | 1 |
| record_by_id (after stop) | latency p99 | ms | 422.563 | 422.563 | 422.563 | 1 |
| record_by_id (before recording) | latency max | ms | 545.41 | 545.41 | 545.41 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.386 | 2.386 | 2.386 | 1 |
| record_by_id (before recording) | latency p95 | ms | 537.285 | 537.285 | 537.285 | 1 |
| record_by_id (before recording) | latency p99 | ms | 545.41 | 545.41 | 545.41 | 1 |
| record_by_id (recording) | latency max | ms | 765.425 | 765.425 | 765.425 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.702 | 2.702 | 2.702 | 1 |
| record_by_id (recording) | latency p95 | ms | 263.675 | 263.675 | 263.675 | 1 |
| record_by_id (recording) | latency p99 | ms | 587.163 | 587.163 | 587.163 | 1 |
| record_delete (recording) | latency max | ms | 891.372 | 891.372 | 891.372 | 1 |
| record_delete (recording) | latency p50 | ms | 16.767 | 16.767 | 16.767 | 1 |
| record_delete (recording) | latency p95 | ms | 525.213 | 525.213 | 525.213 | 1 |
| record_delete (recording) | latency p99 | ms | 891.372 | 891.372 | 891.372 | 1 |
| recording | cgroup_current max | bytes | 857128960 | 857128960 | 857128960 | 1 |
| recording | cgroup_current p50 | bytes | 839589888 | 839589888 | 839589888 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 650828 | 650828 | 650828 | 1 |
| recording | packets p50 | packets | 641938.5 | 641938.5 | 641938.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 919.078 | 919.078 | 919.078 | 1 |
| recording | start_delay p50 | ms | 37.566 | 37.566 | 37.566 | 1 |
| recording | start_request max | ms | 904.805 | 904.805 | 904.805 | 1 |
| recording | start_request p50 | ms | 131.019 | 131.019 | 131.019 | 1 |
| recording | stop_delay max | ms | 522.115 | 522.115 | 522.115 | 1 |
| recording | stop_delay p50 | ms | -0.706 | -0.706 | -0.706 | 1 |
| recording | stop_request max | ms | 526.414 | 526.414 | 526.414 | 1 |
| recording | stop_request p50 | ms | 13.092 | 13.092 | 13.092 | 1 |
| recording | truncated_bytes max | bytes | 180 | 180 | 180 | 1 |
| recording | truncated_bytes p50 | bytes | 70 | 70 | 70 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1056.886 | 1056.886 | 1056.886 | 1 |
| records_list (after stop) | latency p50 | ms | 598.694 | 598.694 | 598.694 | 1 |
| records_list (after stop) | latency p95 | ms | 968.239 | 968.239 | 968.239 | 1 |
| records_list (after stop) | latency p99 | ms | 1056.886 | 1056.886 | 1056.886 | 1 |
| records_list (before recording) | latency max | ms | 656.714 | 656.714 | 656.714 | 1 |
| records_list (before recording) | latency p50 | ms | 560.701 | 560.701 | 560.701 | 1 |
| records_list (before recording) | latency p95 | ms | 637.642 | 637.642 | 637.642 | 1 |
| records_list (before recording) | latency p99 | ms | 656.714 | 656.714 | 656.714 | 1 |
| records_list (recording) | latency max | ms | 927.979 | 927.979 | 927.979 | 1 |
| records_list (recording) | latency p50 | ms | 581.538 | 581.538 | 581.538 | 1 |
| records_list (recording) | latency p95 | ms | 661.627 | 661.627 | 661.627 | 1 |
| records_list (recording) | latency p99 | ms | 821.865 | 821.865 | 821.865 | 1 |
| whole_run | cgroup_peak | bytes | 902664192 | 902664192 | 902664192 | 1 |
| whole_run | cpu_ms | ms | 277660 | 277660 | 277660 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 319184896 | 319184896 | 319184896 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
