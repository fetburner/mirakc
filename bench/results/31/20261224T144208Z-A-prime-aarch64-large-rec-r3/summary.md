# A-prime (aarch64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T14:42:08+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 129.012 | 129.012 | 129.012 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.258 | 6.258 | 6.258 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.784 | 10.784 | 10.784 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 129.012 | 129.012 | 129.012 | 1 |
| programs_by_service (before recording) | latency max | ms | 9.161 | 9.161 | 9.161 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.326 | 1.326 | 1.326 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.789 | 1.789 | 1.789 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 9.161 | 9.161 | 9.161 | 1 |
| programs_by_service (recording) | latency max | ms | 20.978 | 20.978 | 20.978 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.651 | 1.651 | 1.651 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.305 | 2.305 | 2.305 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.02 | 3.02 | 3.02 | 1 |
| record_by_id (after stop) | latency max | ms | 410.753 | 410.753 | 410.753 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.372 | 7.372 | 7.372 | 1 |
| record_by_id (after stop) | latency p95 | ms | 122.752 | 122.752 | 122.752 | 1 |
| record_by_id (after stop) | latency p99 | ms | 410.753 | 410.753 | 410.753 | 1 |
| record_by_id (before recording) | latency max | ms | 459.432 | 459.432 | 459.432 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.592 | 2.592 | 2.592 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.008 | 3.008 | 3.008 | 1 |
| record_by_id (before recording) | latency p99 | ms | 459.432 | 459.432 | 459.432 | 1 |
| record_by_id (recording) | latency max | ms | 1055.889 | 1055.889 | 1055.889 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.589 | 2.589 | 2.589 | 1 |
| record_by_id (recording) | latency p95 | ms | 46.803 | 46.803 | 46.803 | 1 |
| record_by_id (recording) | latency p99 | ms | 378.963 | 378.963 | 378.963 | 1 |
| record_delete (recording) | latency max | ms | 372.231 | 372.231 | 372.231 | 1 |
| record_delete (recording) | latency p50 | ms | 15.058 | 15.058 | 15.058 | 1 |
| record_delete (recording) | latency p95 | ms | 238.606 | 238.606 | 238.606 | 1 |
| record_delete (recording) | latency p99 | ms | 372.231 | 372.231 | 372.231 | 1 |
| recording | cgroup_current max | bytes | 1461194752 | 1461194752 | 1461194752 | 1 |
| recording | cgroup_current p50 | bytes | 1408090112 | 1408090112 | 1408090112 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 641590 | 641590 | 641590 | 1 |
| recording | packets p50 | packets | 639673 | 639673 | 639673 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 393.726 | 393.726 | 393.726 | 1 |
| recording | start_delay p50 | ms | 30.002 | 30.002 | 30.002 | 1 |
| recording | start_request max | ms | 389.157 | 389.157 | 389.157 | 1 |
| recording | start_request p50 | ms | 25.77 | 25.77 | 25.77 | 1 |
| recording | stop_delay max | ms | 101.219 | 101.219 | 101.219 | 1 |
| recording | stop_delay p50 | ms | -5.299 | -5.299 | -5.299 | 1 |
| recording | stop_request max | ms | 120.211 | 120.211 | 120.211 | 1 |
| recording | stop_request p50 | ms | 0.503 | 0.503 | 0.503 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 92 | 92 | 92 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 276.611 | 276.611 | 276.611 | 1 |
| records_list (after stop) | latency p50 | ms | 168.609 | 168.609 | 168.609 | 1 |
| records_list (after stop) | latency p95 | ms | 216.767 | 216.767 | 216.767 | 1 |
| records_list (after stop) | latency p99 | ms | 276.611 | 276.611 | 276.611 | 1 |
| records_list (before recording) | latency max | ms | 230.868 | 230.868 | 230.868 | 1 |
| records_list (before recording) | latency p50 | ms | 151.324 | 151.324 | 151.324 | 1 |
| records_list (before recording) | latency p95 | ms | 157.83 | 157.83 | 157.83 | 1 |
| records_list (before recording) | latency p99 | ms | 230.868 | 230.868 | 230.868 | 1 |
| records_list (recording) | latency max | ms | 1028.694 | 1028.694 | 1028.694 | 1 |
| records_list (recording) | latency p50 | ms | 152.827 | 152.827 | 152.827 | 1 |
| records_list (recording) | latency p95 | ms | 161.238 | 161.238 | 161.238 | 1 |
| records_list (recording) | latency p99 | ms | 267.365 | 267.365 | 267.365 | 1 |
| whole_run | cgroup_peak | bytes | 1532227584 | 1532227584 | 1532227584 | 1 |
| whole_run | cpu_ms | ms | 173100 | 173100 | 173100 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 912109568 | 912109568 | 912109568 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
