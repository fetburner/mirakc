# B-delete (aarch64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:54:08+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 128.784 | 128.784 | 128.784 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.281 | 6.281 | 6.281 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.102 | 10.102 | 10.102 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 128.784 | 128.784 | 128.784 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.909 | 2.909 | 2.909 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.36 | 1.36 | 1.36 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.918 | 1.918 | 1.918 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.909 | 2.909 | 2.909 | 1 |
| programs_by_service (recording) | latency max | ms | 6.182 | 6.182 | 6.182 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.687 | 1.687 | 1.687 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.469 | 2.469 | 2.469 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.942 | 2.942 | 2.942 | 1 |
| record_by_id (after stop) | latency max | ms | 503.602 | 503.602 | 503.602 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.699 | 8.699 | 8.699 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.391 | 14.391 | 14.391 | 1 |
| record_by_id (after stop) | latency p99 | ms | 503.602 | 503.602 | 503.602 | 1 |
| record_by_id (before recording) | latency max | ms | 67.38 | 67.38 | 67.38 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.106 | 3.106 | 3.106 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.236 | 5.236 | 5.236 | 1 |
| record_by_id (before recording) | latency p99 | ms | 67.38 | 67.38 | 67.38 | 1 |
| record_by_id (recording) | latency max | ms | 582.374 | 582.374 | 582.374 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.06 | 3.06 | 3.06 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.143 | 5.143 | 5.143 | 1 |
| record_by_id (recording) | latency p99 | ms | 46.972 | 46.972 | 46.972 | 1 |
| record_delete (recording) | latency max | ms | 411.416 | 411.416 | 411.416 | 1 |
| record_delete (recording) | latency p50 | ms | 12.362 | 12.362 | 12.362 | 1 |
| record_delete (recording) | latency p95 | ms | 124.175 | 124.175 | 124.175 | 1 |
| record_delete (recording) | latency p99 | ms | 411.416 | 411.416 | 411.416 | 1 |
| recording | cgroup_current max | bytes | 879611904 | 879611904 | 879611904 | 1 |
| recording | cgroup_current p50 | bytes | 877031424 | 877031424 | 877031424 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639498 | 639498 | 639498 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 433.451 | 433.451 | 433.451 | 1 |
| recording | start_delay p50 | ms | 25.703 | 25.703 | 25.703 | 1 |
| recording | start_request max | ms | 414.674 | 414.674 | 414.674 | 1 |
| recording | start_request p50 | ms | 11.203 | 11.203 | 11.203 | 1 |
| recording | stop_delay max | ms | 1.57 | 1.57 | 1.57 | 1 |
| recording | stop_delay p50 | ms | -8.304 | -8.304 | -8.304 | 1 |
| recording | stop_request max | ms | 18.221 | 18.221 | 18.221 | 1 |
| recording | stop_request p50 | ms | 2.233 | 2.233 | 2.233 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 142 | 142 | 142 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 440.654 | 440.654 | 440.654 | 1 |
| records_list (after stop) | latency p50 | ms | 108.74 | 108.74 | 108.74 | 1 |
| records_list (after stop) | latency p95 | ms | 169.603 | 169.603 | 169.603 | 1 |
| records_list (after stop) | latency p99 | ms | 440.654 | 440.654 | 440.654 | 1 |
| records_list (before recording) | latency max | ms | 208.498 | 208.498 | 208.498 | 1 |
| records_list (before recording) | latency p50 | ms | 94.758 | 94.758 | 94.758 | 1 |
| records_list (before recording) | latency p95 | ms | 98.618 | 98.618 | 98.618 | 1 |
| records_list (before recording) | latency p99 | ms | 208.498 | 208.498 | 208.498 | 1 |
| records_list (recording) | latency max | ms | 684.948 | 684.948 | 684.948 | 1 |
| records_list (recording) | latency p50 | ms | 94.102 | 94.102 | 94.102 | 1 |
| records_list (recording) | latency p95 | ms | 97.272 | 97.272 | 97.272 | 1 |
| records_list (recording) | latency p99 | ms | 176.838 | 176.838 | 176.838 | 1 |
| schedule_add (after stop) | latency max | ms | 659.816 | 659.816 | 659.816 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.484 | 6.484 | 6.484 | 1 |
| schedule_add (after stop) | latency p95 | ms | 82.77 | 82.77 | 82.77 | 1 |
| schedule_add (after stop) | latency p99 | ms | 659.816 | 659.816 | 659.816 | 1 |
| schedule_add (before recording) | latency max | ms | 124.672 | 124.672 | 124.672 | 1 |
| schedule_add (before recording) | latency p50 | ms | 14.441 | 14.441 | 14.441 | 1 |
| schedule_add (before recording) | latency p95 | ms | 38.777 | 38.777 | 38.777 | 1 |
| schedule_add (before recording) | latency p99 | ms | 124.672 | 124.672 | 124.672 | 1 |
| schedule_add (recording) | latency max | ms | 738.201 | 738.201 | 738.201 | 1 |
| schedule_add (recording) | latency p50 | ms | 14.441 | 14.441 | 14.441 | 1 |
| schedule_add (recording) | latency p95 | ms | 123.765 | 123.765 | 123.765 | 1 |
| schedule_add (recording) | latency p99 | ms | 139.939 | 139.939 | 139.939 | 1 |
| whole_run | cgroup_peak | bytes | 930242560 | 930242560 | 930242560 | 1 |
| whole_run | cpu_ms | ms | 131380 | 131380 | 131380 | 1 |
| whole_run | database_file_updates | count | 1253 | 1253 | 1253 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 360935424 | 360935424 | 360935424 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
