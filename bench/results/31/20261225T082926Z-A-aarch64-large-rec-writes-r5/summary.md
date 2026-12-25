# A (aarch64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T08:29:26+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 70.408 | 70.408 | 70.408 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.389 | 6.389 | 6.389 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 14.063 | 14.063 | 14.063 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 70.408 | 70.408 | 70.408 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.269 | 3.269 | 3.269 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.741 | 1.741 | 1.741 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.814 | 2.814 | 2.814 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.269 | 3.269 | 3.269 | 1 |
| programs_by_service (recording) | latency max | ms | 130.822 | 130.822 | 130.822 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.402 | 2.402 | 2.402 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.303 | 3.303 | 3.303 | 1 |
| programs_by_service (recording) | latency p99 | ms | 16.547 | 16.547 | 16.547 | 1 |
| record_by_id (after stop) | latency max | ms | 432.246 | 432.246 | 432.246 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.468 | 8.468 | 8.468 | 1 |
| record_by_id (after stop) | latency p95 | ms | 387.574 | 387.574 | 387.574 | 1 |
| record_by_id (after stop) | latency p99 | ms | 432.246 | 432.246 | 432.246 | 1 |
| record_by_id (before recording) | latency max | ms | 55.503 | 55.503 | 55.503 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.843 | 2.843 | 2.843 | 1 |
| record_by_id (before recording) | latency p95 | ms | 21.928 | 21.928 | 21.928 | 1 |
| record_by_id (before recording) | latency p99 | ms | 55.503 | 55.503 | 55.503 | 1 |
| record_by_id (recording) | latency max | ms | 283.584 | 283.584 | 283.584 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.862 | 2.862 | 2.862 | 1 |
| record_by_id (recording) | latency p95 | ms | 166.672 | 166.672 | 166.672 | 1 |
| record_by_id (recording) | latency p99 | ms | 205.913 | 205.913 | 205.913 | 1 |
| record_delete (recording) | latency max | ms | 638.328 | 638.328 | 638.328 | 1 |
| record_delete (recording) | latency p50 | ms | 17.969 | 17.969 | 17.969 | 1 |
| record_delete (recording) | latency p95 | ms | 460.5 | 460.5 | 460.5 | 1 |
| record_delete (recording) | latency p99 | ms | 638.328 | 638.328 | 638.328 | 1 |
| recording | cgroup_current max | bytes | 837865472 | 837865472 | 837865472 | 1 |
| recording | cgroup_current p50 | bytes | 805355520 | 805355520 | 805355520 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 648039 | 648039 | 648039 | 1 |
| recording | packets p50 | packets | 640283 | 640283 | 640283 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 482.862 | 482.862 | 482.862 | 1 |
| recording | start_delay p50 | ms | 29.18 | 29.18 | 29.18 | 1 |
| recording | start_request max | ms | 468.914 | 468.914 | 468.914 | 1 |
| recording | start_request p50 | ms | 22.482 | 22.482 | 22.482 | 1 |
| recording | stop_delay max | ms | 711.772 | 711.772 | 711.772 | 1 |
| recording | stop_delay p50 | ms | -4.339 | -4.339 | -4.339 | 1 |
| recording | stop_request max | ms | 719.872 | 719.872 | 719.872 | 1 |
| recording | stop_request p50 | ms | 6.549 | 6.549 | 6.549 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 116 | 116 | 116 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 966.054 | 966.054 | 966.054 | 1 |
| records_list (after stop) | latency p50 | ms | 509.96 | 509.96 | 509.96 | 1 |
| records_list (after stop) | latency p95 | ms | 890.018 | 890.018 | 890.018 | 1 |
| records_list (after stop) | latency p99 | ms | 966.054 | 966.054 | 966.054 | 1 |
| records_list (before recording) | latency max | ms | 543.619 | 543.619 | 543.619 | 1 |
| records_list (before recording) | latency p50 | ms | 461.157 | 461.157 | 461.157 | 1 |
| records_list (before recording) | latency p95 | ms | 517.301 | 517.301 | 517.301 | 1 |
| records_list (before recording) | latency p99 | ms | 543.619 | 543.619 | 543.619 | 1 |
| records_list (recording) | latency max | ms | 915.406 | 915.406 | 915.406 | 1 |
| records_list (recording) | latency p50 | ms | 504.91 | 504.91 | 504.91 | 1 |
| records_list (recording) | latency p95 | ms | 632.273 | 632.273 | 632.273 | 1 |
| records_list (recording) | latency p99 | ms | 657.859 | 657.859 | 657.859 | 1 |
| schedule_add (after stop) | latency max | ms | 1006.328 | 1006.328 | 1006.328 | 1 |
| schedule_add (after stop) | latency p50 | ms | 333.046 | 333.046 | 333.046 | 1 |
| schedule_add (after stop) | latency p95 | ms | 719.516 | 719.516 | 719.516 | 1 |
| schedule_add (after stop) | latency p99 | ms | 1006.328 | 1006.328 | 1006.328 | 1 |
| schedule_add (before recording) | latency max | ms | 554.684 | 554.684 | 554.684 | 1 |
| schedule_add (before recording) | latency p50 | ms | 261.3 | 261.3 | 261.3 | 1 |
| schedule_add (before recording) | latency p95 | ms | 330.792 | 330.792 | 330.792 | 1 |
| schedule_add (before recording) | latency p99 | ms | 554.684 | 554.684 | 554.684 | 1 |
| schedule_add (recording) | latency max | ms | 951.148 | 951.148 | 951.148 | 1 |
| schedule_add (recording) | latency p50 | ms | 307.295 | 307.295 | 307.295 | 1 |
| schedule_add (recording) | latency p95 | ms | 375.02 | 375.02 | 375.02 | 1 |
| schedule_add (recording) | latency p99 | ms | 650.525 | 650.525 | 650.525 | 1 |
| whole_run | cgroup_peak | bytes | 866492416 | 866492416 | 866492416 | 1 |
| whole_run | cpu_ms | ms | 285420 | 285420 | 285420 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 305606656 | 305606656 | 305606656 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
