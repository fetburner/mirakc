# B-delete-4m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:33:45+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 99.193 | 99.193 | 99.193 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.971 | 2.971 | 2.971 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.035 | 7.035 | 7.035 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 99.193 | 99.193 | 99.193 | 1 |
| programs_by_service (before recording) | latency max | ms | 48.732 | 48.732 | 48.732 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.22 | 1.22 | 1.22 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.739 | 1.739 | 1.739 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.754 | 2.754 | 2.754 | 1 |
| programs_by_service (recording) | latency max | ms | 7.955 | 7.955 | 7.955 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.356 | 1.356 | 1.356 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.964 | 1.964 | 1.964 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.678 | 3.678 | 3.678 | 1 |
| record_by_id (after stop) | latency max | ms | 50.386 | 50.386 | 50.386 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.93 | 5.93 | 5.93 | 1 |
| record_by_id (after stop) | latency p95 | ms | 13.649 | 13.649 | 13.649 | 1 |
| record_by_id (after stop) | latency p99 | ms | 50.386 | 50.386 | 50.386 | 1 |
| record_by_id (before recording) | latency max | ms | 6.97 | 6.97 | 6.97 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.976 | 2.976 | 2.976 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.991 | 3.991 | 3.991 | 1 |
| record_by_id (before recording) | latency p99 | ms | 4.437 | 4.437 | 4.437 | 1 |
| record_by_id (recording) | latency max | ms | 57.21 | 57.21 | 57.21 | 1 |
| record_by_id (recording) | latency p50 | ms | 3 | 3 | 3 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.339 | 4.339 | 4.339 | 1 |
| record_by_id (recording) | latency p99 | ms | 10.364 | 10.364 | 10.364 | 1 |
| record_delete (recording) | latency max | ms | 103.15 | 103.15 | 103.15 | 1 |
| record_delete (recording) | latency p50 | ms | 4.459 | 4.459 | 4.459 | 1 |
| record_delete (recording) | latency p95 | ms | 56.333 | 56.333 | 56.333 | 1 |
| record_delete (recording) | latency p99 | ms | 103.15 | 103.15 | 103.15 | 1 |
| recording | cgroup_current max | bytes | 993193984 | 993193984 | 993193984 | 1 |
| recording | cgroup_current p50 | bytes | 978800640 | 978800640 | 978800640 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 36.386 | 36.386 | 36.386 | 1 |
| recording | start_delay p50 | ms | 25.953 | 25.953 | 25.953 | 1 |
| recording | start_request max | ms | 103.551 | 103.551 | 103.551 | 1 |
| recording | start_request p50 | ms | 5.952 | 5.952 | 5.952 | 1 |
| recording | stop_delay max | ms | 52.343 | 52.343 | 52.343 | 1 |
| recording | stop_delay p50 | ms | -6.67 | -6.67 | -6.67 | 1 |
| recording | stop_request max | ms | 54.529 | 54.529 | 54.529 | 1 |
| recording | stop_request p50 | ms | 1.435 | 1.435 | 1.435 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 86 | 86 | 86 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 168.003 | 168.003 | 168.003 | 1 |
| records_list (after stop) | latency p50 | ms | 95.882 | 95.882 | 95.882 | 1 |
| records_list (after stop) | latency p95 | ms | 133.057 | 133.057 | 133.057 | 1 |
| records_list (after stop) | latency p99 | ms | 168.003 | 168.003 | 168.003 | 1 |
| records_list (before recording) | latency max | ms | 177.946 | 177.946 | 177.946 | 1 |
| records_list (before recording) | latency p50 | ms | 82.588 | 82.588 | 82.588 | 1 |
| records_list (before recording) | latency p95 | ms | 97.56 | 97.56 | 97.56 | 1 |
| records_list (before recording) | latency p99 | ms | 152.22 | 152.22 | 152.22 | 1 |
| records_list (recording) | latency max | ms | 128.578 | 128.578 | 128.578 | 1 |
| records_list (recording) | latency p50 | ms | 81.773 | 81.773 | 81.773 | 1 |
| records_list (recording) | latency p95 | ms | 90.103 | 90.103 | 90.103 | 1 |
| records_list (recording) | latency p99 | ms | 111.99 | 111.99 | 111.99 | 1 |
| schedule_add (after stop) | latency max | ms | 144.942 | 144.942 | 144.942 | 1 |
| schedule_add (after stop) | latency p50 | ms | 13.646 | 13.646 | 13.646 | 1 |
| schedule_add (after stop) | latency p95 | ms | 112.377 | 112.377 | 112.377 | 1 |
| schedule_add (after stop) | latency p99 | ms | 144.942 | 144.942 | 144.942 | 1 |
| schedule_add (before recording) | latency max | ms | 176.325 | 176.325 | 176.325 | 1 |
| schedule_add (before recording) | latency p50 | ms | 11.425 | 11.425 | 11.425 | 1 |
| schedule_add (before recording) | latency p95 | ms | 14.187 | 14.187 | 14.187 | 1 |
| schedule_add (before recording) | latency p99 | ms | 102.911 | 102.911 | 102.911 | 1 |
| schedule_add (recording) | latency max | ms | 167.874 | 167.874 | 167.874 | 1 |
| schedule_add (recording) | latency p50 | ms | 11.284 | 11.284 | 11.284 | 1 |
| schedule_add (recording) | latency p95 | ms | 14.443 | 14.443 | 14.443 | 1 |
| schedule_add (recording) | latency p99 | ms | 123.371 | 123.371 | 123.371 | 1 |
| whole_run | cgroup_peak | bytes | 1053220864 | 1053220864 | 1053220864 | 1 |
| whole_run | cpu_ms | ms | 127960 | 127960 | 127960 | 1 |
| whole_run | database_file_updates | count | 1342 | 1342 | 1342 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 504041472 | 504041472 | 504041472 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
