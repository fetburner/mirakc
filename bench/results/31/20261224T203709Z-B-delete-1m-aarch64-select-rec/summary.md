# B-delete-1m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:37:09+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 133.116 | 133.116 | 133.116 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.354 | 6.354 | 6.354 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 73.525 | 73.525 | 73.525 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 133.116 | 133.116 | 133.116 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.832 | 5.832 | 5.832 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.446 | 1.446 | 1.446 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.173 | 2.173 | 2.173 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 5.832 | 5.832 | 5.832 | 1 |
| programs_by_service (recording) | latency max | ms | 9.242 | 9.242 | 9.242 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.734 | 1.734 | 1.734 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.505 | 2.505 | 2.505 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.874 | 2.874 | 2.874 | 1 |
| record_by_id (after stop) | latency max | ms | 403.593 | 403.593 | 403.593 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.652 | 8.652 | 8.652 | 1 |
| record_by_id (after stop) | latency p95 | ms | 14.74 | 14.74 | 14.74 | 1 |
| record_by_id (after stop) | latency p99 | ms | 403.593 | 403.593 | 403.593 | 1 |
| record_by_id (before recording) | latency max | ms | 97.091 | 97.091 | 97.091 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.022 | 3.022 | 3.022 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.812 | 4.812 | 4.812 | 1 |
| record_by_id (before recording) | latency p99 | ms | 97.091 | 97.091 | 97.091 | 1 |
| record_by_id (recording) | latency max | ms | 752.86 | 752.86 | 752.86 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.054 | 3.054 | 3.054 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.932 | 4.932 | 4.932 | 1 |
| record_by_id (recording) | latency p99 | ms | 15.163 | 15.163 | 15.163 | 1 |
| record_delete (recording) | latency max | ms | 368.808 | 368.808 | 368.808 | 1 |
| record_delete (recording) | latency p50 | ms | 6.1 | 6.1 | 6.1 | 1 |
| record_delete (recording) | latency p95 | ms | 123.444 | 123.444 | 123.444 | 1 |
| record_delete (recording) | latency p99 | ms | 368.808 | 368.808 | 368.808 | 1 |
| recording | cgroup_current max | bytes | 843653120 | 843653120 | 843653120 | 1 |
| recording | cgroup_current p50 | bytes | 831045632 | 831045632 | 831045632 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644727 | 644727 | 644727 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 381.093 | 381.093 | 381.093 | 1 |
| recording | start_delay p50 | ms | 26.414 | 26.414 | 26.414 | 1 |
| recording | start_request max | ms | 363.588 | 363.588 | 363.588 | 1 |
| recording | start_request p50 | ms | 11.757 | 11.757 | 11.757 | 1 |
| recording | stop_delay max | ms | 117.974 | 117.974 | 117.974 | 1 |
| recording | stop_delay p50 | ms | -5.257 | -5.257 | -5.257 | 1 |
| recording | stop_request max | ms | 124.978 | 124.978 | 124.978 | 1 |
| recording | stop_request p50 | ms | 2.831 | 2.831 | 2.831 | 1 |
| recording | truncated_bytes max | bytes | 156 | 156 | 156 | 1 |
| recording | truncated_bytes p50 | bytes | 52 | 52 | 52 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 568.743 | 568.743 | 568.743 | 1 |
| records_list (after stop) | latency p50 | ms | 109.624 | 109.624 | 109.624 | 1 |
| records_list (after stop) | latency p95 | ms | 135.524 | 135.524 | 135.524 | 1 |
| records_list (after stop) | latency p99 | ms | 568.743 | 568.743 | 568.743 | 1 |
| records_list (before recording) | latency max | ms | 205.478 | 205.478 | 205.478 | 1 |
| records_list (before recording) | latency p50 | ms | 92.942 | 92.942 | 92.942 | 1 |
| records_list (before recording) | latency p95 | ms | 99.616 | 99.616 | 99.616 | 1 |
| records_list (before recording) | latency p99 | ms | 205.478 | 205.478 | 205.478 | 1 |
| records_list (recording) | latency max | ms | 662.786 | 662.786 | 662.786 | 1 |
| records_list (recording) | latency p50 | ms | 93.382 | 93.382 | 93.382 | 1 |
| records_list (recording) | latency p95 | ms | 98.071 | 98.071 | 98.071 | 1 |
| records_list (recording) | latency p99 | ms | 176.261 | 176.261 | 176.261 | 1 |
| schedule_add (after stop) | latency max | ms | 521.548 | 521.548 | 521.548 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.702 | 6.702 | 6.702 | 1 |
| schedule_add (after stop) | latency p95 | ms | 140.242 | 140.242 | 140.242 | 1 |
| schedule_add (after stop) | latency p99 | ms | 521.548 | 521.548 | 521.548 | 1 |
| schedule_add (before recording) | latency max | ms | 212.68 | 212.68 | 212.68 | 1 |
| schedule_add (before recording) | latency p50 | ms | 14.086 | 14.086 | 14.086 | 1 |
| schedule_add (before recording) | latency p95 | ms | 122.099 | 122.099 | 122.099 | 1 |
| schedule_add (before recording) | latency p99 | ms | 212.68 | 212.68 | 212.68 | 1 |
| schedule_add (recording) | latency max | ms | 763.919 | 763.919 | 763.919 | 1 |
| schedule_add (recording) | latency p50 | ms | 14.896 | 14.896 | 14.896 | 1 |
| schedule_add (recording) | latency p95 | ms | 63.369 | 63.369 | 63.369 | 1 |
| schedule_add (recording) | latency p99 | ms | 132.015 | 132.015 | 132.015 | 1 |
| whole_run | cgroup_peak | bytes | 903487488 | 903487488 | 903487488 | 1 |
| whole_run | cpu_ms | ms | 131460 | 131460 | 131460 | 1 |
| whole_run | database_file_updates | count | 1253 | 1253 | 1253 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 323936256 | 323936256 | 323936256 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
