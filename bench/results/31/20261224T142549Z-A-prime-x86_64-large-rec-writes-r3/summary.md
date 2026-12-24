# A-prime (x86_64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T14:25:49+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 14.992 | 14.992 | 14.992 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.704 | 3.704 | 3.704 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.552 | 7.552 | 7.552 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 14.992 | 14.992 | 14.992 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.158 | 4.158 | 4.158 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.027 | 1.027 | 1.027 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.976 | 1.976 | 1.976 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.158 | 4.158 | 4.158 | 1 |
| programs_by_service (recording) | latency max | ms | 9.098 | 9.098 | 9.098 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.231 | 1.231 | 1.231 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.033 | 2.033 | 2.033 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.988 | 4.988 | 4.988 | 1 |
| record_by_id (after stop) | latency max | ms | 138.81 | 138.81 | 138.81 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.813 | 4.813 | 4.813 | 1 |
| record_by_id (after stop) | latency p95 | ms | 10.427 | 10.427 | 10.427 | 1 |
| record_by_id (after stop) | latency p99 | ms | 138.81 | 138.81 | 138.81 | 1 |
| record_by_id (before recording) | latency max | ms | 34.679 | 34.679 | 34.679 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.52 | 1.52 | 1.52 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.677 | 5.677 | 5.677 | 1 |
| record_by_id (before recording) | latency p99 | ms | 34.679 | 34.679 | 34.679 | 1 |
| record_by_id (recording) | latency max | ms | 100.379 | 100.379 | 100.379 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.478 | 1.478 | 1.478 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.942 | 5.942 | 5.942 | 1 |
| record_by_id (recording) | latency p99 | ms | 21.665 | 21.665 | 21.665 | 1 |
| record_delete (recording) | latency max | ms | 114.711 | 114.711 | 114.711 | 1 |
| record_delete (recording) | latency p50 | ms | 2.244 | 2.244 | 2.244 | 1 |
| record_delete (recording) | latency p95 | ms | 89.409 | 89.409 | 89.409 | 1 |
| record_delete (recording) | latency p99 | ms | 114.711 | 114.711 | 114.711 | 1 |
| recording | cgroup_current max | bytes | 955277312 | 955277312 | 955277312 | 1 |
| recording | cgroup_current p50 | bytes | 941105152 | 941105152 | 941105152 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641590 | 641590 | 641590 | 1 |
| recording | packets p50 | packets | 638714 | 638714 | 638714 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 113.634 | 113.634 | 113.634 | 1 |
| recording | start_delay p50 | ms | 24.708 | 24.708 | 24.708 | 1 |
| recording | start_request max | ms | 119.766 | 119.766 | 119.766 | 1 |
| recording | start_request p50 | ms | 12.77 | 12.77 | 12.77 | 1 |
| recording | stop_delay max | ms | 66.189 | 66.189 | 66.189 | 1 |
| recording | stop_delay p50 | ms | -5.154 | -5.154 | -5.154 | 1 |
| recording | stop_request max | ms | 71.376 | 71.376 | 71.376 | 1 |
| recording | stop_request p50 | ms | 2.674 | 2.674 | 2.674 | 1 |
| recording | truncated_bytes max | bytes | 164 | 164 | 164 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 312.91 | 312.91 | 312.91 | 1 |
| records_list (after stop) | latency p50 | ms | 133.442 | 133.442 | 133.442 | 1 |
| records_list (after stop) | latency p95 | ms | 207.276 | 207.276 | 207.276 | 1 |
| records_list (after stop) | latency p99 | ms | 312.91 | 312.91 | 312.91 | 1 |
| records_list (before recording) | latency max | ms | 198.262 | 198.262 | 198.262 | 1 |
| records_list (before recording) | latency p50 | ms | 117.697 | 117.697 | 117.697 | 1 |
| records_list (before recording) | latency p95 | ms | 126.266 | 126.266 | 126.266 | 1 |
| records_list (before recording) | latency p99 | ms | 198.262 | 198.262 | 198.262 | 1 |
| records_list (recording) | latency max | ms | 200.989 | 200.989 | 200.989 | 1 |
| records_list (recording) | latency p50 | ms | 118.982 | 118.982 | 118.982 | 1 |
| records_list (recording) | latency p95 | ms | 126.718 | 126.718 | 126.718 | 1 |
| records_list (recording) | latency p99 | ms | 160.167 | 160.167 | 160.167 | 1 |
| schedule_add (after stop) | latency max | ms | 277.735 | 277.735 | 277.735 | 1 |
| schedule_add (after stop) | latency p50 | ms | 7.424 | 7.424 | 7.424 | 1 |
| schedule_add (after stop) | latency p95 | ms | 118.303 | 118.303 | 118.303 | 1 |
| schedule_add (after stop) | latency p99 | ms | 277.735 | 277.735 | 277.735 | 1 |
| schedule_add (before recording) | latency max | ms | 240.63 | 240.63 | 240.63 | 1 |
| schedule_add (before recording) | latency p50 | ms | 4.725 | 4.725 | 4.725 | 1 |
| schedule_add (before recording) | latency p95 | ms | 92.397 | 92.397 | 92.397 | 1 |
| schedule_add (before recording) | latency p99 | ms | 96.731 | 96.731 | 96.731 | 1 |
| schedule_add (recording) | latency max | ms | 199.653 | 199.653 | 199.653 | 1 |
| schedule_add (recording) | latency p50 | ms | 5.003 | 5.003 | 5.003 | 1 |
| schedule_add (recording) | latency p95 | ms | 89.758 | 89.758 | 89.758 | 1 |
| schedule_add (recording) | latency p99 | ms | 142.959 | 142.959 | 142.959 | 1 |
| whole_run | cgroup_peak | bytes | 994803712 | 994803712 | 994803712 | 1 |
| whole_run | cpu_ms | ms | 168300 | 168300 | 168300 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 420904960 | 420904960 | 420904960 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
