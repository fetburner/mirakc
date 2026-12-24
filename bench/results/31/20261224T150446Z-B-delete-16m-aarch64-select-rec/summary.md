# B-delete-16m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:04:46+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 140.085 | 140.085 | 140.085 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.612 | 6.612 | 6.612 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.409 | 13.409 | 13.409 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 140.085 | 140.085 | 140.085 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.532 | 2.532 | 2.532 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.361 | 1.361 | 1.361 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.857 | 1.857 | 1.857 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.532 | 2.532 | 2.532 | 1 |
| programs_by_service (recording) | latency max | ms | 9.067 | 9.067 | 9.067 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.641 | 1.641 | 1.641 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.329 | 2.329 | 2.329 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.615 | 3.615 | 3.615 | 1 |
| record_by_id (after stop) | latency max | ms | 95.963 | 95.963 | 95.963 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.252 | 8.252 | 8.252 | 1 |
| record_by_id (after stop) | latency p95 | ms | 15.215 | 15.215 | 15.215 | 1 |
| record_by_id (after stop) | latency p99 | ms | 95.963 | 95.963 | 95.963 | 1 |
| record_by_id (before recording) | latency max | ms | 45.207 | 45.207 | 45.207 | 1 |
| record_by_id (before recording) | latency p50 | ms | 4.365 | 4.365 | 4.365 | 1 |
| record_by_id (before recording) | latency p95 | ms | 6.906 | 6.906 | 6.906 | 1 |
| record_by_id (before recording) | latency p99 | ms | 45.207 | 45.207 | 45.207 | 1 |
| record_by_id (recording) | latency max | ms | 602.841 | 602.841 | 602.841 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.781 | 3.781 | 3.781 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.298 | 6.298 | 6.298 | 1 |
| record_by_id (recording) | latency p99 | ms | 113.731 | 113.731 | 113.731 | 1 |
| record_delete (recording) | latency max | ms | 340.122 | 340.122 | 340.122 | 1 |
| record_delete (recording) | latency p50 | ms | 11.691 | 11.691 | 11.691 | 1 |
| record_delete (recording) | latency p95 | ms | 134.648 | 134.648 | 134.648 | 1 |
| record_delete (recording) | latency p99 | ms | 340.122 | 340.122 | 340.122 | 1 |
| recording | cgroup_current max | bytes | 1010053120 | 1010053120 | 1010053120 | 1 |
| recording | cgroup_current p50 | bytes | 934019072 | 934019072 | 934019072 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 362.901 | 362.901 | 362.901 | 1 |
| recording | start_delay p50 | ms | 26.952 | 26.952 | 26.952 | 1 |
| recording | start_request max | ms | 344.869 | 344.869 | 344.869 | 1 |
| recording | start_request p50 | ms | 9.207 | 9.207 | 9.207 | 1 |
| recording | stop_delay max | ms | 17.478 | 17.478 | 17.478 | 1 |
| recording | stop_delay p50 | ms | -6.525 | -6.525 | -6.525 | 1 |
| recording | stop_request max | ms | 37.757 | 37.757 | 37.757 | 1 |
| recording | stop_request p50 | ms | 1.52 | 1.52 | 1.52 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 500.369 | 500.369 | 500.369 | 1 |
| records_list (after stop) | latency p50 | ms | 119.967 | 119.967 | 119.967 | 1 |
| records_list (after stop) | latency p95 | ms | 224.169 | 224.169 | 224.169 | 1 |
| records_list (after stop) | latency p99 | ms | 500.369 | 500.369 | 500.369 | 1 |
| records_list (before recording) | latency max | ms | 197.236 | 197.236 | 197.236 | 1 |
| records_list (before recording) | latency p50 | ms | 97.764 | 97.764 | 97.764 | 1 |
| records_list (before recording) | latency p95 | ms | 114.511 | 114.511 | 114.511 | 1 |
| records_list (before recording) | latency p99 | ms | 197.236 | 197.236 | 197.236 | 1 |
| records_list (recording) | latency max | ms | 736.537 | 736.537 | 736.537 | 1 |
| records_list (recording) | latency p50 | ms | 100.804 | 100.804 | 100.804 | 1 |
| records_list (recording) | latency p95 | ms | 111.407 | 111.407 | 111.407 | 1 |
| records_list (recording) | latency p99 | ms | 144.199 | 144.199 | 144.199 | 1 |
| schedule_add (after stop) | latency max | ms | 506.062 | 506.062 | 506.062 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.784 | 6.784 | 6.784 | 1 |
| schedule_add (after stop) | latency p95 | ms | 144.069 | 144.069 | 144.069 | 1 |
| schedule_add (after stop) | latency p99 | ms | 506.062 | 506.062 | 506.062 | 1 |
| schedule_add (before recording) | latency max | ms | 131.684 | 131.684 | 131.684 | 1 |
| schedule_add (before recording) | latency p50 | ms | 14.564 | 14.564 | 14.564 | 1 |
| schedule_add (before recording) | latency p95 | ms | 129.49 | 129.49 | 129.49 | 1 |
| schedule_add (before recording) | latency p99 | ms | 130.252 | 130.252 | 130.252 | 1 |
| schedule_add (recording) | latency max | ms | 736.702 | 736.702 | 736.702 | 1 |
| schedule_add (recording) | latency p50 | ms | 14.618 | 14.618 | 14.618 | 1 |
| schedule_add (recording) | latency p95 | ms | 137.274 | 137.274 | 137.274 | 1 |
| schedule_add (recording) | latency p99 | ms | 160.376 | 160.376 | 160.376 | 1 |
| whole_run | cgroup_peak | bytes | 1056743424 | 1056743424 | 1056743424 | 1 |
| whole_run | cpu_ms | ms | 140880 | 140880 | 140880 | 1 |
| whole_run | database_file_updates | count | 1530 | 1530 | 1530 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 499695616 | 499695616 | 499695616 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
