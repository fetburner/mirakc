# B-wal (aarch64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T16:16:11+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 14.063 | 14.063 | 14.063 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.482 | 6.482 | 6.482 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.614 | 11.614 | 11.614 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 14.063 | 14.063 | 14.063 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.7 | 2.7 | 2.7 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.462 | 1.462 | 1.462 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.085 | 2.085 | 2.085 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.7 | 2.7 | 2.7 | 1 |
| programs_by_service (recording) | latency max | ms | 116.34 | 116.34 | 116.34 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.758 | 1.758 | 1.758 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.644 | 2.644 | 2.644 | 1 |
| programs_by_service (recording) | latency p99 | ms | 5.068 | 5.068 | 5.068 | 1 |
| record_by_id (after stop) | latency max | ms | 370.788 | 370.788 | 370.788 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.831 | 8.831 | 8.831 | 1 |
| record_by_id (after stop) | latency p95 | ms | 13.186 | 13.186 | 13.186 | 1 |
| record_by_id (after stop) | latency p99 | ms | 370.788 | 370.788 | 370.788 | 1 |
| record_by_id (before recording) | latency max | ms | 50.224 | 50.224 | 50.224 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.356 | 3.356 | 3.356 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.519 | 5.519 | 5.519 | 1 |
| record_by_id (before recording) | latency p99 | ms | 50.224 | 50.224 | 50.224 | 1 |
| record_by_id (recording) | latency max | ms | 564.228 | 564.228 | 564.228 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.435 | 3.435 | 3.435 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.982 | 4.982 | 4.982 | 1 |
| record_by_id (recording) | latency p99 | ms | 78.896 | 78.896 | 78.896 | 1 |
| record_delete (recording) | latency max | ms | 148.545 | 148.545 | 148.545 | 1 |
| record_delete (recording) | latency p50 | ms | 12.945 | 12.945 | 12.945 | 1 |
| record_delete (recording) | latency p95 | ms | 131.501 | 131.501 | 131.501 | 1 |
| record_delete (recording) | latency p99 | ms | 148.545 | 148.545 | 148.545 | 1 |
| recording | cgroup_current max | bytes | 1029238784 | 1029238784 | 1029238784 | 1 |
| recording | cgroup_current p50 | bytes | 969125888 | 969125888 | 969125888 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641241 | 641241 | 641241 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 90.691 | 90.691 | 90.691 | 1 |
| recording | start_delay p50 | ms | 27.408 | 27.408 | 27.408 | 1 |
| recording | start_request max | ms | 141.641 | 141.641 | 141.641 | 1 |
| recording | start_request p50 | ms | 6.6 | 6.6 | 6.6 | 1 |
| recording | stop_delay max | ms | 51.049 | 51.049 | 51.049 | 1 |
| recording | stop_delay p50 | ms | -3.154 | -3.154 | -3.154 | 1 |
| recording | stop_request max | ms | 71.789 | 71.789 | 71.789 | 1 |
| recording | stop_request p50 | ms | 1.452 | 1.452 | 1.452 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 102 | 102 | 102 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 541.821 | 541.821 | 541.821 | 1 |
| records_list (after stop) | latency p50 | ms | 118.772 | 118.772 | 118.772 | 1 |
| records_list (after stop) | latency p95 | ms | 158.063 | 158.063 | 158.063 | 1 |
| records_list (after stop) | latency p99 | ms | 541.821 | 541.821 | 541.821 | 1 |
| records_list (before recording) | latency max | ms | 213.585 | 213.585 | 213.585 | 1 |
| records_list (before recording) | latency p50 | ms | 98.678 | 98.678 | 98.678 | 1 |
| records_list (before recording) | latency p95 | ms | 112.899 | 112.899 | 112.899 | 1 |
| records_list (before recording) | latency p99 | ms | 213.585 | 213.585 | 213.585 | 1 |
| records_list (recording) | latency max | ms | 676.219 | 676.219 | 676.219 | 1 |
| records_list (recording) | latency p50 | ms | 98.83 | 98.83 | 98.83 | 1 |
| records_list (recording) | latency p95 | ms | 108.887 | 108.887 | 108.887 | 1 |
| records_list (recording) | latency p99 | ms | 126.838 | 126.838 | 126.838 | 1 |
| schedule_add (after stop) | latency max | ms | 528.407 | 528.407 | 528.407 | 1 |
| schedule_add (after stop) | latency p50 | ms | 7.209 | 7.209 | 7.209 | 1 |
| schedule_add (after stop) | latency p95 | ms | 173.506 | 173.506 | 173.506 | 1 |
| schedule_add (after stop) | latency p99 | ms | 528.407 | 528.407 | 528.407 | 1 |
| schedule_add (before recording) | latency max | ms | 186.319 | 186.319 | 186.319 | 1 |
| schedule_add (before recording) | latency p50 | ms | 3.636 | 3.636 | 3.636 | 1 |
| schedule_add (before recording) | latency p95 | ms | 131.882 | 131.882 | 131.882 | 1 |
| schedule_add (before recording) | latency p99 | ms | 143.538 | 143.538 | 143.538 | 1 |
| schedule_add (recording) | latency max | ms | 698.851 | 698.851 | 698.851 | 1 |
| schedule_add (recording) | latency p50 | ms | 11.558 | 11.558 | 11.558 | 1 |
| schedule_add (recording) | latency p95 | ms | 137.409 | 137.409 | 137.409 | 1 |
| schedule_add (recording) | latency p99 | ms | 159.019 | 159.019 | 159.019 | 1 |
| whole_run | cgroup_peak | bytes | 1058758656 | 1058758656 | 1058758656 | 1 |
| whole_run | cpu_ms | ms | 139630 | 139630 | 139630 | 1 |
| whole_run | database_file_updates | count | 26 | 26 | 26 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 512036864 | 512036864 | 512036864 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
