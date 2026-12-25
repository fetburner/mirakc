# A-prime (x86_64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T08:22:42+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 8.829 | 8.829 | 8.829 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.238 | 3.238 | 3.238 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 8.501 | 8.501 | 8.501 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 8.829 | 8.829 | 8.829 | 1 |
| programs_by_service (before recording) | latency max | ms | 6.297 | 6.297 | 6.297 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.155 | 1.155 | 1.155 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.127 | 2.127 | 2.127 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 6.297 | 6.297 | 6.297 | 1 |
| programs_by_service (recording) | latency max | ms | 86.636 | 86.636 | 86.636 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.274 | 1.274 | 1.274 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.952 | 1.952 | 1.952 | 1 |
| programs_by_service (recording) | latency p99 | ms | 6.472 | 6.472 | 6.472 | 1 |
| record_by_id (after stop) | latency max | ms | 199.05 | 199.05 | 199.05 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.965 | 6.965 | 6.965 | 1 |
| record_by_id (after stop) | latency p95 | ms | 39.051 | 39.051 | 39.051 | 1 |
| record_by_id (after stop) | latency p99 | ms | 199.05 | 199.05 | 199.05 | 1 |
| record_by_id (before recording) | latency max | ms | 293.179 | 293.179 | 293.179 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.33 | 2.33 | 2.33 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.883 | 3.883 | 3.883 | 1 |
| record_by_id (before recording) | latency p99 | ms | 293.179 | 293.179 | 293.179 | 1 |
| record_by_id (recording) | latency max | ms | 1181.363 | 1181.363 | 1181.363 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.207 | 2.207 | 2.207 | 1 |
| record_by_id (recording) | latency p95 | ms | 22.546 | 22.546 | 22.546 | 1 |
| record_by_id (recording) | latency p99 | ms | 308.593 | 308.593 | 308.593 | 1 |
| record_delete (recording) | latency max | ms | 375.089 | 375.089 | 375.089 | 1 |
| record_delete (recording) | latency p50 | ms | 24.379 | 24.379 | 24.379 | 1 |
| record_delete (recording) | latency p95 | ms | 202.357 | 202.357 | 202.357 | 1 |
| record_delete (recording) | latency p99 | ms | 375.089 | 375.089 | 375.089 | 1 |
| recording | cgroup_current max | bytes | 1285181440 | 1285181440 | 1285181440 | 1 |
| recording | cgroup_current p50 | bytes | 1133740032 | 1133740032 | 1133740032 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644727 | 644727 | 644727 | 1 |
| recording | packets p50 | packets | 638540 | 638540 | 638540 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 343.863 | 343.863 | 343.863 | 1 |
| recording | start_delay p50 | ms | 32.369 | 32.369 | 32.369 | 1 |
| recording | start_request max | ms | 543.575 | 543.575 | 543.575 | 1 |
| recording | start_request p50 | ms | 29.387 | 29.387 | 29.387 | 1 |
| recording | stop_delay max | ms | 22.007 | 22.007 | 22.007 | 1 |
| recording | stop_delay p50 | ms | -3.602 | -3.602 | -3.602 | 1 |
| recording | stop_request max | ms | 32.84 | 32.84 | 32.84 | 1 |
| recording | stop_request p50 | ms | 0.298 | 0.298 | 0.298 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 104 | 104 | 104 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 444.59 | 444.59 | 444.59 | 1 |
| records_list (after stop) | latency p50 | ms | 218.34 | 218.34 | 218.34 | 1 |
| records_list (after stop) | latency p95 | ms | 431.45 | 431.45 | 431.45 | 1 |
| records_list (after stop) | latency p99 | ms | 444.59 | 444.59 | 444.59 | 1 |
| records_list (before recording) | latency max | ms | 429 | 429 | 429 | 1 |
| records_list (before recording) | latency p50 | ms | 201.506 | 201.506 | 201.506 | 1 |
| records_list (before recording) | latency p95 | ms | 243.317 | 243.317 | 243.317 | 1 |
| records_list (before recording) | latency p99 | ms | 429 | 429 | 429 | 1 |
| records_list (recording) | latency max | ms | 661.545 | 661.545 | 661.545 | 1 |
| records_list (recording) | latency p50 | ms | 199.106 | 199.106 | 199.106 | 1 |
| records_list (recording) | latency p95 | ms | 245.936 | 245.936 | 245.936 | 1 |
| records_list (recording) | latency p99 | ms | 361.529 | 361.529 | 361.529 | 1 |
| schedule_add (after stop) | latency max | ms | 1284.289 | 1284.289 | 1284.289 | 1 |
| schedule_add (after stop) | latency p50 | ms | 25.8 | 25.8 | 25.8 | 1 |
| schedule_add (after stop) | latency p95 | ms | 278.88 | 278.88 | 278.88 | 1 |
| schedule_add (after stop) | latency p99 | ms | 1284.289 | 1284.289 | 1284.289 | 1 |
| schedule_add (before recording) | latency max | ms | 475.664 | 475.664 | 475.664 | 1 |
| schedule_add (before recording) | latency p50 | ms | 9.589 | 9.589 | 9.589 | 1 |
| schedule_add (before recording) | latency p95 | ms | 73.035 | 73.035 | 73.035 | 1 |
| schedule_add (before recording) | latency p99 | ms | 432.982 | 432.982 | 432.982 | 1 |
| schedule_add (recording) | latency max | ms | 540.231 | 540.231 | 540.231 | 1 |
| schedule_add (recording) | latency p50 | ms | 5.934 | 5.934 | 5.934 | 1 |
| schedule_add (recording) | latency p95 | ms | 92.005 | 92.005 | 92.005 | 1 |
| schedule_add (recording) | latency p99 | ms | 304.295 | 304.295 | 304.295 | 1 |
| whole_run | cgroup_peak | bytes | 1316159488 | 1316159488 | 1316159488 | 1 |
| whole_run | cpu_ms | ms | 198760 | 198760 | 198760 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 742187008 | 742187008 | 742187008 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
