# B-wal-16m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:08:55+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 9.721 | 9.721 | 9.721 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.468 | 3.468 | 3.468 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.475 | 9.475 | 9.475 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 9.721 | 9.721 | 9.721 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.626 | 3.626 | 3.626 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.162 | 1.162 | 1.162 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.251 | 2.251 | 2.251 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.626 | 3.626 | 3.626 | 1 |
| programs_by_service (recording) | latency max | ms | 5.239 | 5.239 | 5.239 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.379 | 1.379 | 1.379 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.119 | 2.119 | 2.119 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.826 | 2.826 | 2.826 | 1 |
| record_by_id (after stop) | latency max | ms | 120.653 | 120.653 | 120.653 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.365 | 7.365 | 7.365 | 1 |
| record_by_id (after stop) | latency p95 | ms | 80.728 | 80.728 | 80.728 | 1 |
| record_by_id (after stop) | latency p99 | ms | 120.653 | 120.653 | 120.653 | 1 |
| record_by_id (before recording) | latency max | ms | 207.854 | 207.854 | 207.854 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.634 | 2.634 | 2.634 | 1 |
| record_by_id (before recording) | latency p95 | ms | 53.652 | 53.652 | 53.652 | 1 |
| record_by_id (before recording) | latency p99 | ms | 207.854 | 207.854 | 207.854 | 1 |
| record_by_id (recording) | latency max | ms | 863.359 | 863.359 | 863.359 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.753 | 2.753 | 2.753 | 1 |
| record_by_id (recording) | latency p95 | ms | 15.782 | 15.782 | 15.782 | 1 |
| record_by_id (recording) | latency p99 | ms | 211.184 | 211.184 | 211.184 | 1 |
| record_delete (recording) | latency max | ms | 510.492 | 510.492 | 510.492 | 1 |
| record_delete (recording) | latency p50 | ms | 14.17 | 14.17 | 14.17 | 1 |
| record_delete (recording) | latency p95 | ms | 315.412 | 315.412 | 315.412 | 1 |
| record_delete (recording) | latency p99 | ms | 510.492 | 510.492 | 510.492 | 1 |
| recording | cgroup_current max | bytes | 863449088 | 863449088 | 863449088 | 1 |
| recording | cgroup_current p50 | bytes | 838160384 | 838160384 | 838160384 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640893 | 640893 | 640893 | 1 |
| recording | packets p50 | packets | 638365.5 | 638365.5 | 638365.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 245.668 | 245.668 | 245.668 | 1 |
| recording | start_delay p50 | ms | 29.275 | 29.275 | 29.275 | 1 |
| recording | start_request max | ms | 262.541 | 262.541 | 262.541 | 1 |
| recording | start_request p50 | ms | 8.102 | 8.102 | 8.102 | 1 |
| recording | stop_delay max | ms | 1.237 | 1.237 | 1.237 | 1 |
| recording | stop_delay p50 | ms | -6.147 | -6.147 | -6.147 | 1 |
| recording | stop_request max | ms | 3.037 | 3.037 | 3.037 | 1 |
| recording | stop_request p50 | ms | 0.301 | 0.301 | 0.301 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 351.628 | 351.628 | 351.628 | 1 |
| records_list (after stop) | latency p50 | ms | 135.966 | 135.966 | 135.966 | 1 |
| records_list (after stop) | latency p95 | ms | 323.999 | 323.999 | 323.999 | 1 |
| records_list (after stop) | latency p99 | ms | 351.628 | 351.628 | 351.628 | 1 |
| records_list (before recording) | latency max | ms | 362.577 | 362.577 | 362.577 | 1 |
| records_list (before recording) | latency p50 | ms | 117.858 | 117.858 | 117.858 | 1 |
| records_list (before recording) | latency p95 | ms | 233.506 | 233.506 | 233.506 | 1 |
| records_list (before recording) | latency p99 | ms | 362.577 | 362.577 | 362.577 | 1 |
| records_list (recording) | latency max | ms | 701.501 | 701.501 | 701.501 | 1 |
| records_list (recording) | latency p50 | ms | 119.388 | 119.388 | 119.388 | 1 |
| records_list (recording) | latency p95 | ms | 154.206 | 154.206 | 154.206 | 1 |
| records_list (recording) | latency p99 | ms | 396.673 | 396.673 | 396.673 | 1 |
| schedule_add (after stop) | latency max | ms | 367.377 | 367.377 | 367.377 | 1 |
| schedule_add (after stop) | latency p50 | ms | 5.703 | 5.703 | 5.703 | 1 |
| schedule_add (after stop) | latency p95 | ms | 152.862 | 152.862 | 152.862 | 1 |
| schedule_add (after stop) | latency p99 | ms | 367.377 | 367.377 | 367.377 | 1 |
| schedule_add (before recording) | latency max | ms | 370.437 | 370.437 | 370.437 | 1 |
| schedule_add (before recording) | latency p50 | ms | 2.648 | 2.648 | 2.648 | 1 |
| schedule_add (before recording) | latency p95 | ms | 106.271 | 106.271 | 106.271 | 1 |
| schedule_add (before recording) | latency p99 | ms | 236.68 | 236.68 | 236.68 | 1 |
| schedule_add (recording) | latency max | ms | 1075.63 | 1075.63 | 1075.63 | 1 |
| schedule_add (recording) | latency p50 | ms | 2.276 | 2.276 | 2.276 | 1 |
| schedule_add (recording) | latency p95 | ms | 148.431 | 148.431 | 148.431 | 1 |
| schedule_add (recording) | latency p99 | ms | 268.447 | 268.447 | 268.447 | 1 |
| whole_run | cgroup_peak | bytes | 916967424 | 916967424 | 916967424 | 1 |
| whole_run | cpu_ms | ms | 140280 | 140280 | 140280 | 1 |
| whole_run | database_file_updates | count | 27 | 27 | 27 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 357220352 | 357220352 | 357220352 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
