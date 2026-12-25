# A (x86_64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T07:48:21+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 203.895 | 203.895 | 203.895 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.869 | 2.869 | 2.869 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 18.813 | 18.813 | 18.813 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 203.895 | 203.895 | 203.895 | 1 |
| programs_by_service (before recording) | latency max | ms | 27.811 | 27.811 | 27.811 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.351 | 1.351 | 1.351 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.056 | 2.056 | 2.056 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 27.811 | 27.811 | 27.811 | 1 |
| programs_by_service (recording) | latency max | ms | 94.885 | 94.885 | 94.885 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.449 | 1.449 | 1.449 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.129 | 2.129 | 2.129 | 1 |
| programs_by_service (recording) | latency p99 | ms | 10.213 | 10.213 | 10.213 | 1 |
| record_by_id (after stop) | latency max | ms | 363.195 | 363.195 | 363.195 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.234 | 6.234 | 6.234 | 1 |
| record_by_id (after stop) | latency p95 | ms | 349.342 | 349.342 | 349.342 | 1 |
| record_by_id (after stop) | latency p99 | ms | 363.195 | 363.195 | 363.195 | 1 |
| record_by_id (before recording) | latency max | ms | 419.105 | 419.105 | 419.105 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.716 | 1.716 | 1.716 | 1 |
| record_by_id (before recording) | latency p95 | ms | 342.43 | 342.43 | 342.43 | 1 |
| record_by_id (before recording) | latency p99 | ms | 419.105 | 419.105 | 419.105 | 1 |
| record_by_id (recording) | latency max | ms | 512.634 | 512.634 | 512.634 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.871 | 1.871 | 1.871 | 1 |
| record_by_id (recording) | latency p95 | ms | 186.163 | 186.163 | 186.163 | 1 |
| record_by_id (recording) | latency p99 | ms | 490.699 | 490.699 | 490.699 | 1 |
| record_delete (recording) | latency max | ms | 519.407 | 519.407 | 519.407 | 1 |
| record_delete (recording) | latency p50 | ms | 18.733 | 18.733 | 18.733 | 1 |
| record_delete (recording) | latency p95 | ms | 510.844 | 510.844 | 510.844 | 1 |
| record_delete (recording) | latency p99 | ms | 519.407 | 519.407 | 519.407 | 1 |
| recording | cgroup_current max | bytes | 835321856 | 835321856 | 835321856 | 1 |
| recording | cgroup_current p50 | bytes | 832180224 | 832180224 | 832180224 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644204 | 644204 | 644204 | 1 |
| recording | packets p50 | packets | 640718 | 640718 | 640718 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 524.384 | 524.384 | 524.384 | 1 |
| recording | start_delay p50 | ms | 23.971 | 23.971 | 23.971 | 1 |
| recording | start_request max | ms | 547.684 | 547.684 | 547.684 | 1 |
| recording | start_request p50 | ms | 13.275 | 13.275 | 13.275 | 1 |
| recording | stop_delay max | ms | 249.01 | 249.01 | 249.01 | 1 |
| recording | stop_delay p50 | ms | 4.539 | 4.539 | 4.539 | 1 |
| recording | stop_request max | ms | 256.631 | 256.631 | 256.631 | 1 |
| recording | stop_request p50 | ms | 10.601 | 10.601 | 10.601 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 984.78 | 984.78 | 984.78 | 1 |
| records_list (after stop) | latency p50 | ms | 559.444 | 559.444 | 559.444 | 1 |
| records_list (after stop) | latency p95 | ms | 876.853 | 876.853 | 876.853 | 1 |
| records_list (after stop) | latency p99 | ms | 984.78 | 984.78 | 984.78 | 1 |
| records_list (before recording) | latency max | ms | 640.702 | 640.702 | 640.702 | 1 |
| records_list (before recording) | latency p50 | ms | 539.59 | 539.59 | 539.59 | 1 |
| records_list (before recording) | latency p95 | ms | 561.162 | 561.162 | 561.162 | 1 |
| records_list (before recording) | latency p99 | ms | 640.702 | 640.702 | 640.702 | 1 |
| records_list (recording) | latency max | ms | 1053.955 | 1053.955 | 1053.955 | 1 |
| records_list (recording) | latency p50 | ms | 548.016 | 548.016 | 548.016 | 1 |
| records_list (recording) | latency p95 | ms | 598.018 | 598.018 | 598.018 | 1 |
| records_list (recording) | latency p99 | ms | 734.285 | 734.285 | 734.285 | 1 |
| schedule_add (after stop) | latency max | ms | 829.316 | 829.316 | 829.316 | 1 |
| schedule_add (after stop) | latency p50 | ms | 328.217 | 328.217 | 328.217 | 1 |
| schedule_add (after stop) | latency p95 | ms | 680.687 | 680.687 | 680.687 | 1 |
| schedule_add (after stop) | latency p99 | ms | 829.316 | 829.316 | 829.316 | 1 |
| schedule_add (before recording) | latency max | ms | 734.55 | 734.55 | 734.55 | 1 |
| schedule_add (before recording) | latency p50 | ms | 302.017 | 302.017 | 302.017 | 1 |
| schedule_add (before recording) | latency p95 | ms | 470.034 | 470.034 | 470.034 | 1 |
| schedule_add (before recording) | latency p99 | ms | 734.55 | 734.55 | 734.55 | 1 |
| schedule_add (recording) | latency max | ms | 797.79 | 797.79 | 797.79 | 1 |
| schedule_add (recording) | latency p50 | ms | 310.068 | 310.068 | 310.068 | 1 |
| schedule_add (recording) | latency p95 | ms | 427.263 | 427.263 | 427.263 | 1 |
| schedule_add (recording) | latency p99 | ms | 649.52 | 649.52 | 649.52 | 1 |
| whole_run | cgroup_peak | bytes | 888356864 | 888356864 | 888356864 | 1 |
| whole_run | cpu_ms | ms | 269520 | 269520 | 269520 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 310837248 | 310837248 | 310837248 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
