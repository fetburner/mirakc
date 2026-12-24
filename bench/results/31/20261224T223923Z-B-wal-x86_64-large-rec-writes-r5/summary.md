# B-wal (x86_64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T22:39:23+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 183.869 | 183.869 | 183.869 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 7.674 | 7.674 | 7.674 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 13.971 | 13.971 | 13.971 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 183.869 | 183.869 | 183.869 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.039 | 4.039 | 4.039 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.369 | 1.369 | 1.369 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.776 | 2.776 | 2.776 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.039 | 4.039 | 4.039 | 1 |
| programs_by_service (recording) | latency max | ms | 7.012 | 7.012 | 7.012 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.773 | 1.773 | 1.773 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.25 | 3.25 | 3.25 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.005 | 4.005 | 4.005 | 1 |
| record_by_id (after stop) | latency max | ms | 91.217 | 91.217 | 91.217 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.566 | 10.566 | 10.566 | 1 |
| record_by_id (after stop) | latency p95 | ms | 16.546 | 16.546 | 16.546 | 1 |
| record_by_id (after stop) | latency p99 | ms | 91.217 | 91.217 | 91.217 | 1 |
| record_by_id (before recording) | latency max | ms | 5.862 | 5.862 | 5.862 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.261 | 3.261 | 3.261 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.446 | 5.446 | 5.446 | 1 |
| record_by_id (before recording) | latency p99 | ms | 5.862 | 5.862 | 5.862 | 1 |
| record_by_id (recording) | latency max | ms | 396.167 | 396.167 | 396.167 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.736 | 3.736 | 3.736 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.685 | 5.685 | 5.685 | 1 |
| record_by_id (recording) | latency p99 | ms | 13.551 | 13.551 | 13.551 | 1 |
| record_delete (recording) | latency max | ms | 176.866 | 176.866 | 176.866 | 1 |
| record_delete (recording) | latency p50 | ms | 10.361 | 10.361 | 10.361 | 1 |
| record_delete (recording) | latency p95 | ms | 105.052 | 105.052 | 105.052 | 1 |
| record_delete (recording) | latency p99 | ms | 176.866 | 176.866 | 176.866 | 1 |
| recording | cgroup_current max | bytes | 850964480 | 850964480 | 850964480 | 1 |
| recording | cgroup_current p50 | bytes | 821784576 | 821784576 | 821784576 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639847 | 639847 | 639847 | 1 |
| recording | packets p50 | packets | 638104 | 638104 | 638104 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 48.135 | 48.135 | 48.135 | 1 |
| recording | start_delay p50 | ms | 34.465 | 34.465 | 34.465 | 1 |
| recording | start_request max | ms | 178.903 | 178.903 | 178.903 | 1 |
| recording | start_request p50 | ms | 4.502 | 4.502 | 4.502 | 1 |
| recording | stop_delay max | ms | 1.851 | 1.851 | 1.851 | 1 |
| recording | stop_delay p50 | ms | -11.888 | -11.888 | -11.888 | 1 |
| recording | stop_request max | ms | 21.456 | 21.456 | 21.456 | 1 |
| recording | stop_request p50 | ms | 0.361 | 0.361 | 0.361 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 423.684 | 423.684 | 423.684 | 1 |
| records_list (after stop) | latency p50 | ms | 170.731 | 170.731 | 170.731 | 1 |
| records_list (after stop) | latency p95 | ms | 323.408 | 323.408 | 323.408 | 1 |
| records_list (after stop) | latency p99 | ms | 423.684 | 423.684 | 423.684 | 1 |
| records_list (before recording) | latency max | ms | 272.877 | 272.877 | 272.877 | 1 |
| records_list (before recording) | latency p50 | ms | 136.498 | 136.498 | 136.498 | 1 |
| records_list (before recording) | latency p95 | ms | 185.575 | 185.575 | 185.575 | 1 |
| records_list (before recording) | latency p99 | ms | 272.877 | 272.877 | 272.877 | 1 |
| records_list (recording) | latency max | ms | 297.534 | 297.534 | 297.534 | 1 |
| records_list (recording) | latency p50 | ms | 140.641 | 140.641 | 140.641 | 1 |
| records_list (recording) | latency p95 | ms | 148.397 | 148.397 | 148.397 | 1 |
| records_list (recording) | latency p99 | ms | 196.988 | 196.988 | 196.988 | 1 |
| schedule_add (after stop) | latency max | ms | 311.371 | 311.371 | 311.371 | 1 |
| schedule_add (after stop) | latency p50 | ms | 12.955 | 12.955 | 12.955 | 1 |
| schedule_add (after stop) | latency p95 | ms | 104.527 | 104.527 | 104.527 | 1 |
| schedule_add (after stop) | latency p99 | ms | 311.371 | 311.371 | 311.371 | 1 |
| schedule_add (before recording) | latency max | ms | 162.875 | 162.875 | 162.875 | 1 |
| schedule_add (before recording) | latency p50 | ms | 1.499 | 1.499 | 1.499 | 1 |
| schedule_add (before recording) | latency p95 | ms | 145.508 | 145.508 | 145.508 | 1 |
| schedule_add (before recording) | latency p99 | ms | 162.309 | 162.309 | 162.309 | 1 |
| schedule_add (recording) | latency max | ms | 429.715 | 429.715 | 429.715 | 1 |
| schedule_add (recording) | latency p50 | ms | 2.558 | 2.558 | 2.558 | 1 |
| schedule_add (recording) | latency p95 | ms | 12.116 | 12.116 | 12.116 | 1 |
| schedule_add (recording) | latency p99 | ms | 76.763 | 76.763 | 76.763 | 1 |
| whole_run | cgroup_peak | bytes | 871198720 | 871198720 | 871198720 | 1 |
| whole_run | cpu_ms | ms | 156500 | 156500 | 156500 | 1 |
| whole_run | database_file_updates | count | 36 | 36 | 36 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 319590400 | 319590400 | 319590400 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
