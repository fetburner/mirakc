# A (x86_64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T22:27:02+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 20.104 | 20.104 | 20.104 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 8.233 | 8.233 | 8.233 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 18.527 | 18.527 | 18.527 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 20.104 | 20.104 | 20.104 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.791 | 4.791 | 4.791 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.815 | 1.815 | 1.815 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 4.732 | 4.732 | 4.732 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.791 | 4.791 | 4.791 | 1 |
| programs_by_service (recording) | latency max | ms | 8.085 | 8.085 | 8.085 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.036 | 2.036 | 2.036 | 1 |
| programs_by_service (recording) | latency p95 | ms | 3.66 | 3.66 | 3.66 | 1 |
| programs_by_service (recording) | latency p99 | ms | 6.531 | 6.531 | 6.531 | 1 |
| record_by_id (after stop) | latency max | ms | 688.748 | 688.748 | 688.748 | 1 |
| record_by_id (after stop) | latency p50 | ms | 10.236 | 10.236 | 10.236 | 1 |
| record_by_id (after stop) | latency p95 | ms | 430.564 | 430.564 | 430.564 | 1 |
| record_by_id (after stop) | latency p99 | ms | 688.748 | 688.748 | 688.748 | 1 |
| record_by_id (before recording) | latency max | ms | 27.704 | 27.704 | 27.704 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.476 | 3.476 | 3.476 | 1 |
| record_by_id (before recording) | latency p95 | ms | 13.569 | 13.569 | 13.569 | 1 |
| record_by_id (before recording) | latency p99 | ms | 27.704 | 27.704 | 27.704 | 1 |
| record_by_id (recording) | latency max | ms | 77.166 | 77.166 | 77.166 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.41 | 3.41 | 3.41 | 1 |
| record_by_id (recording) | latency p95 | ms | 12.912 | 12.912 | 12.912 | 1 |
| record_by_id (recording) | latency p99 | ms | 46.476 | 46.476 | 46.476 | 1 |
| record_delete (recording) | latency max | ms | 753.448 | 753.448 | 753.448 | 1 |
| record_delete (recording) | latency p50 | ms | 21.122 | 21.122 | 21.122 | 1 |
| record_delete (recording) | latency p95 | ms | 555.105 | 555.105 | 555.105 | 1 |
| record_delete (recording) | latency p99 | ms | 753.448 | 753.448 | 753.448 | 1 |
| recording | cgroup_current max | bytes | 846864384 | 846864384 | 846864384 | 1 |
| recording | cgroup_current p50 | bytes | 837935104 | 837935104 | 837935104 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 642461 | 642461 | 642461 | 1 |
| recording | packets p50 | packets | 641241 | 641241 | 641241 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 585.628 | 585.628 | 585.628 | 1 |
| recording | start_delay p50 | ms | 38.777 | 38.777 | 38.777 | 1 |
| recording | start_request max | ms | 564.069 | 564.069 | 564.069 | 1 |
| recording | start_request p50 | ms | 19.129 | 19.129 | 19.129 | 1 |
| recording | stop_delay max | ms | 205.148 | 205.148 | 205.148 | 1 |
| recording | stop_delay p50 | ms | -3.032 | -3.032 | -3.032 | 1 |
| recording | stop_request max | ms | 213.335 | 213.335 | 213.335 | 1 |
| recording | stop_request p50 | ms | 6.163 | 6.163 | 6.163 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 72 | 72 | 72 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1239.241 | 1239.241 | 1239.241 | 1 |
| records_list (after stop) | latency p50 | ms | 684.719 | 684.719 | 684.719 | 1 |
| records_list (after stop) | latency p95 | ms | 1101.585 | 1101.585 | 1101.585 | 1 |
| records_list (after stop) | latency p99 | ms | 1239.241 | 1239.241 | 1239.241 | 1 |
| records_list (before recording) | latency max | ms | 739.78 | 739.78 | 739.78 | 1 |
| records_list (before recording) | latency p50 | ms | 599.424 | 599.424 | 599.424 | 1 |
| records_list (before recording) | latency p95 | ms | 720.141 | 720.141 | 720.141 | 1 |
| records_list (before recording) | latency p99 | ms | 739.78 | 739.78 | 739.78 | 1 |
| records_list (recording) | latency max | ms | 778.038 | 778.038 | 778.038 | 1 |
| records_list (recording) | latency p50 | ms | 623.775 | 623.775 | 623.775 | 1 |
| records_list (recording) | latency p95 | ms | 754.877 | 754.877 | 754.877 | 1 |
| records_list (recording) | latency p99 | ms | 770.066 | 770.066 | 770.066 | 1 |
| schedule_add (after stop) | latency max | ms | 945.024 | 945.024 | 945.024 | 1 |
| schedule_add (after stop) | latency p50 | ms | 428.468 | 428.468 | 428.468 | 1 |
| schedule_add (after stop) | latency p95 | ms | 725.316 | 725.316 | 725.316 | 1 |
| schedule_add (after stop) | latency p99 | ms | 945.024 | 945.024 | 945.024 | 1 |
| schedule_add (before recording) | latency max | ms | 762.963 | 762.963 | 762.963 | 1 |
| schedule_add (before recording) | latency p50 | ms | 413.191 | 413.191 | 413.191 | 1 |
| schedule_add (before recording) | latency p95 | ms | 485.005 | 485.005 | 485.005 | 1 |
| schedule_add (before recording) | latency p99 | ms | 762.963 | 762.963 | 762.963 | 1 |
| schedule_add (recording) | latency max | ms | 839.567 | 839.567 | 839.567 | 1 |
| schedule_add (recording) | latency p50 | ms | 453.972 | 453.972 | 453.972 | 1 |
| schedule_add (recording) | latency p95 | ms | 501.334 | 501.334 | 501.334 | 1 |
| schedule_add (recording) | latency p99 | ms | 684.586 | 684.586 | 684.586 | 1 |
| whole_run | cgroup_peak | bytes | 898437120 | 898437120 | 898437120 | 1 |
| whole_run | cpu_ms | ms | 317050 | 317050 | 317050 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 38 | 38 | 38 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 314863616 | 314863616 | 314863616 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
