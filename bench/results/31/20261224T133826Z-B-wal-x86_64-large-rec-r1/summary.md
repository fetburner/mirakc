# B-wal (x86_64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:38:26+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 9.95 | 9.95 | 9.95 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.913 | 6.913 | 6.913 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 8.959 | 8.959 | 8.959 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 9.95 | 9.95 | 9.95 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.062 | 3.062 | 3.062 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.577 | 1.577 | 1.577 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.193 | 2.193 | 2.193 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.062 | 3.062 | 3.062 | 1 |
| programs_by_service (recording) | latency max | ms | 6.213 | 6.213 | 6.213 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.674 | 1.674 | 1.674 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.265 | 2.265 | 2.265 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.047 | 3.047 | 3.047 | 1 |
| record_by_id (after stop) | latency max | ms | 175.645 | 175.645 | 175.645 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.16 | 10.16 | 10.16 | 1 |
| record_by_id (after stop) | latency p95 | ms | 19.101 | 19.101 | 19.101 | 1 |
| record_by_id (after stop) | latency p99 | ms | 175.645 | 175.645 | 175.645 | 1 |
| record_by_id (before recording) | latency max | ms | 11.499 | 11.499 | 11.499 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.624 | 3.624 | 3.624 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.47 | 5.47 | 5.47 | 1 |
| record_by_id (before recording) | latency p99 | ms | 11.499 | 11.499 | 11.499 | 1 |
| record_by_id (recording) | latency max | ms | 57.992 | 57.992 | 57.992 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.589 | 3.589 | 3.589 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.782 | 4.782 | 4.782 | 1 |
| record_by_id (recording) | latency p99 | ms | 14.11 | 14.11 | 14.11 | 1 |
| record_delete (recording) | latency max | ms | 78.257 | 78.257 | 78.257 | 1 |
| record_delete (recording) | latency p50 | ms | 3.464 | 3.464 | 3.464 | 1 |
| record_delete (recording) | latency p95 | ms | 40.681 | 40.681 | 40.681 | 1 |
| record_delete (recording) | latency p99 | ms | 78.257 | 78.257 | 78.257 | 1 |
| recording | cgroup_current max | bytes | 1027604480 | 1027604480 | 1027604480 | 1 |
| recording | cgroup_current p50 | bytes | 955060224 | 955060224 | 955060224 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639324 | 639324 | 639324 | 1 |
| recording | packets p50 | packets | 638365.5 | 638365.5 | 638365.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 113.472 | 113.472 | 113.472 | 1 |
| recording | start_delay p50 | ms | 38.361 | 38.361 | 38.361 | 1 |
| recording | start_request max | ms | 74.64 | 74.64 | 74.64 | 1 |
| recording | start_request p50 | ms | 7.339 | 7.339 | 7.339 | 1 |
| recording | stop_delay max | ms | 7.599 | 7.599 | 7.599 | 1 |
| recording | stop_delay p50 | ms | -4.518 | -4.518 | -4.518 | 1 |
| recording | stop_request max | ms | 20.837 | 20.837 | 20.837 | 1 |
| recording | stop_request p50 | ms | 1.328 | 1.328 | 1.328 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 48 | 48 | 48 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 364.523 | 364.523 | 364.523 | 1 |
| records_list (after stop) | latency p50 | ms | 134.646 | 134.646 | 134.646 | 1 |
| records_list (after stop) | latency p95 | ms | 291.076 | 291.076 | 291.076 | 1 |
| records_list (after stop) | latency p99 | ms | 364.523 | 364.523 | 364.523 | 1 |
| records_list (before recording) | latency max | ms | 184.422 | 184.422 | 184.422 | 1 |
| records_list (before recording) | latency p50 | ms | 110.451 | 110.451 | 110.451 | 1 |
| records_list (before recording) | latency p95 | ms | 129.609 | 129.609 | 129.609 | 1 |
| records_list (before recording) | latency p99 | ms | 184.422 | 184.422 | 184.422 | 1 |
| records_list (recording) | latency max | ms | 189.05 | 189.05 | 189.05 | 1 |
| records_list (recording) | latency p50 | ms | 112.166 | 112.166 | 112.166 | 1 |
| records_list (recording) | latency p95 | ms | 122.715 | 122.715 | 122.715 | 1 |
| records_list (recording) | latency p99 | ms | 167.589 | 167.589 | 167.589 | 1 |
| whole_run | cgroup_peak | bytes | 1051983872 | 1051983872 | 1051983872 | 1 |
| whole_run | cpu_ms | ms | 147830 | 147830 | 147830 | 1 |
| whole_run | database_file_updates | count | 7 | 7 | 7 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 528625664 | 528625664 | 528625664 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
