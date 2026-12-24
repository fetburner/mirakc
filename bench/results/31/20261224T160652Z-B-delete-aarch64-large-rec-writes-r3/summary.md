# B-delete (aarch64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T16:06:52+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 14.246 | 14.246 | 14.246 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.284 | 6.284 | 6.284 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.779 | 10.779 | 10.779 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 14.246 | 14.246 | 14.246 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.611 | 4.611 | 4.611 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.363 | 1.363 | 1.363 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.597 | 2.597 | 2.597 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.611 | 4.611 | 4.611 | 1 |
| programs_by_service (recording) | latency max | ms | 5.321 | 5.321 | 5.321 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.611 | 1.611 | 1.611 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.239 | 2.239 | 2.239 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.539 | 3.539 | 3.539 | 1 |
| record_by_id (after stop) | latency max | ms | 134.63 | 134.63 | 134.63 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.414 | 8.414 | 8.414 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.633 | 14.633 | 14.633 | 1 |
| record_by_id (after stop) | latency p99 | ms | 134.63 | 134.63 | 134.63 | 1 |
| record_by_id (before recording) | latency max | ms | 108.628 | 108.628 | 108.628 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.335 | 3.335 | 3.335 | 1 |
| record_by_id (before recording) | latency p95 | ms | 6.309 | 6.309 | 6.309 | 1 |
| record_by_id (before recording) | latency p99 | ms | 108.628 | 108.628 | 108.628 | 1 |
| record_by_id (recording) | latency max | ms | 493.519 | 493.519 | 493.519 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.55 | 3.55 | 3.55 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.017 | 6.017 | 6.017 | 1 |
| record_by_id (recording) | latency p99 | ms | 69.928 | 69.928 | 69.928 | 1 |
| record_delete (recording) | latency max | ms | 397.657 | 397.657 | 397.657 | 1 |
| record_delete (recording) | latency p50 | ms | 12.167 | 12.167 | 12.167 | 1 |
| record_delete (recording) | latency p95 | ms | 131.247 | 131.247 | 131.247 | 1 |
| record_delete (recording) | latency p99 | ms | 397.657 | 397.657 | 397.657 | 1 |
| recording | cgroup_current max | bytes | 1017401344 | 1017401344 | 1017401344 | 1 |
| recording | cgroup_current p50 | bytes | 1005916160 | 1005916160 | 1005916160 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639498 | 639498 | 639498 | 1 |
| recording | packets p50 | packets | 638627 | 638627 | 638627 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 36.425 | 36.425 | 36.425 | 1 |
| recording | start_delay p50 | ms | 24.372 | 24.372 | 24.372 | 1 |
| recording | start_request max | ms | 116.739 | 116.739 | 116.739 | 1 |
| recording | start_request p50 | ms | 6.207 | 6.207 | 6.207 | 1 |
| recording | stop_delay max | ms | 27.734 | 27.734 | 27.734 | 1 |
| recording | stop_delay p50 | ms | -3.024 | -3.024 | -3.024 | 1 |
| recording | stop_request max | ms | 33.486 | 33.486 | 33.486 | 1 |
| recording | stop_request p50 | ms | 2.704 | 2.704 | 2.704 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 656.771 | 656.771 | 656.771 | 1 |
| records_list (after stop) | latency p50 | ms | 111.842 | 111.842 | 111.842 | 1 |
| records_list (after stop) | latency p95 | ms | 158.783 | 158.783 | 158.783 | 1 |
| records_list (after stop) | latency p99 | ms | 656.771 | 656.771 | 656.771 | 1 |
| records_list (before recording) | latency max | ms | 215.306 | 215.306 | 215.306 | 1 |
| records_list (before recording) | latency p50 | ms | 98.477 | 98.477 | 98.477 | 1 |
| records_list (before recording) | latency p95 | ms | 110.04 | 110.04 | 110.04 | 1 |
| records_list (before recording) | latency p99 | ms | 215.306 | 215.306 | 215.306 | 1 |
| records_list (recording) | latency max | ms | 645.57 | 645.57 | 645.57 | 1 |
| records_list (recording) | latency p50 | ms | 97.053 | 97.053 | 97.053 | 1 |
| records_list (recording) | latency p95 | ms | 107.029 | 107.029 | 107.029 | 1 |
| records_list (recording) | latency p99 | ms | 171.985 | 171.985 | 171.985 | 1 |
| schedule_add (after stop) | latency max | ms | 144.322 | 144.322 | 144.322 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.705 | 6.705 | 6.705 | 1 |
| schedule_add (after stop) | latency p95 | ms | 85.106 | 85.106 | 85.106 | 1 |
| schedule_add (after stop) | latency p99 | ms | 144.322 | 144.322 | 144.322 | 1 |
| schedule_add (before recording) | latency max | ms | 138.088 | 138.088 | 138.088 | 1 |
| schedule_add (before recording) | latency p50 | ms | 14.293 | 14.293 | 14.293 | 1 |
| schedule_add (before recording) | latency p95 | ms | 129.124 | 129.124 | 129.124 | 1 |
| schedule_add (before recording) | latency p99 | ms | 138.088 | 138.088 | 138.088 | 1 |
| schedule_add (recording) | latency max | ms | 663.279 | 663.279 | 663.279 | 1 |
| schedule_add (recording) | latency p50 | ms | 14.922 | 14.922 | 14.922 | 1 |
| schedule_add (recording) | latency p95 | ms | 129.062 | 129.062 | 129.062 | 1 |
| schedule_add (recording) | latency p99 | ms | 144.775 | 144.775 | 144.775 | 1 |
| whole_run | cgroup_peak | bytes | 1076158464 | 1076158464 | 1076158464 | 1 |
| whole_run | cpu_ms | ms | 135290 | 135290 | 135290 | 1 |
| whole_run | database_file_updates | count | 1359 | 1359 | 1359 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 515923968 | 515923968 | 515923968 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
