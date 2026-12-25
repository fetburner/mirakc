# B-wal (aarch64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:46:41+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.744 | 10.744 | 10.744 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.204 | 6.204 | 6.204 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.166 | 10.166 | 10.166 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.744 | 10.744 | 10.744 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.823 | 1.823 | 1.823 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.249 | 1.249 | 1.249 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.681 | 1.681 | 1.681 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.823 | 1.823 | 1.823 | 1 |
| programs_by_service (recording) | latency max | ms | 6.381 | 6.381 | 6.381 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.578 | 1.578 | 1.578 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.195 | 2.195 | 2.195 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.451 | 2.451 | 2.451 | 1 |
| record_by_id (after stop) | latency max | ms | 15.001 | 15.001 | 15.001 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.612 | 7.612 | 7.612 | 1 |
| record_by_id (after stop) | latency p95 | ms | 11.892 | 11.892 | 11.892 | 1 |
| record_by_id (after stop) | latency p99 | ms | 15.001 | 15.001 | 15.001 | 1 |
| record_by_id (before recording) | latency max | ms | 29.073 | 29.073 | 29.073 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.67 | 2.67 | 2.67 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.352 | 3.352 | 3.352 | 1 |
| record_by_id (before recording) | latency p99 | ms | 29.073 | 29.073 | 29.073 | 1 |
| record_by_id (recording) | latency max | ms | 635.282 | 635.282 | 635.282 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.658 | 2.658 | 2.658 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.312 | 3.312 | 3.312 | 1 |
| record_by_id (recording) | latency p99 | ms | 13.361 | 13.361 | 13.361 | 1 |
| record_delete (recording) | latency max | ms | 130.395 | 130.395 | 130.395 | 1 |
| record_delete (recording) | latency p50 | ms | 11.6 | 11.6 | 11.6 | 1 |
| record_delete (recording) | latency p95 | ms | 71.757 | 71.757 | 71.757 | 1 |
| record_delete (recording) | latency p99 | ms | 130.395 | 130.395 | 130.395 | 1 |
| recording | cgroup_current max | bytes | 816906240 | 816906240 | 816906240 | 1 |
| recording | cgroup_current p50 | bytes | 799846400 | 799846400 | 799846400 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638976 | 638976 | 638976 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 90.853 | 90.853 | 90.853 | 1 |
| recording | start_delay p50 | ms | 26.614 | 26.614 | 26.614 | 1 |
| recording | start_request max | ms | 140.503 | 140.503 | 140.503 | 1 |
| recording | start_request p50 | ms | 6.903 | 6.903 | 6.903 | 1 |
| recording | stop_delay max | ms | 31.488 | 31.488 | 31.488 | 1 |
| recording | stop_delay p50 | ms | -5.937 | -5.937 | -5.937 | 1 |
| recording | stop_request max | ms | 40.894 | 40.894 | 40.894 | 1 |
| recording | stop_request p50 | ms | 1.355 | 1.355 | 1.355 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 84 | 84 | 84 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 311.614 | 311.614 | 311.614 | 1 |
| records_list (after stop) | latency p50 | ms | 112.508 | 112.508 | 112.508 | 1 |
| records_list (after stop) | latency p95 | ms | 219.719 | 219.719 | 219.719 | 1 |
| records_list (after stop) | latency p99 | ms | 311.614 | 311.614 | 311.614 | 1 |
| records_list (before recording) | latency max | ms | 149.059 | 149.059 | 149.059 | 1 |
| records_list (before recording) | latency p50 | ms | 95.144 | 95.144 | 95.144 | 1 |
| records_list (before recording) | latency p95 | ms | 104.082 | 104.082 | 104.082 | 1 |
| records_list (before recording) | latency p99 | ms | 149.059 | 149.059 | 149.059 | 1 |
| records_list (recording) | latency max | ms | 218.4 | 218.4 | 218.4 | 1 |
| records_list (recording) | latency p50 | ms | 95.522 | 95.522 | 95.522 | 1 |
| records_list (recording) | latency p95 | ms | 102.449 | 102.449 | 102.449 | 1 |
| records_list (recording) | latency p99 | ms | 158.59 | 158.59 | 158.59 | 1 |
| whole_run | cgroup_peak | bytes | 853946368 | 853946368 | 853946368 | 1 |
| whole_run | cpu_ms | ms | 133190 | 133190 | 133190 | 1 |
| whole_run | database_file_updates | count | 8 | 8 | 8 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 311644160 | 311644160 | 311644160 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
