# B-wal (x86_64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:30:44+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 15.01 | 15.01 | 15.01 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.015 | 7.015 | 7.015 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 9.412 | 9.412 | 9.412 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 15.01 | 15.01 | 15.01 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.573 | 3.573 | 3.573 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.623 | 1.623 | 1.623 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.325 | 2.325 | 2.325 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.573 | 3.573 | 3.573 | 1 |
| programs_by_service (recording) | latency max | ms | 6.537 | 6.537 | 6.537 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.783 | 1.783 | 1.783 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.843 | 2.843 | 2.843 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.86 | 3.86 | 3.86 | 1 |
| record_by_id (after stop) | latency max | ms | 16.959 | 16.959 | 16.959 | 1 |
| record_by_id (after stop) | latency p50 | ms | 9.749 | 9.749 | 9.749 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.605 | 14.605 | 14.605 | 1 |
| record_by_id (after stop) | latency p99 | ms | 16.959 | 16.959 | 16.959 | 1 |
| record_by_id (before recording) | latency max | ms | 12.037 | 12.037 | 12.037 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.947 | 3.947 | 3.947 | 1 |
| record_by_id (before recording) | latency p95 | ms | 6.016 | 6.016 | 6.016 | 1 |
| record_by_id (before recording) | latency p99 | ms | 12.037 | 12.037 | 12.037 | 1 |
| record_by_id (recording) | latency max | ms | 165.759 | 165.759 | 165.759 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.885 | 3.885 | 3.885 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.377 | 5.377 | 5.377 | 1 |
| record_by_id (recording) | latency p99 | ms | 10.067 | 10.067 | 10.067 | 1 |
| record_delete (recording) | latency max | ms | 162.321 | 162.321 | 162.321 | 1 |
| record_delete (recording) | latency p50 | ms | 3.812 | 3.812 | 3.812 | 1 |
| record_delete (recording) | latency p95 | ms | 69 | 69 | 69 | 1 |
| record_delete (recording) | latency p99 | ms | 162.321 | 162.321 | 162.321 | 1 |
| recording | cgroup_current max | bytes | 1002868736 | 1002868736 | 1002868736 | 1 |
| recording | cgroup_current p50 | bytes | 916398080 | 916398080 | 916398080 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638365.5 | 638365.5 | 638365.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 113.846 | 113.846 | 113.846 | 1 |
| recording | start_delay p50 | ms | 38.582 | 38.582 | 38.582 | 1 |
| recording | start_request max | ms | 160.298 | 160.298 | 160.298 | 1 |
| recording | start_request p50 | ms | 5.32 | 5.32 | 5.32 | 1 |
| recording | stop_delay max | ms | 10.434 | 10.434 | 10.434 | 1 |
| recording | stop_delay p50 | ms | -6.82 | -6.82 | -6.82 | 1 |
| recording | stop_request max | ms | 20.662 | 20.662 | 20.662 | 1 |
| recording | stop_request p50 | ms | 0.803 | 0.803 | 0.803 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 40 | 40 | 40 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 407.662 | 407.662 | 407.662 | 1 |
| records_list (after stop) | latency p50 | ms | 140.05 | 140.05 | 140.05 | 1 |
| records_list (after stop) | latency p95 | ms | 287.472 | 287.472 | 287.472 | 1 |
| records_list (after stop) | latency p99 | ms | 407.662 | 407.662 | 407.662 | 1 |
| records_list (before recording) | latency max | ms | 259.904 | 259.904 | 259.904 | 1 |
| records_list (before recording) | latency p50 | ms | 112.68 | 112.68 | 112.68 | 1 |
| records_list (before recording) | latency p95 | ms | 128.22 | 128.22 | 128.22 | 1 |
| records_list (before recording) | latency p99 | ms | 259.904 | 259.904 | 259.904 | 1 |
| records_list (recording) | latency max | ms | 319.848 | 319.848 | 319.848 | 1 |
| records_list (recording) | latency p50 | ms | 114.531 | 114.531 | 114.531 | 1 |
| records_list (recording) | latency p95 | ms | 127.656 | 127.656 | 127.656 | 1 |
| records_list (recording) | latency p99 | ms | 169.55 | 169.55 | 169.55 | 1 |
| schedule_add (after stop) | latency max | ms | 263.113 | 263.113 | 263.113 | 1 |
| schedule_add (after stop) | latency p50 | ms | 4.506 | 4.506 | 4.506 | 1 |
| schedule_add (after stop) | latency p95 | ms | 195.008 | 195.008 | 195.008 | 1 |
| schedule_add (after stop) | latency p99 | ms | 263.113 | 263.113 | 263.113 | 1 |
| schedule_add (before recording) | latency max | ms | 212.198 | 212.198 | 212.198 | 1 |
| schedule_add (before recording) | latency p50 | ms | 1.872 | 1.872 | 1.872 | 1 |
| schedule_add (before recording) | latency p95 | ms | 20.483 | 20.483 | 20.483 | 1 |
| schedule_add (before recording) | latency p99 | ms | 26.687 | 26.687 | 26.687 | 1 |
| schedule_add (recording) | latency max | ms | 336.576 | 336.576 | 336.576 | 1 |
| schedule_add (recording) | latency p50 | ms | 1.794 | 1.794 | 1.794 | 1 |
| schedule_add (recording) | latency p95 | ms | 21.466 | 21.466 | 21.466 | 1 |
| schedule_add (recording) | latency p99 | ms | 153.768 | 153.768 | 153.768 | 1 |
| whole_run | cgroup_peak | bytes | 1043853312 | 1043853312 | 1043853312 | 1 |
| whole_run | cpu_ms | ms | 149560 | 149560 | 149560 | 1 |
| whole_run | database_file_updates | count | 29 | 29 | 29 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 487792640 | 487792640 | 487792640 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
