# B-wal (x86_64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:40:52+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 7.974 | 7.974 | 7.974 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.752 | 2.752 | 2.752 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.571 | 5.571 | 5.571 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 7.974 | 7.974 | 7.974 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.825 | 1.825 | 1.825 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.067 | 1.067 | 1.067 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.571 | 1.571 | 1.571 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.757 | 1.757 | 1.757 | 1 |
| programs_by_service (recording) | latency max | ms | 2.635 | 2.635 | 2.635 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.292 | 1.292 | 1.292 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.771 | 1.771 | 1.771 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.194 | 2.194 | 2.194 | 1 |
| record_by_id (after stop) | latency max | ms | 72.896 | 72.896 | 72.896 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.38 | 5.38 | 5.38 | 1 |
| record_by_id (after stop) | latency p95 | ms | 9.496 | 9.496 | 9.496 | 1 |
| record_by_id (after stop) | latency p99 | ms | 72.896 | 72.896 | 72.896 | 1 |
| record_by_id (before recording) | latency max | ms | 89.283 | 89.283 | 89.283 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.75 | 1.75 | 1.75 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.088 | 4.088 | 4.088 | 1 |
| record_by_id (before recording) | latency p99 | ms | 80.193 | 80.193 | 80.193 | 1 |
| record_by_id (recording) | latency max | ms | 631.773 | 631.773 | 631.773 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.059 | 2.059 | 2.059 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.066 | 3.066 | 3.066 | 1 |
| record_by_id (recording) | latency p99 | ms | 58.858 | 58.858 | 58.858 | 1 |
| record_delete (recording) | latency max | ms | 148.893 | 148.893 | 148.893 | 1 |
| record_delete (recording) | latency p50 | ms | 6.963 | 6.963 | 6.963 | 1 |
| record_delete (recording) | latency p95 | ms | 50.686 | 50.686 | 50.686 | 1 |
| record_delete (recording) | latency p99 | ms | 148.893 | 148.893 | 148.893 | 1 |
| recording | cgroup_current max | bytes | 863072256 | 863072256 | 863072256 | 1 |
| recording | cgroup_current p50 | bytes | 841478144 | 841478144 | 841478144 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 134.939 | 134.939 | 134.939 | 1 |
| recording | start_delay p50 | ms | 33.465 | 33.465 | 33.465 | 1 |
| recording | start_request max | ms | 119.695 | 119.695 | 119.695 | 1 |
| recording | start_request p50 | ms | 10.638 | 10.638 | 10.638 | 1 |
| recording | stop_delay max | ms | 7.956 | 7.956 | 7.956 | 1 |
| recording | stop_delay p50 | ms | -8.825 | -8.825 | -8.825 | 1 |
| recording | stop_request max | ms | 11.268 | 11.268 | 11.268 | 1 |
| recording | stop_request p50 | ms | 0.788 | 0.788 | 0.788 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 104 | 104 | 104 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 210.364 | 210.364 | 210.364 | 1 |
| records_list (after stop) | latency p50 | ms | 105.238 | 105.238 | 105.238 | 1 |
| records_list (after stop) | latency p95 | ms | 188.947 | 188.947 | 188.947 | 1 |
| records_list (after stop) | latency p99 | ms | 210.364 | 210.364 | 210.364 | 1 |
| records_list (before recording) | latency max | ms | 119.748 | 119.748 | 119.748 | 1 |
| records_list (before recording) | latency p50 | ms | 83.781 | 83.781 | 83.781 | 1 |
| records_list (before recording) | latency p95 | ms | 90.863 | 90.863 | 90.863 | 1 |
| records_list (before recording) | latency p99 | ms | 114.764 | 114.764 | 114.764 | 1 |
| records_list (recording) | latency max | ms | 214.531 | 214.531 | 214.531 | 1 |
| records_list (recording) | latency p50 | ms | 87.067 | 87.067 | 87.067 | 1 |
| records_list (recording) | latency p95 | ms | 93.203 | 93.203 | 93.203 | 1 |
| records_list (recording) | latency p99 | ms | 130.365 | 130.365 | 130.365 | 1 |
| whole_run | cgroup_peak | bytes | 896741376 | 896741376 | 896741376 | 1 |
| whole_run | cpu_ms | ms | 126660 | 126660 | 126660 | 1 |
| whole_run | database_file_updates | count | 8 | 8 | 8 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 338468864 | 338468864 | 338468864 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
