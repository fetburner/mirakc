# B-wal-1m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:21:46+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.614 | 4.614 | 4.614 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.321 | 2.321 | 2.321 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.489 | 4.489 | 4.489 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.614 | 4.614 | 4.614 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.333 | 2.333 | 2.333 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.932 | 0.932 | 0.932 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.189 | 1.189 | 1.189 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.432 | 1.432 | 1.432 | 1 |
| programs_by_service (recording) | latency max | ms | 6.948 | 6.948 | 6.948 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.122 | 1.122 | 1.122 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.443 | 1.443 | 1.443 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.778 | 1.778 | 1.778 | 1 |
| record_by_id (after stop) | latency max | ms | 7.407 | 7.407 | 7.407 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.669 | 4.669 | 4.669 | 1 |
| record_by_id (after stop) | latency p95 | ms | 5.619 | 5.619 | 5.619 | 1 |
| record_by_id (after stop) | latency p99 | ms | 7.407 | 7.407 | 7.407 | 1 |
| record_by_id (before recording) | latency max | ms | 3.599 | 3.599 | 3.599 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.55 | 1.55 | 1.55 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.4 | 2.4 | 2.4 | 1 |
| record_by_id (before recording) | latency p99 | ms | 3.2 | 3.2 | 3.2 | 1 |
| record_by_id (recording) | latency max | ms | 87.27 | 87.27 | 87.27 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.692 | 1.692 | 1.692 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.638 | 2.638 | 2.638 | 1 |
| record_by_id (recording) | latency p99 | ms | 31.098 | 31.098 | 31.098 | 1 |
| record_delete (recording) | latency max | ms | 215.954 | 215.954 | 215.954 | 1 |
| record_delete (recording) | latency p50 | ms | 2.124 | 2.124 | 2.124 | 1 |
| record_delete (recording) | latency p95 | ms | 60.807 | 60.807 | 60.807 | 1 |
| record_delete (recording) | latency p99 | ms | 215.954 | 215.954 | 215.954 | 1 |
| recording | cgroup_current max | bytes | 838111232 | 838111232 | 838111232 | 1 |
| recording | cgroup_current p50 | bytes | 834088960 | 834088960 | 834088960 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639498 | 639498 | 639498 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 253.989 | 253.989 | 253.989 | 1 |
| recording | start_delay p50 | ms | 16.846 | 16.846 | 16.846 | 1 |
| recording | start_request max | ms | 259.18 | 259.18 | 259.18 | 1 |
| recording | start_request p50 | ms | 3.576 | 3.576 | 3.576 | 1 |
| recording | stop_delay max | ms | 13.93 | 13.93 | 13.93 | 1 |
| recording | stop_delay p50 | ms | -5.268 | -5.268 | -5.268 | 1 |
| recording | stop_request max | ms | 20.287 | 20.287 | 20.287 | 1 |
| recording | stop_request p50 | ms | 0.377 | 0.377 | 0.377 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 58 | 58 | 58 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 167.412 | 167.412 | 167.412 | 1 |
| records_list (after stop) | latency p50 | ms | 87.777 | 87.777 | 87.777 | 1 |
| records_list (after stop) | latency p95 | ms | 154.907 | 154.907 | 154.907 | 1 |
| records_list (after stop) | latency p99 | ms | 167.412 | 167.412 | 167.412 | 1 |
| records_list (before recording) | latency max | ms | 162.183 | 162.183 | 162.183 | 1 |
| records_list (before recording) | latency p50 | ms | 80.898 | 80.898 | 80.898 | 1 |
| records_list (before recording) | latency p95 | ms | 85.031 | 85.031 | 85.031 | 1 |
| records_list (before recording) | latency p99 | ms | 154.838 | 154.838 | 154.838 | 1 |
| records_list (recording) | latency max | ms | 165.479 | 165.479 | 165.479 | 1 |
| records_list (recording) | latency p50 | ms | 81.806 | 81.806 | 81.806 | 1 |
| records_list (recording) | latency p95 | ms | 83.795 | 83.795 | 83.795 | 1 |
| records_list (recording) | latency p99 | ms | 113.609 | 113.609 | 113.609 | 1 |
| schedule_add (after stop) | latency max | ms | 84.55 | 84.55 | 84.55 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.721 | 6.721 | 6.721 | 1 |
| schedule_add (after stop) | latency p95 | ms | 49.814 | 49.814 | 49.814 | 1 |
| schedule_add (after stop) | latency p99 | ms | 84.55 | 84.55 | 84.55 | 1 |
| schedule_add (before recording) | latency max | ms | 57.96 | 57.96 | 57.96 | 1 |
| schedule_add (before recording) | latency p50 | ms | 2.652 | 2.652 | 2.652 | 1 |
| schedule_add (before recording) | latency p95 | ms | 10.792 | 10.792 | 10.792 | 1 |
| schedule_add (before recording) | latency p99 | ms | 52.81 | 52.81 | 52.81 | 1 |
| schedule_add (recording) | latency max | ms | 95.651 | 95.651 | 95.651 | 1 |
| schedule_add (recording) | latency p50 | ms | 3.408 | 3.408 | 3.408 | 1 |
| schedule_add (recording) | latency p95 | ms | 10.747 | 10.747 | 10.747 | 1 |
| schedule_add (recording) | latency p99 | ms | 51.79 | 51.79 | 51.79 | 1 |
| whole_run | cgroup_peak | bytes | 888020992 | 888020992 | 888020992 | 1 |
| whole_run | cpu_ms | ms | 124430 | 124430 | 124430 | 1 |
| whole_run | database_file_updates | count | 28 | 28 | 28 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 318205952 | 318205952 | 318205952 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
