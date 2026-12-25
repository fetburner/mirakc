# B-wal (x86_64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:28:41+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 130.289 | 130.289 | 130.289 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 5.149 | 5.149 | 5.149 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.397 | 11.397 | 11.397 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 130.289 | 130.289 | 130.289 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.119 | 3.119 | 3.119 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.141 | 1.141 | 1.141 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.976 | 1.976 | 1.976 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.119 | 3.119 | 3.119 | 1 |
| programs_by_service (recording) | latency max | ms | 4.225 | 4.225 | 4.225 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.337 | 1.337 | 1.337 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.069 | 2.069 | 2.069 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.687 | 2.687 | 2.687 | 1 |
| record_by_id (after stop) | latency max | ms | 17.632 | 17.632 | 17.632 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.622 | 6.622 | 6.622 | 1 |
| record_by_id (after stop) | latency p95 | ms | 10.103 | 10.103 | 10.103 | 1 |
| record_by_id (after stop) | latency p99 | ms | 17.632 | 17.632 | 17.632 | 1 |
| record_by_id (before recording) | latency max | ms | 13.829 | 13.829 | 13.829 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.354 | 2.354 | 2.354 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.612 | 4.612 | 4.612 | 1 |
| record_by_id (before recording) | latency p99 | ms | 13.829 | 13.829 | 13.829 | 1 |
| record_by_id (recording) | latency max | ms | 152.6 | 152.6 | 152.6 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.472 | 2.472 | 2.472 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.7 | 3.7 | 3.7 | 1 |
| record_by_id (recording) | latency p99 | ms | 78.709 | 78.709 | 78.709 | 1 |
| record_delete (recording) | latency max | ms | 142.252 | 142.252 | 142.252 | 1 |
| record_delete (recording) | latency p50 | ms | 2.992 | 2.992 | 2.992 | 1 |
| record_delete (recording) | latency p95 | ms | 71.575 | 71.575 | 71.575 | 1 |
| record_delete (recording) | latency p99 | ms | 142.252 | 142.252 | 142.252 | 1 |
| recording | cgroup_current max | bytes | 862482432 | 862482432 | 862482432 | 1 |
| recording | cgroup_current p50 | bytes | 846712832 | 846712832 | 846712832 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640718 | 640718 | 640718 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 86.484 | 86.484 | 86.484 | 1 |
| recording | start_delay p50 | ms | 27.248 | 27.248 | 27.248 | 1 |
| recording | start_request max | ms | 140.113 | 140.113 | 140.113 | 1 |
| recording | start_request p50 | ms | 5.987 | 5.987 | 5.987 | 1 |
| recording | stop_delay max | ms | 66.742 | 66.742 | 66.742 | 1 |
| recording | stop_delay p50 | ms | -6.482 | -6.482 | -6.482 | 1 |
| recording | stop_request max | ms | 79.365 | 79.365 | 79.365 | 1 |
| recording | stop_request p50 | ms | 0.384 | 0.384 | 0.384 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 104 | 104 | 104 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 258.712 | 258.712 | 258.712 | 1 |
| records_list (after stop) | latency p50 | ms | 128.988 | 128.988 | 128.988 | 1 |
| records_list (after stop) | latency p95 | ms | 225.149 | 225.149 | 225.149 | 1 |
| records_list (after stop) | latency p99 | ms | 258.712 | 258.712 | 258.712 | 1 |
| records_list (before recording) | latency max | ms | 213.814 | 213.814 | 213.814 | 1 |
| records_list (before recording) | latency p50 | ms | 110.4 | 110.4 | 110.4 | 1 |
| records_list (before recording) | latency p95 | ms | 121.455 | 121.455 | 121.455 | 1 |
| records_list (before recording) | latency p99 | ms | 213.814 | 213.814 | 213.814 | 1 |
| records_list (recording) | latency max | ms | 254.504 | 254.504 | 254.504 | 1 |
| records_list (recording) | latency p50 | ms | 113.216 | 113.216 | 113.216 | 1 |
| records_list (recording) | latency p95 | ms | 120.059 | 120.059 | 120.059 | 1 |
| records_list (recording) | latency p99 | ms | 167.412 | 167.412 | 167.412 | 1 |
| schedule_add (after stop) | latency max | ms | 179.892 | 179.892 | 179.892 | 1 |
| schedule_add (after stop) | latency p50 | ms | 4.497 | 4.497 | 4.497 | 1 |
| schedule_add (after stop) | latency p95 | ms | 128.117 | 128.117 | 128.117 | 1 |
| schedule_add (after stop) | latency p99 | ms | 179.892 | 179.892 | 179.892 | 1 |
| schedule_add (before recording) | latency max | ms | 138.46 | 138.46 | 138.46 | 1 |
| schedule_add (before recording) | latency p50 | ms | 1.72 | 1.72 | 1.72 | 1 |
| schedule_add (before recording) | latency p95 | ms | 28.099 | 28.099 | 28.099 | 1 |
| schedule_add (before recording) | latency p99 | ms | 93.811 | 93.811 | 93.811 | 1 |
| schedule_add (recording) | latency max | ms | 321.319 | 321.319 | 321.319 | 1 |
| schedule_add (recording) | latency p50 | ms | 1.505 | 1.505 | 1.505 | 1 |
| schedule_add (recording) | latency p95 | ms | 28.679 | 28.679 | 28.679 | 1 |
| schedule_add (recording) | latency p99 | ms | 163.343 | 163.343 | 163.343 | 1 |
| whole_run | cgroup_peak | bytes | 921350144 | 921350144 | 921350144 | 1 |
| whole_run | cpu_ms | ms | 142010 | 142010 | 142010 | 1 |
| whole_run | database_file_updates | count | 28 | 28 | 28 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 354750464 | 354750464 | 354750464 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
