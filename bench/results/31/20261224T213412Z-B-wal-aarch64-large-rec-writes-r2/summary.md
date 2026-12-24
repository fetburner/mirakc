# B-wal (aarch64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:34:12+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 13.535 | 13.535 | 13.535 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.536 | 6.536 | 6.536 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.54 | 11.54 | 11.54 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 13.535 | 13.535 | 13.535 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.929 | 2.929 | 2.929 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.504 | 1.504 | 1.504 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.18 | 2.18 | 2.18 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.929 | 2.929 | 2.929 | 1 |
| programs_by_service (recording) | latency max | ms | 7.022 | 7.022 | 7.022 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.773 | 1.773 | 1.773 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.657 | 2.657 | 2.657 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.271 | 3.271 | 3.271 | 1 |
| record_by_id (after stop) | latency max | ms | 409.788 | 409.788 | 409.788 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.182 | 8.182 | 8.182 | 1 |
| record_by_id (after stop) | latency p95 | ms | 15.16 | 15.16 | 15.16 | 1 |
| record_by_id (after stop) | latency p99 | ms | 409.788 | 409.788 | 409.788 | 1 |
| record_by_id (before recording) | latency max | ms | 32.461 | 32.461 | 32.461 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.032 | 3.032 | 3.032 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.366 | 4.366 | 4.366 | 1 |
| record_by_id (before recording) | latency p99 | ms | 32.461 | 32.461 | 32.461 | 1 |
| record_by_id (recording) | latency max | ms | 768.865 | 768.865 | 768.865 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.015 | 3.015 | 3.015 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.218 | 4.218 | 4.218 | 1 |
| record_by_id (recording) | latency p99 | ms | 53.83 | 53.83 | 53.83 | 1 |
| record_delete (recording) | latency max | ms | 251.447 | 251.447 | 251.447 | 1 |
| record_delete (recording) | latency p50 | ms | 11.718 | 11.718 | 11.718 | 1 |
| record_delete (recording) | latency p95 | ms | 129.275 | 129.275 | 129.275 | 1 |
| record_delete (recording) | latency p99 | ms | 251.447 | 251.447 | 251.447 | 1 |
| recording | cgroup_current max | bytes | 827293696 | 827293696 | 827293696 | 1 |
| recording | cgroup_current p50 | bytes | 810086400 | 810086400 | 810086400 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 100.893 | 100.893 | 100.893 | 1 |
| recording | start_delay p50 | ms | 25.7 | 25.7 | 25.7 | 1 |
| recording | start_request max | ms | 81.063 | 81.063 | 81.063 | 1 |
| recording | start_request p50 | ms | 5.178 | 5.178 | 5.178 | 1 |
| recording | stop_delay max | ms | 120.654 | 120.654 | 120.654 | 1 |
| recording | stop_delay p50 | ms | -4.077 | -4.077 | -4.077 | 1 |
| recording | stop_request max | ms | 132.72 | 132.72 | 132.72 | 1 |
| recording | stop_request p50 | ms | 1.171 | 1.171 | 1.171 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 104 | 104 | 104 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 243.341 | 243.341 | 243.341 | 1 |
| records_list (after stop) | latency p50 | ms | 115.498 | 115.498 | 115.498 | 1 |
| records_list (after stop) | latency p95 | ms | 156.302 | 156.302 | 156.302 | 1 |
| records_list (after stop) | latency p99 | ms | 243.341 | 243.341 | 243.341 | 1 |
| records_list (before recording) | latency max | ms | 209.756 | 209.756 | 209.756 | 1 |
| records_list (before recording) | latency p50 | ms | 96.569 | 96.569 | 96.569 | 1 |
| records_list (before recording) | latency p95 | ms | 104.11 | 104.11 | 104.11 | 1 |
| records_list (before recording) | latency p99 | ms | 209.756 | 209.756 | 209.756 | 1 |
| records_list (recording) | latency max | ms | 674.623 | 674.623 | 674.623 | 1 |
| records_list (recording) | latency p50 | ms | 96.787 | 96.787 | 96.787 | 1 |
| records_list (recording) | latency p95 | ms | 100.989 | 100.989 | 100.989 | 1 |
| records_list (recording) | latency p99 | ms | 151.444 | 151.444 | 151.444 | 1 |
| schedule_add (after stop) | latency max | ms | 423.298 | 423.298 | 423.298 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.63 | 6.63 | 6.63 | 1 |
| schedule_add (after stop) | latency p95 | ms | 125.191 | 125.191 | 125.191 | 1 |
| schedule_add (after stop) | latency p99 | ms | 423.298 | 423.298 | 423.298 | 1 |
| schedule_add (before recording) | latency max | ms | 137.412 | 137.412 | 137.412 | 1 |
| schedule_add (before recording) | latency p50 | ms | 15.798 | 15.798 | 15.798 | 1 |
| schedule_add (before recording) | latency p95 | ms | 130.432 | 130.432 | 130.432 | 1 |
| schedule_add (before recording) | latency p99 | ms | 137.412 | 137.412 | 137.412 | 1 |
| schedule_add (recording) | latency max | ms | 904.635 | 904.635 | 904.635 | 1 |
| schedule_add (recording) | latency p50 | ms | 16.288 | 16.288 | 16.288 | 1 |
| schedule_add (recording) | latency p95 | ms | 133.18 | 133.18 | 133.18 | 1 |
| schedule_add (recording) | latency p99 | ms | 141.904 | 141.904 | 141.904 | 1 |
| whole_run | cgroup_peak | bytes | 880336896 | 880336896 | 880336896 | 1 |
| whole_run | cpu_ms | ms | 134310 | 134310 | 134310 | 1 |
| whole_run | database_file_updates | count | 25 | 25 | 25 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 314605568 | 314605568 | 314605568 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
