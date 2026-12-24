# B-wal-4m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T12:59:37+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 9.941 | 9.941 | 9.941 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.77 | 2.77 | 2.77 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.453 | 5.453 | 5.453 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 9.941 | 9.941 | 9.941 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.438 | 5.438 | 5.438 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.163 | 1.163 | 1.163 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.673 | 1.673 | 1.673 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.287 | 2.287 | 2.287 | 1 |
| programs_by_service (recording) | latency max | ms | 9.168 | 9.168 | 9.168 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.324 | 1.324 | 1.324 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.83 | 1.83 | 1.83 | 1 |
| programs_by_service (recording) | latency p99 | ms | 6.613 | 6.613 | 6.613 | 1 |
| record_by_id (after stop) | latency max | ms | 65.134 | 65.134 | 65.134 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.726 | 5.726 | 5.726 | 1 |
| record_by_id (after stop) | latency p95 | ms | 12.414 | 12.414 | 12.414 | 1 |
| record_by_id (after stop) | latency p99 | ms | 65.134 | 65.134 | 65.134 | 1 |
| record_by_id (before recording) | latency max | ms | 106.644 | 106.644 | 106.644 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.761 | 2.761 | 2.761 | 1 |
| record_by_id (before recording) | latency p95 | ms | 5.577 | 5.577 | 5.577 | 1 |
| record_by_id (before recording) | latency p99 | ms | 10.521 | 10.521 | 10.521 | 1 |
| record_by_id (recording) | latency max | ms | 48.162 | 48.162 | 48.162 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.748 | 2.748 | 2.748 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.867 | 3.867 | 3.867 | 1 |
| record_by_id (recording) | latency p99 | ms | 9.445 | 9.445 | 9.445 | 1 |
| record_delete (recording) | latency max | ms | 103.284 | 103.284 | 103.284 | 1 |
| record_delete (recording) | latency p50 | ms | 4.104 | 4.104 | 4.104 | 1 |
| record_delete (recording) | latency p95 | ms | 53.988 | 53.988 | 53.988 | 1 |
| record_delete (recording) | latency p99 | ms | 103.284 | 103.284 | 103.284 | 1 |
| recording | cgroup_current max | bytes | 950358016 | 950358016 | 950358016 | 1 |
| recording | cgroup_current p50 | bytes | 937086976 | 937086976 | 937086976 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639673 | 639673 | 639673 | 1 |
| recording | packets p50 | packets | 638104 | 638104 | 638104 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 37.541 | 37.541 | 37.541 | 1 |
| recording | start_delay p50 | ms | 26.082 | 26.082 | 26.082 | 1 |
| recording | start_request max | ms | 12.362 | 12.362 | 12.362 | 1 |
| recording | start_request p50 | ms | 6.1 | 6.1 | 6.1 | 1 |
| recording | stop_delay max | ms | -0.085 | -0.085 | -0.085 | 1 |
| recording | stop_delay p50 | ms | -5.76 | -5.76 | -5.76 | 1 |
| recording | stop_request max | ms | 14.196 | 14.196 | 14.196 | 1 |
| recording | stop_request p50 | ms | 0.29 | 0.29 | 0.29 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 211.65 | 211.65 | 211.65 | 1 |
| records_list (after stop) | latency p50 | ms | 94.342 | 94.342 | 94.342 | 1 |
| records_list (after stop) | latency p95 | ms | 177.874 | 177.874 | 177.874 | 1 |
| records_list (after stop) | latency p99 | ms | 211.65 | 211.65 | 211.65 | 1 |
| records_list (before recording) | latency max | ms | 114.517 | 114.517 | 114.517 | 1 |
| records_list (before recording) | latency p50 | ms | 84.427 | 84.427 | 84.427 | 1 |
| records_list (before recording) | latency p95 | ms | 91.585 | 91.585 | 91.585 | 1 |
| records_list (before recording) | latency p99 | ms | 111.205 | 111.205 | 111.205 | 1 |
| records_list (recording) | latency max | ms | 123.255 | 123.255 | 123.255 | 1 |
| records_list (recording) | latency p50 | ms | 81.501 | 81.501 | 81.501 | 1 |
| records_list (recording) | latency p95 | ms | 87.908 | 87.908 | 87.908 | 1 |
| records_list (recording) | latency p99 | ms | 110.066 | 110.066 | 110.066 | 1 |
| schedule_add (after stop) | latency max | ms | 104.085 | 104.085 | 104.085 | 1 |
| schedule_add (after stop) | latency p50 | ms | 13.126 | 13.126 | 13.126 | 1 |
| schedule_add (after stop) | latency p95 | ms | 101.172 | 101.172 | 101.172 | 1 |
| schedule_add (after stop) | latency p99 | ms | 104.085 | 104.085 | 104.085 | 1 |
| schedule_add (before recording) | latency max | ms | 124.562 | 124.562 | 124.562 | 1 |
| schedule_add (before recording) | latency p50 | ms | 11.905 | 11.905 | 11.905 | 1 |
| schedule_add (before recording) | latency p95 | ms | 14.383 | 14.383 | 14.383 | 1 |
| schedule_add (before recording) | latency p99 | ms | 21.187 | 21.187 | 21.187 | 1 |
| schedule_add (recording) | latency max | ms | 143.436 | 143.436 | 143.436 | 1 |
| schedule_add (recording) | latency p50 | ms | 9.736 | 9.736 | 9.736 | 1 |
| schedule_add (recording) | latency p95 | ms | 13.338 | 13.338 | 13.338 | 1 |
| schedule_add (recording) | latency p99 | ms | 105.709 | 105.709 | 105.709 | 1 |
| whole_run | cgroup_peak | bytes | 1060474880 | 1060474880 | 1060474880 | 1 |
| whole_run | cpu_ms | ms | 127880 | 127880 | 127880 | 1 |
| whole_run | database_file_updates | count | 25 | 25 | 25 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 35 | 35 | 35 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 493109248 | 493109248 | 493109248 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
