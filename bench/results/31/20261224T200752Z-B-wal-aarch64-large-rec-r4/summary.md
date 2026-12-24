# B-wal (aarch64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:07:52+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.769 | 4.769 | 4.769 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.152 | 2.152 | 2.152 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.209 | 4.209 | 4.209 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.769 | 4.769 | 4.769 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.901 | 1.901 | 1.901 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.912 | 0.912 | 0.912 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.193 | 1.193 | 1.193 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.298 | 1.298 | 1.298 | 1 |
| programs_by_service (recording) | latency max | ms | 4.014 | 4.014 | 4.014 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.013 | 1.013 | 1.013 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.288 | 1.288 | 1.288 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.687 | 1.687 | 1.687 | 1 |
| record_by_id (after stop) | latency max | ms | 7.107 | 7.107 | 7.107 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.321 | 3.321 | 3.321 | 1 |
| record_by_id (after stop) | latency p95 | ms | 5.284 | 5.284 | 5.284 | 1 |
| record_by_id (after stop) | latency p99 | ms | 7.107 | 7.107 | 7.107 | 1 |
| record_by_id (before recording) | latency max | ms | 27.678 | 27.678 | 27.678 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.33 | 1.33 | 1.33 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.049 | 2.049 | 2.049 | 1 |
| record_by_id (before recording) | latency p99 | ms | 6.869 | 6.869 | 6.869 | 1 |
| record_by_id (recording) | latency max | ms | 247.041 | 247.041 | 247.041 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.572 | 1.572 | 1.572 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.127 | 2.127 | 2.127 | 1 |
| record_by_id (recording) | latency p99 | ms | 9.698 | 9.698 | 9.698 | 1 |
| record_delete (recording) | latency max | ms | 199.543 | 199.543 | 199.543 | 1 |
| record_delete (recording) | latency p50 | ms | 2.549 | 2.549 | 2.549 | 1 |
| record_delete (recording) | latency p95 | ms | 139.06 | 139.06 | 139.06 | 1 |
| record_delete (recording) | latency p99 | ms | 199.543 | 199.543 | 199.543 | 1 |
| recording | cgroup_current max | bytes | 812126208 | 812126208 | 812126208 | 1 |
| recording | cgroup_current p50 | bytes | 807800832 | 807800832 | 807800832 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640718 | 640718 | 640718 | 1 |
| recording | packets p50 | packets | 638539.5 | 638539.5 | 638539.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 273.125 | 273.125 | 273.125 | 1 |
| recording | start_delay p50 | ms | 15.791 | 15.791 | 15.791 | 1 |
| recording | start_request max | ms | 260.746 | 260.746 | 260.746 | 1 |
| recording | start_request p50 | ms | 5.075 | 5.075 | 5.075 | 1 |
| recording | stop_delay max | ms | 0.871 | 0.871 | 0.871 | 1 |
| recording | stop_delay p50 | ms | -5.236 | -5.236 | -5.236 | 1 |
| recording | stop_request max | ms | 1.612 | 1.612 | 1.612 | 1 |
| recording | stop_request p50 | ms | 0.177 | 0.177 | 0.177 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 152 | 152 | 152 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 172.455 | 172.455 | 172.455 | 1 |
| records_list (after stop) | latency p50 | ms | 87.875 | 87.875 | 87.875 | 1 |
| records_list (after stop) | latency p95 | ms | 117.409 | 117.409 | 117.409 | 1 |
| records_list (after stop) | latency p99 | ms | 172.455 | 172.455 | 172.455 | 1 |
| records_list (before recording) | latency max | ms | 141.667 | 141.667 | 141.667 | 1 |
| records_list (before recording) | latency p50 | ms | 82.203 | 82.203 | 82.203 | 1 |
| records_list (before recording) | latency p95 | ms | 83.836 | 83.836 | 83.836 | 1 |
| records_list (before recording) | latency p99 | ms | 138.326 | 138.326 | 138.326 | 1 |
| records_list (recording) | latency max | ms | 243.223 | 243.223 | 243.223 | 1 |
| records_list (recording) | latency p50 | ms | 81.862 | 81.862 | 81.862 | 1 |
| records_list (recording) | latency p95 | ms | 84.544 | 84.544 | 84.544 | 1 |
| records_list (recording) | latency p99 | ms | 146.196 | 146.196 | 146.196 | 1 |
| whole_run | cgroup_peak | bytes | 876388352 | 876388352 | 876388352 | 1 |
| whole_run | cpu_ms | ms | 123930 | 123930 | 123930 | 1 |
| whole_run | database_file_updates | count | 9 | 9 | 9 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 319340544 | 319340544 | 319340544 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
