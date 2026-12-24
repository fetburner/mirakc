# A-prime (aarch64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:52:54+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 6.49 | 6.49 | 6.49 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.257 | 2.257 | 2.257 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.747 | 4.747 | 4.747 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 6.49 | 6.49 | 6.49 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.798 | 3.798 | 3.798 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.917 | 0.917 | 0.917 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.178 | 1.178 | 1.178 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.798 | 3.798 | 3.798 | 1 |
| programs_by_service (recording) | latency max | ms | 10.721 | 10.721 | 10.721 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.031 | 1.031 | 1.031 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.371 | 1.371 | 1.371 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.208 | 4.208 | 4.208 | 1 |
| record_by_id (after stop) | latency max | ms | 39.264 | 39.264 | 39.264 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.468 | 3.468 | 3.468 | 1 |
| record_by_id (after stop) | latency p95 | ms | 29.155 | 29.155 | 29.155 | 1 |
| record_by_id (after stop) | latency p99 | ms | 39.264 | 39.264 | 39.264 | 1 |
| record_by_id (before recording) | latency max | ms | 193.889 | 193.889 | 193.889 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.322 | 1.322 | 1.322 | 1 |
| record_by_id (before recording) | latency p95 | ms | 6.996 | 6.996 | 6.996 | 1 |
| record_by_id (before recording) | latency p99 | ms | 193.889 | 193.889 | 193.889 | 1 |
| record_by_id (recording) | latency max | ms | 842.594 | 842.594 | 842.594 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.439 | 1.439 | 1.439 | 1 |
| record_by_id (recording) | latency p95 | ms | 11.432 | 11.432 | 11.432 | 1 |
| record_by_id (recording) | latency p99 | ms | 149.75 | 149.75 | 149.75 | 1 |
| record_delete (recording) | latency max | ms | 252.097 | 252.097 | 252.097 | 1 |
| record_delete (recording) | latency p50 | ms | 2.932 | 2.932 | 2.932 | 1 |
| record_delete (recording) | latency p95 | ms | 97.166 | 97.166 | 97.166 | 1 |
| record_delete (recording) | latency p99 | ms | 252.097 | 252.097 | 252.097 | 1 |
| recording | cgroup_current max | bytes | 1098743808 | 1098743808 | 1098743808 | 1 |
| recording | cgroup_current p50 | bytes | 1069932544 | 1069932544 | 1069932544 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640370 | 640370 | 640370 | 1 |
| recording | packets p50 | packets | 639237 | 639237 | 639237 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 68.098 | 68.098 | 68.098 | 1 |
| recording | start_delay p50 | ms | 19.656 | 19.656 | 19.656 | 1 |
| recording | start_request max | ms | 107.157 | 107.157 | 107.157 | 1 |
| recording | start_request p50 | ms | 19.98 | 19.98 | 19.98 | 1 |
| recording | stop_delay max | ms | 58.821 | 58.821 | 58.821 | 1 |
| recording | stop_delay p50 | ms | -3.113 | -3.113 | -3.113 | 1 |
| recording | stop_request max | ms | 73.121 | 73.121 | 73.121 | 1 |
| recording | stop_request p50 | ms | 0.638 | 0.638 | 0.638 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 72 | 72 | 72 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 349.532 | 349.532 | 349.532 | 1 |
| records_list (after stop) | latency p50 | ms | 126.519 | 126.519 | 126.519 | 1 |
| records_list (after stop) | latency p95 | ms | 275.513 | 275.513 | 275.513 | 1 |
| records_list (after stop) | latency p99 | ms | 349.532 | 349.532 | 349.532 | 1 |
| records_list (before recording) | latency max | ms | 186.998 | 186.998 | 186.998 | 1 |
| records_list (before recording) | latency p50 | ms | 121.633 | 121.633 | 121.633 | 1 |
| records_list (before recording) | latency p95 | ms | 147.839 | 147.839 | 147.839 | 1 |
| records_list (before recording) | latency p99 | ms | 186.998 | 186.998 | 186.998 | 1 |
| records_list (recording) | latency max | ms | 562.302 | 562.302 | 562.302 | 1 |
| records_list (recording) | latency p50 | ms | 120.651 | 120.651 | 120.651 | 1 |
| records_list (recording) | latency p95 | ms | 126.742 | 126.742 | 126.742 | 1 |
| records_list (recording) | latency p99 | ms | 208.646 | 208.646 | 208.646 | 1 |
| schedule_add (after stop) | latency max | ms | 324.882 | 324.882 | 324.882 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.556 | 6.556 | 6.556 | 1 |
| schedule_add (after stop) | latency p95 | ms | 113.46 | 113.46 | 113.46 | 1 |
| schedule_add (after stop) | latency p99 | ms | 324.882 | 324.882 | 324.882 | 1 |
| schedule_add (before recording) | latency max | ms | 307.379 | 307.379 | 307.379 | 1 |
| schedule_add (before recording) | latency p50 | ms | 4.352 | 4.352 | 4.352 | 1 |
| schedule_add (before recording) | latency p95 | ms | 99.08 | 99.08 | 99.08 | 1 |
| schedule_add (before recording) | latency p99 | ms | 157.552 | 157.552 | 157.552 | 1 |
| schedule_add (recording) | latency max | ms | 842.826 | 842.826 | 842.826 | 1 |
| schedule_add (recording) | latency p50 | ms | 4.501 | 4.501 | 4.501 | 1 |
| schedule_add (recording) | latency p95 | ms | 96.516 | 96.516 | 96.516 | 1 |
| schedule_add (recording) | latency p99 | ms | 193.305 | 193.305 | 193.305 | 1 |
| whole_run | cgroup_peak | bytes | 1147858944 | 1147858944 | 1147858944 | 1 |
| whole_run | cpu_ms | ms | 163160 | 163160 | 163160 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 544538624 | 544538624 | 544538624 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
