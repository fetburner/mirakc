# B-wal (x86_64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:26:52+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 22.263 | 22.263 | 22.263 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 9.172 | 9.172 | 9.172 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 19.077 | 19.077 | 19.077 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 22.263 | 22.263 | 22.263 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.822 | 3.822 | 3.822 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.624 | 1.624 | 1.624 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.764 | 2.764 | 2.764 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.822 | 3.822 | 3.822 | 1 |
| programs_by_service (recording) | latency max | ms | 11.276 | 11.276 | 11.276 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.997 | 1.997 | 1.997 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.645 | 3.645 | 3.645 | 1 |
| programs_by_service (recording) | latency p99 | ms | 5.525 | 5.525 | 5.525 | 1 |
| record_by_id (after stop) | latency max | ms | 29.196 | 29.196 | 29.196 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.792 | 10.792 | 10.792 | 1 |
| record_by_id (after stop) | latency p95 | ms | 18.91 | 18.91 | 18.91 | 1 |
| record_by_id (after stop) | latency p99 | ms | 29.196 | 29.196 | 29.196 | 1 |
| record_by_id (before recording) | latency max | ms | 30.1 | 30.1 | 30.1 | 1 |
| record_by_id (before recording) | latency p50 | ms | 4.856 | 4.856 | 4.856 | 1 |
| record_by_id (before recording) | latency p95 | ms | 7.335 | 7.335 | 7.335 | 1 |
| record_by_id (before recording) | latency p99 | ms | 30.1 | 30.1 | 30.1 | 1 |
| record_by_id (recording) | latency max | ms | 79.675 | 79.675 | 79.675 | 1 |
| record_by_id (recording) | latency p50 | ms | 5.416 | 5.416 | 5.416 | 1 |
| record_by_id (recording) | latency p95 | ms | 7.892 | 7.892 | 7.892 | 1 |
| record_by_id (recording) | latency p99 | ms | 51.62 | 51.62 | 51.62 | 1 |
| record_delete (recording) | latency max | ms | 67.07 | 67.07 | 67.07 | 1 |
| record_delete (recording) | latency p50 | ms | 12.594 | 12.594 | 12.594 | 1 |
| record_delete (recording) | latency p95 | ms | 42.609 | 42.609 | 42.609 | 1 |
| record_delete (recording) | latency p99 | ms | 67.07 | 67.07 | 67.07 | 1 |
| recording | cgroup_current max | bytes | 1004216320 | 1004216320 | 1004216320 | 1 |
| recording | cgroup_current p50 | bytes | 969609216 | 969609216 | 969609216 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639847 | 639847 | 639847 | 1 |
| recording | packets p50 | packets | 638888.5 | 638888.5 | 638888.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 106.483 | 106.483 | 106.483 | 1 |
| recording | start_delay p50 | ms | 42.402 | 42.402 | 42.402 | 1 |
| recording | start_request max | ms | 186.417 | 186.417 | 186.417 | 1 |
| recording | start_request p50 | ms | 7.417 | 7.417 | 7.417 | 1 |
| recording | stop_delay max | ms | 15.336 | 15.336 | 15.336 | 1 |
| recording | stop_delay p50 | ms | -6.072 | -6.072 | -6.072 | 1 |
| recording | stop_request max | ms | 34.189 | 34.189 | 34.189 | 1 |
| recording | stop_request p50 | ms | 0.772 | 0.772 | 0.772 | 1 |
| recording | truncated_bytes max | bytes | 172 | 172 | 172 | 1 |
| recording | truncated_bytes p50 | bytes | 104 | 104 | 104 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 372.002 | 372.002 | 372.002 | 1 |
| records_list (after stop) | latency p50 | ms | 170.769 | 170.769 | 170.769 | 1 |
| records_list (after stop) | latency p95 | ms | 360.144 | 360.144 | 360.144 | 1 |
| records_list (after stop) | latency p99 | ms | 372.002 | 372.002 | 372.002 | 1 |
| records_list (before recording) | latency max | ms | 278.452 | 278.452 | 278.452 | 1 |
| records_list (before recording) | latency p50 | ms | 142.299 | 142.299 | 142.299 | 1 |
| records_list (before recording) | latency p95 | ms | 164.088 | 164.088 | 164.088 | 1 |
| records_list (before recording) | latency p99 | ms | 278.452 | 278.452 | 278.452 | 1 |
| records_list (recording) | latency max | ms | 300.093 | 300.093 | 300.093 | 1 |
| records_list (recording) | latency p50 | ms | 144.716 | 144.716 | 144.716 | 1 |
| records_list (recording) | latency p95 | ms | 158.512 | 158.512 | 158.512 | 1 |
| records_list (recording) | latency p99 | ms | 209.386 | 209.386 | 209.386 | 1 |
| schedule_add (after stop) | latency max | ms | 257.982 | 257.982 | 257.982 | 1 |
| schedule_add (after stop) | latency p50 | ms | 16.014 | 16.014 | 16.014 | 1 |
| schedule_add (after stop) | latency p95 | ms | 96.475 | 96.475 | 96.475 | 1 |
| schedule_add (after stop) | latency p99 | ms | 257.982 | 257.982 | 257.982 | 1 |
| schedule_add (before recording) | latency max | ms | 243.681 | 243.681 | 243.681 | 1 |
| schedule_add (before recording) | latency p50 | ms | 3.649 | 3.649 | 3.649 | 1 |
| schedule_add (before recording) | latency p95 | ms | 7.801 | 7.801 | 7.801 | 1 |
| schedule_add (before recording) | latency p99 | ms | 77.901 | 77.901 | 77.901 | 1 |
| schedule_add (recording) | latency max | ms | 303.331 | 303.331 | 303.331 | 1 |
| schedule_add (recording) | latency p50 | ms | 6.152 | 6.152 | 6.152 | 1 |
| schedule_add (recording) | latency p95 | ms | 34.018 | 34.018 | 34.018 | 1 |
| schedule_add (recording) | latency p99 | ms | 70.353 | 70.353 | 70.353 | 1 |
| whole_run | cgroup_peak | bytes | 1053188096 | 1053188096 | 1053188096 | 1 |
| whole_run | cpu_ms | ms | 159560 | 159560 | 159560 | 1 |
| whole_run | database_file_updates | count | 31 | 31 | 31 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 534396928 | 534396928 | 534396928 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
