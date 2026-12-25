# B-wal (aarch64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:09:28+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 20.641 | 20.641 | 20.641 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.633 | 6.633 | 6.633 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.736 | 13.736 | 13.736 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 20.641 | 20.641 | 20.641 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.601 | 2.601 | 2.601 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.558 | 1.558 | 1.558 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.425 | 2.425 | 2.425 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.601 | 2.601 | 2.601 | 1 |
| programs_by_service (recording) | latency max | ms | 7.385 | 7.385 | 7.385 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.745 | 1.745 | 1.745 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.705 | 2.705 | 2.705 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.647 | 3.647 | 3.647 | 1 |
| record_by_id (after stop) | latency max | ms | 327.598 | 327.598 | 327.598 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.726 | 7.726 | 7.726 | 1 |
| record_by_id (after stop) | latency p95 | ms | 45.92 | 45.92 | 45.92 | 1 |
| record_by_id (after stop) | latency p99 | ms | 327.598 | 327.598 | 327.598 | 1 |
| record_by_id (before recording) | latency max | ms | 78.538 | 78.538 | 78.538 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.848 | 2.848 | 2.848 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.247 | 4.247 | 4.247 | 1 |
| record_by_id (before recording) | latency p99 | ms | 78.538 | 78.538 | 78.538 | 1 |
| record_by_id (recording) | latency max | ms | 711.705 | 711.705 | 711.705 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.966 | 2.966 | 2.966 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.125 | 4.125 | 4.125 | 1 |
| record_by_id (recording) | latency p99 | ms | 96.739 | 96.739 | 96.739 | 1 |
| record_delete (recording) | latency max | ms | 132.424 | 132.424 | 132.424 | 1 |
| record_delete (recording) | latency p50 | ms | 11.627 | 11.627 | 11.627 | 1 |
| record_delete (recording) | latency p95 | ms | 119.559 | 119.559 | 119.559 | 1 |
| record_delete (recording) | latency p99 | ms | 132.424 | 132.424 | 132.424 | 1 |
| recording | cgroup_current max | bytes | 837095424 | 837095424 | 837095424 | 1 |
| recording | cgroup_current p50 | bytes | 808075264 | 808075264 | 808075264 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640370 | 640370 | 640370 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 82.94 | 82.94 | 82.94 | 1 |
| recording | start_delay p50 | ms | 25.453 | 25.453 | 25.453 | 1 |
| recording | start_request max | ms | 140.481 | 140.481 | 140.481 | 1 |
| recording | start_request p50 | ms | 6.762 | 6.762 | 6.762 | 1 |
| recording | stop_delay max | ms | 55.543 | 55.543 | 55.543 | 1 |
| recording | stop_delay p50 | ms | -3.183 | -3.183 | -3.183 | 1 |
| recording | stop_request max | ms | 65.235 | 65.235 | 65.235 | 1 |
| recording | stop_request p50 | ms | 1.691 | 1.691 | 1.691 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 86 | 86 | 86 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 654.02 | 654.02 | 654.02 | 1 |
| records_list (after stop) | latency p50 | ms | 115.014 | 115.014 | 115.014 | 1 |
| records_list (after stop) | latency p95 | ms | 144.599 | 144.599 | 144.599 | 1 |
| records_list (after stop) | latency p99 | ms | 654.02 | 654.02 | 654.02 | 1 |
| records_list (before recording) | latency max | ms | 213.717 | 213.717 | 213.717 | 1 |
| records_list (before recording) | latency p50 | ms | 97.759 | 97.759 | 97.759 | 1 |
| records_list (before recording) | latency p95 | ms | 104.514 | 104.514 | 104.514 | 1 |
| records_list (before recording) | latency p99 | ms | 213.717 | 213.717 | 213.717 | 1 |
| records_list (recording) | latency max | ms | 657.671 | 657.671 | 657.671 | 1 |
| records_list (recording) | latency p50 | ms | 96.688 | 96.688 | 96.688 | 1 |
| records_list (recording) | latency p95 | ms | 102.579 | 102.579 | 102.579 | 1 |
| records_list (recording) | latency p99 | ms | 139.165 | 139.165 | 139.165 | 1 |
| schedule_add (after stop) | latency max | ms | 594.734 | 594.734 | 594.734 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.921 | 6.921 | 6.921 | 1 |
| schedule_add (after stop) | latency p95 | ms | 152.921 | 152.921 | 152.921 | 1 |
| schedule_add (after stop) | latency p99 | ms | 594.734 | 594.734 | 594.734 | 1 |
| schedule_add (before recording) | latency max | ms | 155.294 | 155.294 | 155.294 | 1 |
| schedule_add (before recording) | latency p50 | ms | 15.626 | 15.626 | 15.626 | 1 |
| schedule_add (before recording) | latency p95 | ms | 135.358 | 135.358 | 135.358 | 1 |
| schedule_add (before recording) | latency p99 | ms | 155.294 | 155.294 | 155.294 | 1 |
| schedule_add (recording) | latency max | ms | 723.099 | 723.099 | 723.099 | 1 |
| schedule_add (recording) | latency p50 | ms | 15.351 | 15.351 | 15.351 | 1 |
| schedule_add (recording) | latency p95 | ms | 132.618 | 132.618 | 132.618 | 1 |
| schedule_add (recording) | latency p99 | ms | 142.426 | 142.426 | 142.426 | 1 |
| whole_run | cgroup_peak | bytes | 896663552 | 896663552 | 896663552 | 1 |
| whole_run | cpu_ms | ms | 134060 | 134060 | 134060 | 1 |
| whole_run | database_file_updates | count | 25 | 25 | 25 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 317566976 | 317566976 | 317566976 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
