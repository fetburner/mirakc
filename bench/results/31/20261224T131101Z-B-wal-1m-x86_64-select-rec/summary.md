# B-wal-1m (x86_64-select-rec)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:11:01+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 114.313 | 114.313 | 114.313 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.27 | 4.27 | 4.27 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 6.196 | 6.196 | 6.196 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 114.313 | 114.313 | 114.313 | 1 |
| programs_by_service (before recording) | latency max | ms | 10.898 | 10.898 | 10.898 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.204 | 1.204 | 1.204 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 5.595 | 5.595 | 5.595 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 9.087 | 9.087 | 9.087 | 1 |
| programs_by_service (recording) | latency max | ms | 8.743 | 8.743 | 8.743 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.348 | 1.348 | 1.348 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.853 | 1.853 | 1.853 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.822 | 2.822 | 2.822 | 1 |
| record_by_id (after stop) | latency max | ms | 10.547 | 10.547 | 10.547 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.918 | 5.918 | 5.918 | 1 |
| record_by_id (after stop) | latency p95 | ms | 8.956 | 8.956 | 8.956 | 1 |
| record_by_id (after stop) | latency p99 | ms | 10.547 | 10.547 | 10.547 | 1 |
| record_by_id (before recording) | latency max | ms | 13.184 | 13.184 | 13.184 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.783 | 2.783 | 2.783 | 1 |
| record_by_id (before recording) | latency p95 | ms | 9.808 | 9.808 | 9.808 | 1 |
| record_by_id (before recording) | latency p99 | ms | 11.528 | 11.528 | 11.528 | 1 |
| record_by_id (recording) | latency max | ms | 36.154 | 36.154 | 36.154 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.818 | 2.818 | 2.818 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.884 | 3.884 | 3.884 | 1 |
| record_by_id (recording) | latency p99 | ms | 10.485 | 10.485 | 10.485 | 1 |
| record_delete (recording) | latency max | ms | 158.679 | 158.679 | 158.679 | 1 |
| record_delete (recording) | latency p50 | ms | 3.551 | 3.551 | 3.551 | 1 |
| record_delete (recording) | latency p95 | ms | 53.33 | 53.33 | 53.33 | 1 |
| record_delete (recording) | latency p99 | ms | 158.679 | 158.679 | 158.679 | 1 |
| recording | cgroup_current max | bytes | 1000509440 | 1000509440 | 1000509440 | 1 |
| recording | cgroup_current p50 | bytes | 949202944 | 949202944 | 949202944 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 639847 | 639847 | 639847 | 1 |
| recording | packets p50 | packets | 638627 | 638627 | 638627 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 79.105 | 79.105 | 79.105 | 1 |
| recording | start_delay p50 | ms | 27.371 | 27.371 | 27.371 | 1 |
| recording | start_request max | ms | 56.075 | 56.075 | 56.075 | 1 |
| recording | start_request p50 | ms | 6.242 | 6.242 | 6.242 | 1 |
| recording | stop_delay max | ms | 39.372 | 39.372 | 39.372 | 1 |
| recording | stop_delay p50 | ms | -6.618 | -6.618 | -6.618 | 1 |
| recording | stop_request max | ms | 49.434 | 49.434 | 49.434 | 1 |
| recording | stop_request p50 | ms | 0.81 | 0.81 | 0.81 | 1 |
| recording | truncated_bytes max | bytes | 132 | 132 | 132 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 209.677 | 209.677 | 209.677 | 1 |
| records_list (after stop) | latency p50 | ms | 96.101 | 96.101 | 96.101 | 1 |
| records_list (after stop) | latency p95 | ms | 144.996 | 144.996 | 144.996 | 1 |
| records_list (after stop) | latency p99 | ms | 209.677 | 209.677 | 209.677 | 1 |
| records_list (before recording) | latency max | ms | 147.172 | 147.172 | 147.172 | 1 |
| records_list (before recording) | latency p50 | ms | 83.842 | 83.842 | 83.842 | 1 |
| records_list (before recording) | latency p95 | ms | 92.452 | 92.452 | 92.452 | 1 |
| records_list (before recording) | latency p99 | ms | 137.328 | 137.328 | 137.328 | 1 |
| records_list (recording) | latency max | ms | 132.225 | 132.225 | 132.225 | 1 |
| records_list (recording) | latency p50 | ms | 82.415 | 82.415 | 82.415 | 1 |
| records_list (recording) | latency p95 | ms | 90.052 | 90.052 | 90.052 | 1 |
| records_list (recording) | latency p99 | ms | 110.411 | 110.411 | 110.411 | 1 |
| schedule_add (after stop) | latency max | ms | 137.843 | 137.843 | 137.843 | 1 |
| schedule_add (after stop) | latency p50 | ms | 10.564 | 10.564 | 10.564 | 1 |
| schedule_add (after stop) | latency p95 | ms | 108.757 | 108.757 | 108.757 | 1 |
| schedule_add (after stop) | latency p99 | ms | 137.843 | 137.843 | 137.843 | 1 |
| schedule_add (before recording) | latency max | ms | 21.465 | 21.465 | 21.465 | 1 |
| schedule_add (before recording) | latency p50 | ms | 12.337 | 12.337 | 12.337 | 1 |
| schedule_add (before recording) | latency p95 | ms | 19.578 | 19.578 | 19.578 | 1 |
| schedule_add (before recording) | latency p99 | ms | 20.488 | 20.488 | 20.488 | 1 |
| schedule_add (recording) | latency max | ms | 142.476 | 142.476 | 142.476 | 1 |
| schedule_add (recording) | latency p50 | ms | 11.348 | 11.348 | 11.348 | 1 |
| schedule_add (recording) | latency p95 | ms | 14.158 | 14.158 | 14.158 | 1 |
| schedule_add (recording) | latency p99 | ms | 106.847 | 106.847 | 106.847 | 1 |
| whole_run | cgroup_peak | bytes | 1026949120 | 1026949120 | 1026949120 | 1 |
| whole_run | cpu_ms | ms | 128400 | 128400 | 128400 | 1 |
| whole_run | database_file_updates | count | 25 | 25 | 25 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 458670080 | 458670080 | 458670080 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
