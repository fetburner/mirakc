# B-delete (x86_64-large-rec-writes-r2)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:32:59+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 189.918 | 189.918 | 189.918 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 10.185 | 10.185 | 10.185 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 18.715 | 18.715 | 18.715 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 189.918 | 189.918 | 189.918 | 1 |
| programs_by_service (before recording) | latency max | ms | 196.647 | 196.647 | 196.647 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.553 | 1.553 | 1.553 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.011 | 3.011 | 3.011 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 196.647 | 196.647 | 196.647 | 1 |
| programs_by_service (recording) | latency max | ms | 12.006 | 12.006 | 12.006 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.275 | 2.275 | 2.275 | 1 |
| programs_by_service (recording) | latency p95 | ms | 4.363 | 4.363 | 4.363 | 1 |
| programs_by_service (recording) | latency p99 | ms | 6.794 | 6.794 | 6.794 | 1 |
| record_by_id (after stop) | latency max | ms | 79.27 | 79.27 | 79.27 | 1 |
| record_by_id (after stop) | latency p50 | ms | 11.008 | 11.008 | 11.008 | 1 |
| record_by_id (after stop) | latency p95 | ms | 21.525 | 21.525 | 21.525 | 1 |
| record_by_id (after stop) | latency p99 | ms | 79.27 | 79.27 | 79.27 | 1 |
| record_by_id (before recording) | latency max | ms | 7.924 | 7.924 | 7.924 | 1 |
| record_by_id (before recording) | latency p50 | ms | 4.675 | 4.675 | 4.675 | 1 |
| record_by_id (before recording) | latency p95 | ms | 6.939 | 6.939 | 6.939 | 1 |
| record_by_id (before recording) | latency p99 | ms | 7.924 | 7.924 | 7.924 | 1 |
| record_by_id (recording) | latency max | ms | 112.973 | 112.973 | 112.973 | 1 |
| record_by_id (recording) | latency p50 | ms | 5.637 | 5.637 | 5.637 | 1 |
| record_by_id (recording) | latency p95 | ms | 8.139 | 8.139 | 8.139 | 1 |
| record_by_id (recording) | latency p99 | ms | 11.727 | 11.727 | 11.727 | 1 |
| record_delete (recording) | latency max | ms | 291.519 | 291.519 | 291.519 | 1 |
| record_delete (recording) | latency p50 | ms | 9.846 | 9.846 | 9.846 | 1 |
| record_delete (recording) | latency p95 | ms | 109.865 | 109.865 | 109.865 | 1 |
| record_delete (recording) | latency p99 | ms | 291.519 | 291.519 | 291.519 | 1 |
| recording | cgroup_current max | bytes | 1050734592 | 1050734592 | 1050734592 | 1 |
| recording | cgroup_current p50 | bytes | 942084096 | 942084096 | 942084096 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641590 | 641590 | 641590 | 1 |
| recording | packets p50 | packets | 638278 | 638278 | 638278 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 216.464 | 216.464 | 216.464 | 1 |
| recording | start_delay p50 | ms | 40.03 | 40.03 | 40.03 | 1 |
| recording | start_request max | ms | 291.565 | 291.565 | 291.565 | 1 |
| recording | start_request p50 | ms | 9.786 | 9.786 | 9.786 | 1 |
| recording | stop_delay max | ms | 3.209 | 3.209 | 3.209 | 1 |
| recording | stop_delay p50 | ms | -3.017 | -3.017 | -3.017 | 1 |
| recording | stop_request max | ms | 6.606 | 6.606 | 6.606 | 1 |
| recording | stop_request p50 | ms | 0.838 | 0.838 | 0.838 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 463.335 | 463.335 | 463.335 | 1 |
| records_list (after stop) | latency p50 | ms | 171.559 | 171.559 | 171.559 | 1 |
| records_list (after stop) | latency p95 | ms | 343.688 | 343.688 | 343.688 | 1 |
| records_list (after stop) | latency p99 | ms | 463.335 | 463.335 | 463.335 | 1 |
| records_list (before recording) | latency max | ms | 201.988 | 201.988 | 201.988 | 1 |
| records_list (before recording) | latency p50 | ms | 138.758 | 138.758 | 138.758 | 1 |
| records_list (before recording) | latency p95 | ms | 161.149 | 161.149 | 161.149 | 1 |
| records_list (before recording) | latency p99 | ms | 201.988 | 201.988 | 201.988 | 1 |
| records_list (recording) | latency max | ms | 244.247 | 244.247 | 244.247 | 1 |
| records_list (recording) | latency p50 | ms | 146.164 | 146.164 | 146.164 | 1 |
| records_list (recording) | latency p95 | ms | 166.83 | 166.83 | 166.83 | 1 |
| records_list (recording) | latency p99 | ms | 216.601 | 216.601 | 216.601 | 1 |
| schedule_add (after stop) | latency max | ms | 350.727 | 350.727 | 350.727 | 1 |
| schedule_add (after stop) | latency p50 | ms | 18.168 | 18.168 | 18.168 | 1 |
| schedule_add (after stop) | latency p95 | ms | 134.453 | 134.453 | 134.453 | 1 |
| schedule_add (after stop) | latency p99 | ms | 350.727 | 350.727 | 350.727 | 1 |
| schedule_add (before recording) | latency max | ms | 167.672 | 167.672 | 167.672 | 1 |
| schedule_add (before recording) | latency p50 | ms | 2.636 | 2.636 | 2.636 | 1 |
| schedule_add (before recording) | latency p95 | ms | 11.866 | 11.866 | 11.866 | 1 |
| schedule_add (before recording) | latency p99 | ms | 165.082 | 165.082 | 165.082 | 1 |
| schedule_add (recording) | latency max | ms | 335.474 | 335.474 | 335.474 | 1 |
| schedule_add (recording) | latency p50 | ms | 7.247 | 7.247 | 7.247 | 1 |
| schedule_add (recording) | latency p95 | ms | 37.991 | 37.991 | 37.991 | 1 |
| schedule_add (recording) | latency p99 | ms | 103.707 | 103.707 | 103.707 | 1 |
| whole_run | cgroup_peak | bytes | 1099255808 | 1099255808 | 1099255808 | 1 |
| whole_run | cpu_ms | ms | 162410 | 162410 | 162410 | 1 |
| whole_run | database_file_updates | count | 1713 | 1713 | 1713 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 536264704 | 536264704 | 536264704 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
