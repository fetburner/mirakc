# B-delete (x86_64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:40:06+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 178.096 | 178.096 | 178.096 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 9.069 | 9.069 | 9.069 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 18.479 | 18.479 | 18.479 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 178.096 | 178.096 | 178.096 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.385 | 4.385 | 4.385 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.416 | 1.416 | 1.416 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.827 | 2.827 | 2.827 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.385 | 4.385 | 4.385 | 1 |
| programs_by_service (recording) | latency max | ms | 64.942 | 64.942 | 64.942 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.006 | 2.006 | 2.006 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.384 | 3.384 | 3.384 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.714 | 4.714 | 4.714 | 1 |
| record_by_id (after stop) | latency max | ms | 223.475 | 223.475 | 223.475 | 1 |
| record_by_id (after stop) | latency p50 | ms | 11.288 | 11.288 | 11.288 | 1 |
| record_by_id (after stop) | latency p95 | ms | 39.264 | 39.264 | 39.264 | 1 |
| record_by_id (after stop) | latency p99 | ms | 223.475 | 223.475 | 223.475 | 1 |
| record_by_id (before recording) | latency max | ms | 16.556 | 16.556 | 16.556 | 1 |
| record_by_id (before recording) | latency p50 | ms | 4.254 | 4.254 | 4.254 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.907 | 5.907 | 5.907 | 1 |
| record_by_id (before recording) | latency p99 | ms | 16.556 | 16.556 | 16.556 | 1 |
| record_by_id (recording) | latency max | ms | 161.958 | 161.958 | 161.958 | 1 |
| record_by_id (recording) | latency p50 | ms | 5.009 | 5.009 | 5.009 | 1 |
| record_by_id (recording) | latency p95 | ms | 7.862 | 7.862 | 7.862 | 1 |
| record_by_id (recording) | latency p99 | ms | 28.012 | 28.012 | 28.012 | 1 |
| record_delete (recording) | latency max | ms | 165.164 | 165.164 | 165.164 | 1 |
| record_delete (recording) | latency p50 | ms | 7.73 | 7.73 | 7.73 | 1 |
| record_delete (recording) | latency p95 | ms | 61.508 | 61.508 | 61.508 | 1 |
| record_delete (recording) | latency p99 | ms | 165.164 | 165.164 | 165.164 | 1 |
| recording | cgroup_current max | bytes | 997122048 | 997122048 | 997122048 | 1 |
| recording | cgroup_current p50 | bytes | 971108352 | 971108352 | 971108352 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638453 | 638453 | 638453 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 84.007 | 84.007 | 84.007 | 1 |
| recording | start_delay p50 | ms | 38.866 | 38.866 | 38.866 | 1 |
| recording | start_request max | ms | 168.492 | 168.492 | 168.492 | 1 |
| recording | start_request p50 | ms | 8.657 | 8.657 | 8.657 | 1 |
| recording | stop_delay max | ms | 51.943 | 51.943 | 51.943 | 1 |
| recording | stop_delay p50 | ms | -4.423 | -4.423 | -4.423 | 1 |
| recording | stop_request max | ms | 56.955 | 56.955 | 56.955 | 1 |
| recording | stop_request p50 | ms | 1.775 | 1.775 | 1.775 | 1 |
| recording | truncated_bytes max | bytes | 112 | 112 | 112 | 1 |
| recording | truncated_bytes p50 | bytes | 60 | 60 | 60 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 421.07 | 421.07 | 421.07 | 1 |
| records_list (after stop) | latency p50 | ms | 166.262 | 166.262 | 166.262 | 1 |
| records_list (after stop) | latency p95 | ms | 362.714 | 362.714 | 362.714 | 1 |
| records_list (after stop) | latency p99 | ms | 421.07 | 421.07 | 421.07 | 1 |
| records_list (before recording) | latency max | ms | 266.7 | 266.7 | 266.7 | 1 |
| records_list (before recording) | latency p50 | ms | 138.321 | 138.321 | 138.321 | 1 |
| records_list (before recording) | latency p95 | ms | 169.596 | 169.596 | 169.596 | 1 |
| records_list (before recording) | latency p99 | ms | 266.7 | 266.7 | 266.7 | 1 |
| records_list (recording) | latency max | ms | 510.557 | 510.557 | 510.557 | 1 |
| records_list (recording) | latency p50 | ms | 141.686 | 141.686 | 141.686 | 1 |
| records_list (recording) | latency p95 | ms | 155.679 | 155.679 | 155.679 | 1 |
| records_list (recording) | latency p99 | ms | 198.435 | 198.435 | 198.435 | 1 |
| schedule_add (after stop) | latency max | ms | 304.94 | 304.94 | 304.94 | 1 |
| schedule_add (after stop) | latency p50 | ms | 15.224 | 15.224 | 15.224 | 1 |
| schedule_add (after stop) | latency p95 | ms | 255.29 | 255.29 | 255.29 | 1 |
| schedule_add (after stop) | latency p99 | ms | 304.94 | 304.94 | 304.94 | 1 |
| schedule_add (before recording) | latency max | ms | 273.656 | 273.656 | 273.656 | 1 |
| schedule_add (before recording) | latency p50 | ms | 2.433 | 2.433 | 2.433 | 1 |
| schedule_add (before recording) | latency p95 | ms | 27.317 | 27.317 | 27.317 | 1 |
| schedule_add (before recording) | latency p99 | ms | 155.729 | 155.729 | 155.729 | 1 |
| schedule_add (recording) | latency max | ms | 365.265 | 365.265 | 365.265 | 1 |
| schedule_add (recording) | latency p50 | ms | 4.897 | 4.897 | 4.897 | 1 |
| schedule_add (recording) | latency p95 | ms | 10.873 | 10.873 | 10.873 | 1 |
| schedule_add (recording) | latency p99 | ms | 77.621 | 77.621 | 77.621 | 1 |
| whole_run | cgroup_peak | bytes | 1030225920 | 1030225920 | 1030225920 | 1 |
| whole_run | cpu_ms | ms | 160920 | 160920 | 160920 | 1 |
| whole_run | database_file_updates | count | 1763 | 1763 | 1763 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 483835904 | 483835904 | 483835904 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
