# A-prime (aarch64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T21:28:13+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 16.281 | 16.281 | 16.281 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.216 | 6.216 | 6.216 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 12.806 | 12.806 | 12.806 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 16.281 | 16.281 | 16.281 | 1 |
| programs_by_service (before recording) | latency max | ms | 9.65 | 9.65 | 9.65 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.412 | 1.412 | 1.412 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.615 | 2.615 | 2.615 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 9.65 | 9.65 | 9.65 | 1 |
| programs_by_service (recording) | latency max | ms | 14.268 | 14.268 | 14.268 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.698 | 1.698 | 1.698 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.344 | 3.344 | 3.344 | 1 |
| programs_by_service (recording) | latency p99 | ms | 10.129 | 10.129 | 10.129 | 1 |
| record_by_id (after stop) | latency max | ms | 475.364 | 475.364 | 475.364 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.189 | 8.189 | 8.189 | 1 |
| record_by_id (after stop) | latency p95 | ms | 427.046 | 427.046 | 427.046 | 1 |
| record_by_id (after stop) | latency p99 | ms | 475.364 | 475.364 | 475.364 | 1 |
| record_by_id (before recording) | latency max | ms | 322.546 | 322.546 | 322.546 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.73 | 2.73 | 2.73 | 1 |
| record_by_id (before recording) | latency p95 | ms | 66.974 | 66.974 | 66.974 | 1 |
| record_by_id (before recording) | latency p99 | ms | 322.546 | 322.546 | 322.546 | 1 |
| record_by_id (recording) | latency max | ms | 603.049 | 603.049 | 603.049 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.765 | 2.765 | 2.765 | 1 |
| record_by_id (recording) | latency p95 | ms | 51.461 | 51.461 | 51.461 | 1 |
| record_by_id (recording) | latency p99 | ms | 418.541 | 418.541 | 418.541 | 1 |
| record_delete (recording) | latency max | ms | 385.835 | 385.835 | 385.835 | 1 |
| record_delete (recording) | latency p50 | ms | 16.172 | 16.172 | 16.172 | 1 |
| record_delete (recording) | latency p95 | ms | 159.016 | 159.016 | 159.016 | 1 |
| record_delete (recording) | latency p99 | ms | 385.835 | 385.835 | 385.835 | 1 |
| recording | cgroup_current max | bytes | 1142984704 | 1142984704 | 1142984704 | 1 |
| recording | cgroup_current p50 | bytes | 1100128256 | 1100128256 | 1100128256 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 646470 | 646470 | 646470 | 1 |
| recording | packets p50 | packets | 640283 | 640283 | 640283 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 388.942 | 388.942 | 388.942 | 1 |
| recording | start_delay p50 | ms | 33.935 | 33.935 | 33.935 | 1 |
| recording | start_request max | ms | 473.277 | 473.277 | 473.277 | 1 |
| recording | start_request p50 | ms | 34.446 | 34.446 | 34.446 | 1 |
| recording | stop_delay max | ms | 60.225 | 60.225 | 60.225 | 1 |
| recording | stop_delay p50 | ms | -4.19 | -4.19 | -4.19 | 1 |
| recording | stop_request max | ms | 134.395 | 134.395 | 134.395 | 1 |
| recording | stop_request p50 | ms | 12.501 | 12.501 | 12.501 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 104 | 104 | 104 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 706.202 | 706.202 | 706.202 | 1 |
| records_list (after stop) | latency p50 | ms | 180.796 | 180.796 | 180.796 | 1 |
| records_list (after stop) | latency p95 | ms | 292.726 | 292.726 | 292.726 | 1 |
| records_list (after stop) | latency p99 | ms | 706.202 | 706.202 | 706.202 | 1 |
| records_list (before recording) | latency max | ms | 261.228 | 261.228 | 261.228 | 1 |
| records_list (before recording) | latency p50 | ms | 158.616 | 158.616 | 158.616 | 1 |
| records_list (before recording) | latency p95 | ms | 176.013 | 176.013 | 176.013 | 1 |
| records_list (before recording) | latency p99 | ms | 261.228 | 261.228 | 261.228 | 1 |
| records_list (recording) | latency max | ms | 656.097 | 656.097 | 656.097 | 1 |
| records_list (recording) | latency p50 | ms | 160.424 | 160.424 | 160.424 | 1 |
| records_list (recording) | latency p95 | ms | 180.043 | 180.043 | 180.043 | 1 |
| records_list (recording) | latency p99 | ms | 370.81 | 370.81 | 370.81 | 1 |
| schedule_add (after stop) | latency max | ms | 606.537 | 606.537 | 606.537 | 1 |
| schedule_add (after stop) | latency p50 | ms | 22.665 | 22.665 | 22.665 | 1 |
| schedule_add (after stop) | latency p95 | ms | 402.32 | 402.32 | 402.32 | 1 |
| schedule_add (after stop) | latency p99 | ms | 606.537 | 606.537 | 606.537 | 1 |
| schedule_add (before recording) | latency max | ms | 463.156 | 463.156 | 463.156 | 1 |
| schedule_add (before recording) | latency p50 | ms | 13.869 | 13.869 | 13.869 | 1 |
| schedule_add (before recording) | latency p95 | ms | 26.453 | 26.453 | 26.453 | 1 |
| schedule_add (before recording) | latency p99 | ms | 324.255 | 324.255 | 324.255 | 1 |
| schedule_add (recording) | latency max | ms | 683.607 | 683.607 | 683.607 | 1 |
| schedule_add (recording) | latency p50 | ms | 15.804 | 15.804 | 15.804 | 1 |
| schedule_add (recording) | latency p95 | ms | 132.092 | 132.092 | 132.092 | 1 |
| schedule_add (recording) | latency p99 | ms | 409.957 | 409.957 | 409.957 | 1 |
| whole_run | cgroup_peak | bytes | 1191682048 | 1191682048 | 1191682048 | 1 |
| whole_run | cpu_ms | ms | 184310 | 184310 | 184310 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 595009536 | 595009536 | 595009536 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
