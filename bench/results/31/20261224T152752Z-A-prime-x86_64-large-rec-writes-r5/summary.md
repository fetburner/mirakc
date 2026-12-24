# A-prime (x86_64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:27:52+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 215.317 | 215.317 | 215.317 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 10.851 | 10.851 | 10.851 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 19.697 | 19.697 | 19.697 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 215.317 | 215.317 | 215.317 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.399 | 5.399 | 5.399 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.646 | 1.646 | 1.646 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.715 | 3.715 | 3.715 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.399 | 5.399 | 5.399 | 1 |
| programs_by_service (recording) | latency max | ms | 68.408 | 68.408 | 68.408 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.865 | 1.865 | 1.865 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.713 | 3.713 | 3.713 | 1 |
| programs_by_service (recording) | latency p99 | ms | 6.932 | 6.932 | 6.932 | 1 |
| record_by_id (after stop) | latency max | ms | 113.993 | 113.993 | 113.993 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.978 | 10.978 | 10.978 | 1 |
| record_by_id (after stop) | latency p95 | ms | 32.161 | 32.161 | 32.161 | 1 |
| record_by_id (after stop) | latency p99 | ms | 113.993 | 113.993 | 113.993 | 1 |
| record_by_id (before recording) | latency max | ms | 56.226 | 56.226 | 56.226 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.716 | 3.716 | 3.716 | 1 |
| record_by_id (before recording) | latency p95 | ms | 10.941 | 10.941 | 10.941 | 1 |
| record_by_id (before recording) | latency p99 | ms | 56.226 | 56.226 | 56.226 | 1 |
| record_by_id (recording) | latency max | ms | 451.059 | 451.059 | 451.059 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.868 | 3.868 | 3.868 | 1 |
| record_by_id (recording) | latency p95 | ms | 12.332 | 12.332 | 12.332 | 1 |
| record_by_id (recording) | latency p99 | ms | 126.126 | 126.126 | 126.126 | 1 |
| record_delete (recording) | latency max | ms | 199.223 | 199.223 | 199.223 | 1 |
| record_delete (recording) | latency p50 | ms | 26.305 | 26.305 | 26.305 | 1 |
| record_delete (recording) | latency p95 | ms | 123.946 | 123.946 | 123.946 | 1 |
| record_delete (recording) | latency p99 | ms | 199.223 | 199.223 | 199.223 | 1 |
| recording | cgroup_current max | bytes | 1226219520 | 1226219520 | 1226219520 | 1 |
| recording | cgroup_current p50 | bytes | 995741696 | 995741696 | 995741696 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642113 | 642113 | 642113 | 1 |
| recording | packets p50 | packets | 639847 | 639847 | 639847 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 110.553 | 110.553 | 110.553 | 1 |
| recording | start_delay p50 | ms | 36.116 | 36.116 | 36.116 | 1 |
| recording | start_request max | ms | 234.128 | 234.128 | 234.128 | 1 |
| recording | start_request p50 | ms | 27.211 | 27.211 | 27.211 | 1 |
| recording | stop_delay max | ms | 117.447 | 117.447 | 117.447 | 1 |
| recording | stop_delay p50 | ms | -3.117 | -3.117 | -3.117 | 1 |
| recording | stop_request max | ms | 134.864 | 134.864 | 134.864 | 1 |
| recording | stop_request p50 | ms | 7.549 | 7.549 | 7.549 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 475.366 | 475.366 | 475.366 | 1 |
| records_list (after stop) | latency p50 | ms | 264.577 | 264.577 | 264.577 | 1 |
| records_list (after stop) | latency p95 | ms | 406.076 | 406.076 | 406.076 | 1 |
| records_list (after stop) | latency p99 | ms | 475.366 | 475.366 | 475.366 | 1 |
| records_list (before recording) | latency max | ms | 321.852 | 321.852 | 321.852 | 1 |
| records_list (before recording) | latency p50 | ms | 236.086 | 236.086 | 236.086 | 1 |
| records_list (before recording) | latency p95 | ms | 286.729 | 286.729 | 286.729 | 1 |
| records_list (before recording) | latency p99 | ms | 321.852 | 321.852 | 321.852 | 1 |
| records_list (recording) | latency max | ms | 560.427 | 560.427 | 560.427 | 1 |
| records_list (recording) | latency p50 | ms | 242.274 | 242.274 | 242.274 | 1 |
| records_list (recording) | latency p95 | ms | 296.154 | 296.154 | 296.154 | 1 |
| records_list (recording) | latency p99 | ms | 334.393 | 334.393 | 334.393 | 1 |
| schedule_add (after stop) | latency max | ms | 339.373 | 339.373 | 339.373 | 1 |
| schedule_add (after stop) | latency p50 | ms | 91.634 | 91.634 | 91.634 | 1 |
| schedule_add (after stop) | latency p95 | ms | 225.035 | 225.035 | 225.035 | 1 |
| schedule_add (after stop) | latency p99 | ms | 339.373 | 339.373 | 339.373 | 1 |
| schedule_add (before recording) | latency max | ms | 299.917 | 299.917 | 299.917 | 1 |
| schedule_add (before recording) | latency p50 | ms | 73.171 | 73.171 | 73.171 | 1 |
| schedule_add (before recording) | latency p95 | ms | 94.617 | 94.617 | 94.617 | 1 |
| schedule_add (before recording) | latency p99 | ms | 164.339 | 164.339 | 164.339 | 1 |
| schedule_add (recording) | latency max | ms | 451.101 | 451.101 | 451.101 | 1 |
| schedule_add (recording) | latency p50 | ms | 80.386 | 80.386 | 80.386 | 1 |
| schedule_add (recording) | latency p95 | ms | 108.839 | 108.839 | 108.839 | 1 |
| schedule_add (recording) | latency p99 | ms | 403.913 | 403.913 | 403.913 | 1 |
| whole_run | cgroup_peak | bytes | 1287688192 | 1287688192 | 1287688192 | 1 |
| whole_run | cpu_ms | ms | 220190 | 220190 | 220190 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 694394880 | 694394880 | 694394880 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
