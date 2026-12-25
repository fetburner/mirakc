# B-delete (x86_64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:34:39+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 139.484 | 139.484 | 139.484 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.534 | 3.534 | 3.534 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 6.894 | 6.894 | 6.894 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 139.484 | 139.484 | 139.484 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.153 | 2.153 | 2.153 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.146 | 1.146 | 1.146 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.816 | 1.816 | 1.816 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.153 | 2.153 | 2.153 | 1 |
| programs_by_service (recording) | latency max | ms | 5.301 | 5.301 | 5.301 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.339 | 1.339 | 1.339 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.087 | 2.087 | 2.087 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.659 | 2.659 | 2.659 | 1 |
| record_by_id (after stop) | latency max | ms | 183.484 | 183.484 | 183.484 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.115 | 7.115 | 7.115 | 1 |
| record_by_id (after stop) | latency p95 | ms | 88.823 | 88.823 | 88.823 | 1 |
| record_by_id (after stop) | latency p99 | ms | 183.484 | 183.484 | 183.484 | 1 |
| record_by_id (before recording) | latency max | ms | 110.694 | 110.694 | 110.694 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.418 | 2.418 | 2.418 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.246 | 5.246 | 5.246 | 1 |
| record_by_id (before recording) | latency p99 | ms | 110.694 | 110.694 | 110.694 | 1 |
| record_by_id (recording) | latency max | ms | 415.622 | 415.622 | 415.622 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.677 | 2.677 | 2.677 | 1 |
| record_by_id (recording) | latency p95 | ms | 10.61 | 10.61 | 10.61 | 1 |
| record_by_id (recording) | latency p99 | ms | 133.399 | 133.399 | 133.399 | 1 |
| record_delete (recording) | latency max | ms | 493.164 | 493.164 | 493.164 | 1 |
| record_delete (recording) | latency p50 | ms | 12.974 | 12.974 | 12.974 | 1 |
| record_delete (recording) | latency p95 | ms | 149.943 | 149.943 | 149.943 | 1 |
| record_delete (recording) | latency p99 | ms | 493.164 | 493.164 | 493.164 | 1 |
| recording | cgroup_current max | bytes | 822722560 | 822722560 | 822722560 | 1 |
| recording | cgroup_current p50 | bytes | 810881024 | 810881024 | 810881024 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640021 | 640021 | 640021 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 525.685 | 525.685 | 525.685 | 1 |
| recording | start_delay p50 | ms | 27.743 | 27.743 | 27.743 | 1 |
| recording | start_request max | ms | 502.946 | 502.946 | 502.946 | 1 |
| recording | start_request p50 | ms | 8.748 | 8.748 | 8.748 | 1 |
| recording | stop_delay max | ms | 36.716 | 36.716 | 36.716 | 1 |
| recording | stop_delay p50 | ms | -4.784 | -4.784 | -4.784 | 1 |
| recording | stop_request max | ms | 55.339 | 55.339 | 55.339 | 1 |
| recording | stop_request p50 | ms | 0.321 | 0.321 | 0.321 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 132 | 132 | 132 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 367.402 | 367.402 | 367.402 | 1 |
| records_list (after stop) | latency p50 | ms | 134.223 | 134.223 | 134.223 | 1 |
| records_list (after stop) | latency p95 | ms | 267.519 | 267.519 | 267.519 | 1 |
| records_list (after stop) | latency p99 | ms | 367.402 | 367.402 | 367.402 | 1 |
| records_list (before recording) | latency max | ms | 230.427 | 230.427 | 230.427 | 1 |
| records_list (before recording) | latency p50 | ms | 110.351 | 110.351 | 110.351 | 1 |
| records_list (before recording) | latency p95 | ms | 116.549 | 116.549 | 116.549 | 1 |
| records_list (before recording) | latency p99 | ms | 230.427 | 230.427 | 230.427 | 1 |
| records_list (recording) | latency max | ms | 794.778 | 794.778 | 794.778 | 1 |
| records_list (recording) | latency p50 | ms | 113.853 | 113.853 | 113.853 | 1 |
| records_list (recording) | latency p95 | ms | 138.513 | 138.513 | 138.513 | 1 |
| records_list (recording) | latency p99 | ms | 281.633 | 281.633 | 281.633 | 1 |
| schedule_add (after stop) | latency max | ms | 309.312 | 309.312 | 309.312 | 1 |
| schedule_add (after stop) | latency p50 | ms | 8.705 | 8.705 | 8.705 | 1 |
| schedule_add (after stop) | latency p95 | ms | 233.725 | 233.725 | 233.725 | 1 |
| schedule_add (after stop) | latency p99 | ms | 309.312 | 309.312 | 309.312 | 1 |
| schedule_add (before recording) | latency max | ms | 186.685 | 186.685 | 186.685 | 1 |
| schedule_add (before recording) | latency p50 | ms | 2.417 | 2.417 | 2.417 | 1 |
| schedule_add (before recording) | latency p95 | ms | 27.418 | 27.418 | 27.418 | 1 |
| schedule_add (before recording) | latency p99 | ms | 152.655 | 152.655 | 152.655 | 1 |
| schedule_add (recording) | latency max | ms | 674.211 | 674.211 | 674.211 | 1 |
| schedule_add (recording) | latency p50 | ms | 2.75 | 2.75 | 2.75 | 1 |
| schedule_add (recording) | latency p95 | ms | 142.259 | 142.259 | 142.259 | 1 |
| schedule_add (recording) | latency p99 | ms | 258.727 | 258.727 | 258.727 | 1 |
| whole_run | cgroup_peak | bytes | 887894016 | 887894016 | 887894016 | 1 |
| whole_run | cpu_ms | ms | 140910 | 140910 | 140910 | 1 |
| whole_run | database_file_updates | count | 1605 | 1605 | 1605 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 318898176 | 318898176 | 318898176 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
