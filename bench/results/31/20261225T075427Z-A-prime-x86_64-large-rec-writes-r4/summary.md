# A-prime (x86_64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:54:27+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 212.372 | 212.372 | 212.372 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.508 | 3.508 | 3.508 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 127.522 | 127.522 | 127.522 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 212.372 | 212.372 | 212.372 | 1 |
| programs_by_service (before recording) | latency max | ms | 9.896 | 9.896 | 9.896 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.197 | 1.197 | 1.197 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.118 | 2.118 | 2.118 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 9.896 | 9.896 | 9.896 | 1 |
| programs_by_service (recording) | latency max | ms | 167.373 | 167.373 | 167.373 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.408 | 1.408 | 1.408 | 1 |
| programs_by_service (recording) | latency p95 | ms | 9.407 | 9.407 | 9.407 | 1 |
| programs_by_service (recording) | latency p99 | ms | 10.837 | 10.837 | 10.837 | 1 |
| record_by_id (after stop) | latency max | ms | 1172.806 | 1172.806 | 1172.806 | 1 |
| record_by_id (after stop) | latency p50 | ms | 6.346 | 6.346 | 6.346 | 1 |
| record_by_id (after stop) | latency p95 | ms | 190.978 | 190.978 | 190.978 | 1 |
| record_by_id (after stop) | latency p99 | ms | 1172.806 | 1172.806 | 1172.806 | 1 |
| record_by_id (before recording) | latency max | ms | 442.388 | 442.388 | 442.388 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.25 | 2.25 | 2.25 | 1 |
| record_by_id (before recording) | latency p95 | ms | 20.22 | 20.22 | 20.22 | 1 |
| record_by_id (before recording) | latency p99 | ms | 442.388 | 442.388 | 442.388 | 1 |
| record_by_id (recording) | latency max | ms | 505.975 | 505.975 | 505.975 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.219 | 2.219 | 2.219 | 1 |
| record_by_id (recording) | latency p95 | ms | 68.231 | 68.231 | 68.231 | 1 |
| record_by_id (recording) | latency p99 | ms | 390.269 | 390.269 | 390.269 | 1 |
| record_delete (recording) | latency max | ms | 678.393 | 678.393 | 678.393 | 1 |
| record_delete (recording) | latency p50 | ms | 10.728 | 10.728 | 10.728 | 1 |
| record_delete (recording) | latency p95 | ms | 229.484 | 229.484 | 229.484 | 1 |
| record_delete (recording) | latency p99 | ms | 678.393 | 678.393 | 678.393 | 1 |
| recording | cgroup_current max | bytes | 1251975168 | 1251975168 | 1251975168 | 1 |
| recording | cgroup_current p50 | bytes | 1233993728 | 1233993728 | 1233993728 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 646470 | 646470 | 646470 | 1 |
| recording | packets p50 | packets | 639063 | 639063 | 639063 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 495.622 | 495.622 | 495.622 | 1 |
| recording | start_delay p50 | ms | 41.566 | 41.566 | 41.566 | 1 |
| recording | start_request max | ms | 555.303 | 555.303 | 555.303 | 1 |
| recording | start_request p50 | ms | 41.419 | 41.419 | 41.419 | 1 |
| recording | stop_delay max | ms | 295.769 | 295.769 | 295.769 | 1 |
| recording | stop_delay p50 | ms | -6.914 | -6.914 | -6.914 | 1 |
| recording | stop_request max | ms | 301.764 | 301.764 | 301.764 | 1 |
| recording | stop_request p50 | ms | 0.394 | 0.394 | 0.394 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 104 | 104 | 104 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 380.828 | 380.828 | 380.828 | 1 |
| records_list (after stop) | latency p50 | ms | 151.761 | 151.761 | 151.761 | 1 |
| records_list (after stop) | latency p95 | ms | 326.727 | 326.727 | 326.727 | 1 |
| records_list (after stop) | latency p99 | ms | 380.828 | 380.828 | 380.828 | 1 |
| records_list (before recording) | latency max | ms | 637.544 | 637.544 | 637.544 | 1 |
| records_list (before recording) | latency p50 | ms | 135.741 | 135.741 | 135.741 | 1 |
| records_list (before recording) | latency p95 | ms | 147.051 | 147.051 | 147.051 | 1 |
| records_list (before recording) | latency p99 | ms | 637.544 | 637.544 | 637.544 | 1 |
| records_list (recording) | latency max | ms | 688.878 | 688.878 | 688.878 | 1 |
| records_list (recording) | latency p50 | ms | 137.478 | 137.478 | 137.478 | 1 |
| records_list (recording) | latency p95 | ms | 192.642 | 192.642 | 192.642 | 1 |
| records_list (recording) | latency p99 | ms | 310.172 | 310.172 | 310.172 | 1 |
| schedule_add (after stop) | latency max | ms | 1361.68 | 1361.68 | 1361.68 | 1 |
| schedule_add (after stop) | latency p50 | ms | 16.361 | 16.361 | 16.361 | 1 |
| schedule_add (after stop) | latency p95 | ms | 201.079 | 201.079 | 201.079 | 1 |
| schedule_add (after stop) | latency p99 | ms | 1361.68 | 1361.68 | 1361.68 | 1 |
| schedule_add (before recording) | latency max | ms | 442.61 | 442.61 | 442.61 | 1 |
| schedule_add (before recording) | latency p50 | ms | 9.831 | 9.831 | 9.831 | 1 |
| schedule_add (before recording) | latency p95 | ms | 21.666 | 21.666 | 21.666 | 1 |
| schedule_add (before recording) | latency p99 | ms | 375.354 | 375.354 | 375.354 | 1 |
| schedule_add (recording) | latency max | ms | 650.813 | 650.813 | 650.813 | 1 |
| schedule_add (recording) | latency p50 | ms | 10.774 | 10.774 | 10.774 | 1 |
| schedule_add (recording) | latency p95 | ms | 69.097 | 69.097 | 69.097 | 1 |
| schedule_add (recording) | latency p99 | ms | 412.033 | 412.033 | 412.033 | 1 |
| whole_run | cgroup_peak | bytes | 1303273472 | 1303273472 | 1303273472 | 1 |
| whole_run | cpu_ms | ms | 170200 | 170200 | 170200 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 703107072 | 703107072 | 703107072 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
