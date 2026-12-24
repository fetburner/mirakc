# A-prime (aarch64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T16:10:08+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 17.295 | 17.295 | 17.295 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.439 | 6.439 | 6.439 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.687 | 13.687 | 13.687 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 17.295 | 17.295 | 17.295 | 1 |
| programs_by_service (before recording) | latency max | ms | 10.007 | 10.007 | 10.007 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.494 | 1.494 | 1.494 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 9.385 | 9.385 | 9.385 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 10.007 | 10.007 | 10.007 | 1 |
| programs_by_service (recording) | latency max | ms | 27.293 | 27.293 | 27.293 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.864 | 1.864 | 1.864 | 1 |
| programs_by_service (recording) | latency p95 | ms | 9.762 | 9.762 | 9.762 | 1 |
| programs_by_service (recording) | latency p99 | ms | 10.548 | 10.548 | 10.548 | 1 |
| record_by_id (after stop) | latency max | ms | 22.604 | 22.604 | 22.604 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.015 | 8.015 | 8.015 | 1 |
| record_by_id (after stop) | latency p95 | ms | 15.183 | 15.183 | 15.183 | 1 |
| record_by_id (after stop) | latency p99 | ms | 22.604 | 22.604 | 22.604 | 1 |
| record_by_id (before recording) | latency max | ms | 459.704 | 459.704 | 459.704 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.766 | 2.766 | 2.766 | 1 |
| record_by_id (before recording) | latency p95 | ms | 24.118 | 24.118 | 24.118 | 1 |
| record_by_id (before recording) | latency p99 | ms | 459.704 | 459.704 | 459.704 | 1 |
| record_by_id (recording) | latency max | ms | 493.248 | 493.248 | 493.248 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.852 | 2.852 | 2.852 | 1 |
| record_by_id (recording) | latency p95 | ms | 79.818 | 79.818 | 79.818 | 1 |
| record_by_id (recording) | latency p99 | ms | 382.965 | 382.965 | 382.965 | 1 |
| record_delete (recording) | latency max | ms | 623.501 | 623.501 | 623.501 | 1 |
| record_delete (recording) | latency p50 | ms | 17.054 | 17.054 | 17.054 | 1 |
| record_delete (recording) | latency p95 | ms | 181.906 | 181.906 | 181.906 | 1 |
| record_delete (recording) | latency p99 | ms | 623.501 | 623.501 | 623.501 | 1 |
| recording | cgroup_current max | bytes | 990584832 | 990584832 | 990584832 | 1 |
| recording | cgroup_current p50 | bytes | 954548224 | 954548224 | 954548224 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 647168 | 647168 | 647168 | 1 |
| recording | packets p50 | packets | 639673 | 639673 | 639673 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 648.563 | 648.563 | 648.563 | 1 |
| recording | start_delay p50 | ms | 38.687 | 38.687 | 38.687 | 1 |
| recording | start_request max | ms | 650.976 | 650.976 | 650.976 | 1 |
| recording | start_request p50 | ms | 39.35 | 39.35 | 39.35 | 1 |
| recording | stop_delay max | ms | 129.146 | 129.146 | 129.146 | 1 |
| recording | stop_delay p50 | ms | -4.475 | -4.475 | -4.475 | 1 |
| recording | stop_request max | ms | 135.593 | 135.593 | 135.593 | 1 |
| recording | stop_request p50 | ms | 1.273 | 1.273 | 1.273 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 84 | 84 | 84 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1241.657 | 1241.657 | 1241.657 | 1 |
| records_list (after stop) | latency p50 | ms | 179.493 | 179.493 | 179.493 | 1 |
| records_list (after stop) | latency p95 | ms | 303.63 | 303.63 | 303.63 | 1 |
| records_list (after stop) | latency p99 | ms | 1241.657 | 1241.657 | 1241.657 | 1 |
| records_list (before recording) | latency max | ms | 305.232 | 305.232 | 305.232 | 1 |
| records_list (before recording) | latency p50 | ms | 163.684 | 163.684 | 163.684 | 1 |
| records_list (before recording) | latency p95 | ms | 191.574 | 191.574 | 191.574 | 1 |
| records_list (before recording) | latency p99 | ms | 305.232 | 305.232 | 305.232 | 1 |
| records_list (recording) | latency max | ms | 913.88 | 913.88 | 913.88 | 1 |
| records_list (recording) | latency p50 | ms | 164.243 | 164.243 | 164.243 | 1 |
| records_list (recording) | latency p95 | ms | 182.039 | 182.039 | 182.039 | 1 |
| records_list (recording) | latency p99 | ms | 448.635 | 448.635 | 448.635 | 1 |
| schedule_add (after stop) | latency max | ms | 1167.39 | 1167.39 | 1167.39 | 1 |
| schedule_add (after stop) | latency p50 | ms | 13.3 | 13.3 | 13.3 | 1 |
| schedule_add (after stop) | latency p95 | ms | 171.759 | 171.759 | 171.759 | 1 |
| schedule_add (after stop) | latency p99 | ms | 1167.39 | 1167.39 | 1167.39 | 1 |
| schedule_add (before recording) | latency max | ms | 511.761 | 511.761 | 511.761 | 1 |
| schedule_add (before recording) | latency p50 | ms | 22.574 | 22.574 | 22.574 | 1 |
| schedule_add (before recording) | latency p95 | ms | 137.328 | 137.328 | 137.328 | 1 |
| schedule_add (before recording) | latency p99 | ms | 383.929 | 383.929 | 383.929 | 1 |
| schedule_add (recording) | latency max | ms | 777.283 | 777.283 | 777.283 | 1 |
| schedule_add (recording) | latency p50 | ms | 24.597 | 24.597 | 24.597 | 1 |
| schedule_add (recording) | latency p95 | ms | 142.138 | 142.138 | 142.138 | 1 |
| schedule_add (recording) | latency p99 | ms | 424.44 | 424.44 | 424.44 | 1 |
| whole_run | cgroup_peak | bytes | 1039151104 | 1039151104 | 1039151104 | 1 |
| whole_run | cpu_ms | ms | 186280 | 186280 | 186280 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 449441792 | 449441792 | 449441792 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
