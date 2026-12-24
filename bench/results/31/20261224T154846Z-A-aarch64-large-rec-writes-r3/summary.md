# A (aarch64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:48:46+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.301 | 10.301 | 10.301 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.417 | 3.417 | 3.417 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 8.825 | 8.825 | 8.825 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.301 | 10.301 | 10.301 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.644 | 2.644 | 2.644 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.625 | 1.625 | 1.625 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.555 | 2.555 | 2.555 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.644 | 2.644 | 2.644 | 1 |
| programs_by_service (recording) | latency max | ms | 13.204 | 13.204 | 13.204 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.931 | 1.931 | 1.931 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.602 | 2.602 | 2.602 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.429 | 3.429 | 3.429 | 1 |
| record_by_id (after stop) | latency max | ms | 517.202 | 517.202 | 517.202 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.839 | 8.839 | 8.839 | 1 |
| record_by_id (after stop) | latency p95 | ms | 420.014 | 420.014 | 420.014 | 1 |
| record_by_id (after stop) | latency p99 | ms | 517.202 | 517.202 | 517.202 | 1 |
| record_by_id (before recording) | latency max | ms | 316.756 | 316.756 | 316.756 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.378 | 2.378 | 2.378 | 1 |
| record_by_id (before recording) | latency p95 | ms | 56.653 | 56.653 | 56.653 | 1 |
| record_by_id (before recording) | latency p99 | ms | 316.756 | 316.756 | 316.756 | 1 |
| record_by_id (recording) | latency max | ms | 547.266 | 547.266 | 547.266 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.653 | 2.653 | 2.653 | 1 |
| record_by_id (recording) | latency p95 | ms | 207.08 | 207.08 | 207.08 | 1 |
| record_by_id (recording) | latency p99 | ms | 332.905 | 332.905 | 332.905 | 1 |
| record_delete (recording) | latency max | ms | 584.967 | 584.967 | 584.967 | 1 |
| record_delete (recording) | latency p50 | ms | 14.792 | 14.792 | 14.792 | 1 |
| record_delete (recording) | latency p95 | ms | 413.823 | 413.823 | 413.823 | 1 |
| record_delete (recording) | latency p99 | ms | 584.967 | 584.967 | 584.967 | 1 |
| recording | cgroup_current max | bytes | 835756032 | 835756032 | 835756032 | 1 |
| recording | cgroup_current p50 | bytes | 823869440 | 823869440 | 823869440 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644204 | 644204 | 644204 | 1 |
| recording | packets p50 | packets | 639847 | 639847 | 639847 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 569.215 | 569.215 | 569.215 | 1 |
| recording | start_delay p50 | ms | 31.083 | 31.083 | 31.083 | 1 |
| recording | start_request max | ms | 764.388 | 764.388 | 764.388 | 1 |
| recording | start_request p50 | ms | 24.02 | 24.02 | 24.02 | 1 |
| recording | stop_delay max | ms | 316.142 | 316.142 | 316.142 | 1 |
| recording | stop_delay p50 | ms | -1.322 | -1.322 | -1.322 | 1 |
| recording | stop_request max | ms | 333.81 | 333.81 | 333.81 | 1 |
| recording | stop_request p50 | ms | 9.264 | 9.264 | 9.264 | 1 |
| recording | truncated_bytes max | bytes | 180 | 180 | 180 | 1 |
| recording | truncated_bytes p50 | bytes | 110 | 110 | 110 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 961.899 | 961.899 | 961.899 | 1 |
| records_list (after stop) | latency p50 | ms | 465.258 | 465.258 | 465.258 | 1 |
| records_list (after stop) | latency p95 | ms | 911.196 | 911.196 | 911.196 | 1 |
| records_list (after stop) | latency p99 | ms | 961.899 | 961.899 | 961.899 | 1 |
| records_list (before recording) | latency max | ms | 512.423 | 512.423 | 512.423 | 1 |
| records_list (before recording) | latency p50 | ms | 432.642 | 432.642 | 432.642 | 1 |
| records_list (before recording) | latency p95 | ms | 487.903 | 487.903 | 487.903 | 1 |
| records_list (before recording) | latency p99 | ms | 512.423 | 512.423 | 512.423 | 1 |
| records_list (recording) | latency max | ms | 1002.186 | 1002.186 | 1002.186 | 1 |
| records_list (recording) | latency p50 | ms | 463.334 | 463.334 | 463.334 | 1 |
| records_list (recording) | latency p95 | ms | 564.853 | 564.853 | 564.853 | 1 |
| records_list (recording) | latency p99 | ms | 623.212 | 623.212 | 623.212 | 1 |
| schedule_add (after stop) | latency max | ms | 863.61 | 863.61 | 863.61 | 1 |
| schedule_add (after stop) | latency p50 | ms | 261.789 | 261.789 | 261.789 | 1 |
| schedule_add (after stop) | latency p95 | ms | 633.619 | 633.619 | 633.619 | 1 |
| schedule_add (after stop) | latency p99 | ms | 863.61 | 863.61 | 863.61 | 1 |
| schedule_add (before recording) | latency max | ms | 509.778 | 509.778 | 509.778 | 1 |
| schedule_add (before recording) | latency p50 | ms | 209.195 | 209.195 | 209.195 | 1 |
| schedule_add (before recording) | latency p95 | ms | 308.099 | 308.099 | 308.099 | 1 |
| schedule_add (before recording) | latency p99 | ms | 509.778 | 509.778 | 509.778 | 1 |
| schedule_add (recording) | latency max | ms | 959.914 | 959.914 | 959.914 | 1 |
| schedule_add (recording) | latency p50 | ms | 258.303 | 258.303 | 258.303 | 1 |
| schedule_add (recording) | latency p95 | ms | 336.441 | 336.441 | 336.441 | 1 |
| schedule_add (recording) | latency p99 | ms | 723.762 | 723.762 | 723.762 | 1 |
| whole_run | cgroup_peak | bytes | 886800384 | 886800384 | 886800384 | 1 |
| whole_run | cpu_ms | ms | 272220 | 272220 | 272220 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 298754048 | 298754048 | 298754048 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
