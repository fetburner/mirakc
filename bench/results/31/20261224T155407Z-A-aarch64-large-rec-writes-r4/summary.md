# A (aarch64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:54:08+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 9.892 | 9.892 | 9.892 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.165 | 6.165 | 6.165 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.354 | 7.354 | 7.354 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 9.892 | 9.892 | 9.892 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.405 | 2.405 | 2.405 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.56 | 1.56 | 1.56 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.197 | 2.197 | 2.197 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.405 | 2.405 | 2.405 | 1 |
| programs_by_service (recording) | latency max | ms | 4.45 | 4.45 | 4.45 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.895 | 1.895 | 1.895 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.656 | 2.656 | 2.656 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.858 | 3.858 | 3.858 | 1 |
| record_by_id (after stop) | latency max | ms | 379.826 | 379.826 | 379.826 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.882 | 10.882 | 10.882 | 1 |
| record_by_id (after stop) | latency p95 | ms | 362.188 | 362.188 | 362.188 | 1 |
| record_by_id (after stop) | latency p99 | ms | 379.826 | 379.826 | 379.826 | 1 |
| record_by_id (before recording) | latency max | ms | 229.779 | 229.779 | 229.779 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.56 | 2.56 | 2.56 | 1 |
| record_by_id (before recording) | latency p95 | ms | 156.055 | 156.055 | 156.055 | 1 |
| record_by_id (before recording) | latency p99 | ms | 229.779 | 229.779 | 229.779 | 1 |
| record_by_id (recording) | latency max | ms | 514.369 | 514.369 | 514.369 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.594 | 2.594 | 2.594 | 1 |
| record_by_id (recording) | latency p95 | ms | 152.531 | 152.531 | 152.531 | 1 |
| record_by_id (recording) | latency p99 | ms | 210.337 | 210.337 | 210.337 | 1 |
| record_delete (recording) | latency max | ms | 435.663 | 435.663 | 435.663 | 1 |
| record_delete (recording) | latency p50 | ms | 14.025 | 14.025 | 14.025 | 1 |
| record_delete (recording) | latency p95 | ms | 394.469 | 394.469 | 394.469 | 1 |
| record_delete (recording) | latency p99 | ms | 435.663 | 435.663 | 435.663 | 1 |
| recording | cgroup_current max | bytes | 841474048 | 841474048 | 841474048 | 1 |
| recording | cgroup_current p50 | bytes | 798576640 | 798576640 | 798576640 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644204 | 644204 | 644204 | 1 |
| recording | packets p50 | packets | 640196 | 640196 | 640196 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 415.334 | 415.334 | 415.334 | 1 |
| recording | start_delay p50 | ms | 26.691 | 26.691 | 26.691 | 1 |
| recording | start_request max | ms | 400.588 | 400.588 | 400.588 | 1 |
| recording | start_request p50 | ms | 20.161 | 20.161 | 20.161 | 1 |
| recording | stop_delay max | ms | 393.21 | 393.21 | 393.21 | 1 |
| recording | stop_delay p50 | ms | -5.804 | -5.804 | -5.804 | 1 |
| recording | stop_request max | ms | 406.486 | 406.486 | 406.486 | 1 |
| recording | stop_request p50 | ms | 5.565 | 5.565 | 5.565 | 1 |
| recording | truncated_bytes max | bytes | 176 | 176 | 176 | 1 |
| recording | truncated_bytes p50 | bytes | 102 | 102 | 102 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 939.26 | 939.26 | 939.26 | 1 |
| records_list (after stop) | latency p50 | ms | 475.252 | 475.252 | 475.252 | 1 |
| records_list (after stop) | latency p95 | ms | 883.926 | 883.926 | 883.926 | 1 |
| records_list (after stop) | latency p99 | ms | 939.26 | 939.26 | 939.26 | 1 |
| records_list (before recording) | latency max | ms | 544.237 | 544.237 | 544.237 | 1 |
| records_list (before recording) | latency p50 | ms | 438.816 | 438.816 | 438.816 | 1 |
| records_list (before recording) | latency p95 | ms | 485.38 | 485.38 | 485.38 | 1 |
| records_list (before recording) | latency p99 | ms | 544.237 | 544.237 | 544.237 | 1 |
| records_list (recording) | latency max | ms | 1021.561 | 1021.561 | 1021.561 | 1 |
| records_list (recording) | latency p50 | ms | 469.627 | 469.627 | 469.627 | 1 |
| records_list (recording) | latency p95 | ms | 558.77 | 558.77 | 558.77 | 1 |
| records_list (recording) | latency p99 | ms | 574.917 | 574.917 | 574.917 | 1 |
| schedule_add (after stop) | latency max | ms | 794.88 | 794.88 | 794.88 | 1 |
| schedule_add (after stop) | latency p50 | ms | 299.375 | 299.375 | 299.375 | 1 |
| schedule_add (after stop) | latency p95 | ms | 738.128 | 738.128 | 738.128 | 1 |
| schedule_add (after stop) | latency p99 | ms | 794.88 | 794.88 | 794.88 | 1 |
| schedule_add (before recording) | latency max | ms | 735.746 | 735.746 | 735.746 | 1 |
| schedule_add (before recording) | latency p50 | ms | 241.009 | 241.009 | 241.009 | 1 |
| schedule_add (before recording) | latency p95 | ms | 294.631 | 294.631 | 294.631 | 1 |
| schedule_add (before recording) | latency p99 | ms | 735.746 | 735.746 | 735.746 | 1 |
| schedule_add (recording) | latency max | ms | 956.329 | 956.329 | 956.329 | 1 |
| schedule_add (recording) | latency p50 | ms | 271.805 | 271.805 | 271.805 | 1 |
| schedule_add (recording) | latency p95 | ms | 339.273 | 339.273 | 339.273 | 1 |
| schedule_add (recording) | latency p99 | ms | 602.722 | 602.722 | 602.722 | 1 |
| whole_run | cgroup_peak | bytes | 894357504 | 894357504 | 894357504 | 1 |
| whole_run | cpu_ms | ms | 273450 | 273450 | 273450 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 305487872 | 305487872 | 305487872 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
