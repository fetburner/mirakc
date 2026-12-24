# B-wal-4m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T19:43:56+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 17.531 | 17.531 | 17.531 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.615 | 6.615 | 6.615 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.438 | 11.438 | 11.438 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 17.531 | 17.531 | 17.531 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.959 | 2.959 | 2.959 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.514 | 1.514 | 1.514 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.201 | 2.201 | 2.201 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.959 | 2.959 | 2.959 | 1 |
| programs_by_service (recording) | latency max | ms | 6.847 | 6.847 | 6.847 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.788 | 1.788 | 1.788 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.684 | 2.684 | 2.684 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.111 | 3.111 | 3.111 | 1 |
| record_by_id (after stop) | latency max | ms | 138.989 | 138.989 | 138.989 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.963 | 7.963 | 7.963 | 1 |
| record_by_id (after stop) | latency p95 | ms | 69.819 | 69.819 | 69.819 | 1 |
| record_by_id (after stop) | latency p99 | ms | 138.989 | 138.989 | 138.989 | 1 |
| record_by_id (before recording) | latency max | ms | 24.463 | 24.463 | 24.463 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.789 | 2.789 | 2.789 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.155 | 4.155 | 4.155 | 1 |
| record_by_id (before recording) | latency p99 | ms | 24.463 | 24.463 | 24.463 | 1 |
| record_by_id (recording) | latency max | ms | 650.167 | 650.167 | 650.167 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.001 | 3.001 | 3.001 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.27 | 4.27 | 4.27 | 1 |
| record_by_id (recording) | latency p99 | ms | 39.512 | 39.512 | 39.512 | 1 |
| record_delete (recording) | latency max | ms | 136.846 | 136.846 | 136.846 | 1 |
| record_delete (recording) | latency p50 | ms | 11.515 | 11.515 | 11.515 | 1 |
| record_delete (recording) | latency p95 | ms | 123.726 | 123.726 | 123.726 | 1 |
| record_delete (recording) | latency p99 | ms | 136.846 | 136.846 | 136.846 | 1 |
| recording | cgroup_current max | bytes | 835997696 | 835997696 | 835997696 | 1 |
| recording | cgroup_current p50 | bytes | 810500096 | 810500096 | 810500096 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639847 | 639847 | 639847 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 78.848 | 78.848 | 78.848 | 1 |
| recording | start_delay p50 | ms | 23.807 | 23.807 | 23.807 | 1 |
| recording | start_request max | ms | 136.588 | 136.588 | 136.588 | 1 |
| recording | start_request p50 | ms | 6.1 | 6.1 | 6.1 | 1 |
| recording | stop_delay max | ms | 44.754 | 44.754 | 44.754 | 1 |
| recording | stop_delay p50 | ms | -8.113 | -8.113 | -8.113 | 1 |
| recording | stop_request max | ms | 61.521 | 61.521 | 61.521 | 1 |
| recording | stop_request p50 | ms | 1.853 | 1.853 | 1.853 | 1 |
| recording | truncated_bytes max | bytes | 132 | 132 | 132 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 325.407 | 325.407 | 325.407 | 1 |
| records_list (after stop) | latency p50 | ms | 113.963 | 113.963 | 113.963 | 1 |
| records_list (after stop) | latency p95 | ms | 228.707 | 228.707 | 228.707 | 1 |
| records_list (after stop) | latency p99 | ms | 325.407 | 325.407 | 325.407 | 1 |
| records_list (before recording) | latency max | ms | 206.915 | 206.915 | 206.915 | 1 |
| records_list (before recording) | latency p50 | ms | 94.306 | 94.306 | 94.306 | 1 |
| records_list (before recording) | latency p95 | ms | 99.015 | 99.015 | 99.015 | 1 |
| records_list (before recording) | latency p99 | ms | 206.915 | 206.915 | 206.915 | 1 |
| records_list (recording) | latency max | ms | 567.499 | 567.499 | 567.499 | 1 |
| records_list (recording) | latency p50 | ms | 94.933 | 94.933 | 94.933 | 1 |
| records_list (recording) | latency p95 | ms | 100.686 | 100.686 | 100.686 | 1 |
| records_list (recording) | latency p99 | ms | 175.065 | 175.065 | 175.065 | 1 |
| schedule_add (after stop) | latency max | ms | 366.446 | 366.446 | 366.446 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.596 | 6.596 | 6.596 | 1 |
| schedule_add (after stop) | latency p95 | ms | 135.865 | 135.865 | 135.865 | 1 |
| schedule_add (after stop) | latency p99 | ms | 366.446 | 366.446 | 366.446 | 1 |
| schedule_add (before recording) | latency max | ms | 124.953 | 124.953 | 124.953 | 1 |
| schedule_add (before recording) | latency p50 | ms | 15.053 | 15.053 | 15.053 | 1 |
| schedule_add (before recording) | latency p95 | ms | 123.777 | 123.777 | 123.777 | 1 |
| schedule_add (before recording) | latency p99 | ms | 124.953 | 124.953 | 124.953 | 1 |
| schedule_add (recording) | latency max | ms | 712.172 | 712.172 | 712.172 | 1 |
| schedule_add (recording) | latency p50 | ms | 15.947 | 15.947 | 15.947 | 1 |
| schedule_add (recording) | latency p95 | ms | 130.712 | 130.712 | 130.712 | 1 |
| schedule_add (recording) | latency p99 | ms | 138.837 | 138.837 | 138.837 | 1 |
| whole_run | cgroup_peak | bytes | 892248064 | 892248064 | 892248064 | 1 |
| whole_run | cpu_ms | ms | 133160 | 133160 | 133160 | 1 |
| whole_run | database_file_updates | count | 22 | 22 | 22 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 360013824 | 360013824 | 360013824 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
