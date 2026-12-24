# B-delete (aarch64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T16:29:03+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 11.083 | 11.083 | 11.083 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.434 | 6.434 | 6.434 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.415 | 10.415 | 10.415 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 11.083 | 11.083 | 11.083 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.889 | 4.889 | 4.889 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.362 | 1.362 | 1.362 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.885 | 1.885 | 1.885 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.889 | 4.889 | 4.889 | 1 |
| programs_by_service (recording) | latency max | ms | 117.449 | 117.449 | 117.449 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.617 | 1.617 | 1.617 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.29 | 2.29 | 2.29 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.357 | 3.357 | 3.357 | 1 |
| record_by_id (after stop) | latency max | ms | 111.946 | 111.946 | 111.946 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.351 | 8.351 | 8.351 | 1 |
| record_by_id (after stop) | latency p95 | ms | 50.993 | 50.993 | 50.993 | 1 |
| record_by_id (after stop) | latency p99 | ms | 111.946 | 111.946 | 111.946 | 1 |
| record_by_id (before recording) | latency max | ms | 104.203 | 104.203 | 104.203 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.447 | 3.447 | 3.447 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.614 | 5.614 | 5.614 | 1 |
| record_by_id (before recording) | latency p99 | ms | 104.203 | 104.203 | 104.203 | 1 |
| record_by_id (recording) | latency max | ms | 738.71 | 738.71 | 738.71 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.567 | 3.567 | 3.567 | 1 |
| record_by_id (recording) | latency p95 | ms | 5.72 | 5.72 | 5.72 | 1 |
| record_by_id (recording) | latency p99 | ms | 23.812 | 23.812 | 23.812 | 1 |
| record_delete (recording) | latency max | ms | 137.465 | 137.465 | 137.465 | 1 |
| record_delete (recording) | latency p50 | ms | 12.678 | 12.678 | 12.678 | 1 |
| record_delete (recording) | latency p95 | ms | 129 | 129 | 129 | 1 |
| record_delete (recording) | latency p99 | ms | 137.465 | 137.465 | 137.465 | 1 |
| recording | cgroup_current max | bytes | 1013506048 | 1013506048 | 1013506048 | 1 |
| recording | cgroup_current p50 | bytes | 973500416 | 973500416 | 973500416 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 639063 | 639063 | 639063 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 91.615 | 91.615 | 91.615 | 1 |
| recording | start_delay p50 | ms | 23.752 | 23.752 | 23.752 | 1 |
| recording | start_request max | ms | 146.208 | 146.208 | 146.208 | 1 |
| recording | start_request p50 | ms | 7.126 | 7.126 | 7.126 | 1 |
| recording | stop_delay max | ms | 54.673 | 54.673 | 54.673 | 1 |
| recording | stop_delay p50 | ms | -4.438 | -4.438 | -4.438 | 1 |
| recording | stop_request max | ms | 66.967 | 66.967 | 66.967 | 1 |
| recording | stop_request p50 | ms | 1.516 | 1.516 | 1.516 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 114 | 114 | 114 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 467.886 | 467.886 | 467.886 | 1 |
| records_list (after stop) | latency p50 | ms | 114.248 | 114.248 | 114.248 | 1 |
| records_list (after stop) | latency p95 | ms | 155.112 | 155.112 | 155.112 | 1 |
| records_list (after stop) | latency p99 | ms | 467.886 | 467.886 | 467.886 | 1 |
| records_list (before recording) | latency max | ms | 211.72 | 211.72 | 211.72 | 1 |
| records_list (before recording) | latency p50 | ms | 96.289 | 96.289 | 96.289 | 1 |
| records_list (before recording) | latency p95 | ms | 108.862 | 108.862 | 108.862 | 1 |
| records_list (before recording) | latency p99 | ms | 211.72 | 211.72 | 211.72 | 1 |
| records_list (recording) | latency max | ms | 773.917 | 773.917 | 773.917 | 1 |
| records_list (recording) | latency p50 | ms | 96.953 | 96.953 | 96.953 | 1 |
| records_list (recording) | latency p95 | ms | 104.806 | 104.806 | 104.806 | 1 |
| records_list (recording) | latency p99 | ms | 157.408 | 157.408 | 157.408 | 1 |
| schedule_add (after stop) | latency max | ms | 400.063 | 400.063 | 400.063 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.754 | 6.754 | 6.754 | 1 |
| schedule_add (after stop) | latency p95 | ms | 128.71 | 128.71 | 128.71 | 1 |
| schedule_add (after stop) | latency p99 | ms | 400.063 | 400.063 | 400.063 | 1 |
| schedule_add (before recording) | latency max | ms | 134.702 | 134.702 | 134.702 | 1 |
| schedule_add (before recording) | latency p50 | ms | 13.82 | 13.82 | 13.82 | 1 |
| schedule_add (before recording) | latency p95 | ms | 125.827 | 125.827 | 125.827 | 1 |
| schedule_add (before recording) | latency p99 | ms | 134.353 | 134.353 | 134.353 | 1 |
| schedule_add (recording) | latency max | ms | 726.172 | 726.172 | 726.172 | 1 |
| schedule_add (recording) | latency p50 | ms | 15.317 | 15.317 | 15.317 | 1 |
| schedule_add (recording) | latency p95 | ms | 131.997 | 131.997 | 131.997 | 1 |
| schedule_add (recording) | latency p99 | ms | 148.561 | 148.561 | 148.561 | 1 |
| whole_run | cgroup_peak | bytes | 1062137856 | 1062137856 | 1062137856 | 1 |
| whole_run | cpu_ms | ms | 136020 | 136020 | 136020 | 1 |
| whole_run | database_file_updates | count | 1345 | 1345 | 1345 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 530923520 | 530923520 | 530923520 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
