# B-delete (aarch64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:53:35+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 127.23 | 127.23 | 127.23 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.245 | 6.245 | 6.245 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.853 | 9.853 | 9.853 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 127.23 | 127.23 | 127.23 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.621 | 4.621 | 4.621 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.196 | 1.196 | 1.196 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.27 | 2.27 | 2.27 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.621 | 4.621 | 4.621 | 1 |
| programs_by_service (recording) | latency max | ms | 5.297 | 5.297 | 5.297 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.466 | 1.466 | 1.466 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.953 | 1.953 | 1.953 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.463 | 3.463 | 3.463 | 1 |
| record_by_id (after stop) | latency max | ms | 71.889 | 71.889 | 71.889 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.132 | 8.132 | 8.132 | 1 |
| record_by_id (after stop) | latency p95 | ms | 13.792 | 13.792 | 13.792 | 1 |
| record_by_id (after stop) | latency p99 | ms | 71.889 | 71.889 | 71.889 | 1 |
| record_by_id (before recording) | latency max | ms | 35.033 | 35.033 | 35.033 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.795 | 2.795 | 2.795 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.772 | 3.772 | 3.772 | 1 |
| record_by_id (before recording) | latency p99 | ms | 35.033 | 35.033 | 35.033 | 1 |
| record_by_id (recording) | latency max | ms | 180.574 | 180.574 | 180.574 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.823 | 2.823 | 2.823 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.928 | 3.928 | 3.928 | 1 |
| record_by_id (recording) | latency p99 | ms | 42.52 | 42.52 | 42.52 | 1 |
| record_delete (recording) | latency max | ms | 191.922 | 191.922 | 191.922 | 1 |
| record_delete (recording) | latency p50 | ms | 13.707 | 13.707 | 13.707 | 1 |
| record_delete (recording) | latency p95 | ms | 74.06 | 74.06 | 74.06 | 1 |
| record_delete (recording) | latency p99 | ms | 191.922 | 191.922 | 191.922 | 1 |
| recording | cgroup_current max | bytes | 1002299392 | 1002299392 | 1002299392 | 1 |
| recording | cgroup_current p50 | bytes | 954265600 | 954265600 | 954265600 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640021 | 640021 | 640021 | 1 |
| recording | packets p50 | packets | 639673 | 639673 | 639673 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 92.694 | 92.694 | 92.694 | 1 |
| recording | start_delay p50 | ms | 27.324 | 27.324 | 27.324 | 1 |
| recording | start_request max | ms | 133.089 | 133.089 | 133.089 | 1 |
| recording | start_request p50 | ms | 11.439 | 11.439 | 11.439 | 1 |
| recording | stop_delay max | ms | 0.534 | 0.534 | 0.534 | 1 |
| recording | stop_delay p50 | ms | -7.557 | -7.557 | -7.557 | 1 |
| recording | stop_request max | ms | 128.722 | 128.722 | 128.722 | 1 |
| recording | stop_request p50 | ms | 0.429 | 0.429 | 0.429 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 38 | 38 | 38 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 154.886 | 154.886 | 154.886 | 1 |
| records_list (after stop) | latency p50 | ms | 109.921 | 109.921 | 109.921 | 1 |
| records_list (after stop) | latency p95 | ms | 137.101 | 137.101 | 137.101 | 1 |
| records_list (after stop) | latency p99 | ms | 154.886 | 154.886 | 154.886 | 1 |
| records_list (before recording) | latency max | ms | 151.516 | 151.516 | 151.516 | 1 |
| records_list (before recording) | latency p50 | ms | 94.257 | 94.257 | 94.257 | 1 |
| records_list (before recording) | latency p95 | ms | 107.418 | 107.418 | 107.418 | 1 |
| records_list (before recording) | latency p99 | ms | 151.516 | 151.516 | 151.516 | 1 |
| records_list (recording) | latency max | ms | 205.983 | 205.983 | 205.983 | 1 |
| records_list (recording) | latency p50 | ms | 95.369 | 95.369 | 95.369 | 1 |
| records_list (recording) | latency p95 | ms | 103.472 | 103.472 | 103.472 | 1 |
| records_list (recording) | latency p99 | ms | 136.3 | 136.3 | 136.3 | 1 |
| whole_run | cgroup_peak | bytes | 1028444160 | 1028444160 | 1028444160 | 1 |
| whole_run | cpu_ms | ms | 133560 | 133560 | 133560 | 1 |
| whole_run | database_file_updates | count | 231 | 231 | 231 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 526290944 | 526290944 | 526290944 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
