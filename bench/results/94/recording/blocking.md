# blocking (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T18:31:10+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 3 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 3 |
| programs_by_service (after stop) | latency max | ms | 6.953 | 5.577 | 9.653 | 3 |
| programs_by_service (after stop) | latency p50 | ms | 2.817 | 2.761 | 3.631 | 3 |
| programs_by_service (after stop) | latency p95 | ms | 5.154 | 5.026 | 8.001 | 3 |
| programs_by_service (after stop) | latency p99 | ms | 6.953 | 5.577 | 9.653 | 3 |
| programs_by_service (before recording) | latency max | ms | 7.525 | 6.829 | 12.432 | 3 |
| programs_by_service (before recording) | latency p50 | ms | 1.432 | 1.413 | 1.541 | 3 |
| programs_by_service (before recording) | latency p95 | ms | 1.997 | 1.805 | 2.056 | 3 |
| programs_by_service (before recording) | latency p99 | ms | 6.018 | 4.347 | 6.761 | 3 |
| programs_by_service (recording) | latency max | ms | 22.948 | 14.143 | 23.919 | 3 |
| programs_by_service (recording) | latency p50 | ms | 1.398 | 1.368 | 1.431 | 3 |
| programs_by_service (recording) | latency p95 | ms | 1.799 | 1.796 | 1.829 | 3 |
| programs_by_service (recording) | latency p99 | ms | 8.657 | 5.373 | 12.408 | 3 |
| record_by_id (after stop) | latency max | ms | 13.88 | 8.821 | 17.229 | 3 |
| record_by_id (after stop) | latency p50 | ms | 3.998 | 3.079 | 5.622 | 3 |
| record_by_id (after stop) | latency p95 | ms | 7.835 | 7.294 | 14.618 | 3 |
| record_by_id (after stop) | latency p99 | ms | 13.88 | 8.821 | 17.229 | 3 |
| record_by_id (before recording) | latency max | ms | 38.647 | 18.872 | 58.76 | 3 |
| record_by_id (before recording) | latency p50 | ms | 1.36 | 1.343 | 1.53 | 3 |
| record_by_id (before recording) | latency p95 | ms | 1.971 | 1.969 | 2.301 | 3 |
| record_by_id (before recording) | latency p99 | ms | 18.769 | 10.584 | 20.222 | 3 |
| record_by_id (recording) | latency max | ms | 28.678 | 15.848 | 31.798 | 3 |
| record_by_id (recording) | latency p50 | ms | 1.28 | 1.25 | 1.423 | 3 |
| record_by_id (recording) | latency p95 | ms | 1.996 | 1.854 | 1.997 | 3 |
| record_by_id (recording) | latency p99 | ms | 10.054 | 8.712 | 14.9 | 3 |
| record_delete (recording) | latency max | ms | 20.687 | 19.556 | 23.772 | 3 |
| record_delete (recording) | latency p50 | ms | 2.263 | 2.203 | 2.323 | 3 |
| record_delete (recording) | latency p95 | ms | 18.974 | 17.664 | 19.372 | 3 |
| record_delete (recording) | latency p99 | ms | 20.687 | 19.556 | 23.772 | 3 |
| recording | cgroup_current max | bytes | 292601856 | 273936384 | 294215680 | 3 |
| recording | cgroup_current p50 | bytes | 291676160 | 272973824 | 293003264 | 3 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 3 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 3 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 3 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 3 |
| recording | packets max | packets | 212817 | 212817 | 212817 | 3 |
| recording | packets p50 | packets | 212643 | 212643 | 212817 | 3 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 3 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 3 |
| recording | start_delay max | ms | 31.372 | 29.94 | 35.109 | 3 |
| recording | start_delay p50 | ms | 25.841 | 25.569 | 26.296 | 3 |
| recording | start_request max | ms | 15.278 | 14.593 | 17.328 | 3 |
| recording | start_request p50 | ms | 7.153 | 5.851 | 7.294 | 3 |
| recording | stop_delay max | ms | 0.706 | -0.995 | 0.941 | 3 |
| recording | stop_delay p50 | ms | -10.34 | -11 | -9.557 | 3 |
| recording | stop_request max | ms | 4.054 | 1.875 | 19.967 | 3 |
| recording | stop_request p50 | ms | 0.858 | 0.722 | 1.463 | 3 |
| recording | truncated_bytes max | bytes | 132 | 132 | 132 | 3 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 132 | 3 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 3 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 3 |
| records_list (after stop) | latency max | ms | 20.871 | 19.415 | 28.199 | 3 |
| records_list (after stop) | latency p50 | ms | 14.752 | 14.723 | 15.085 | 3 |
| records_list (after stop) | latency p95 | ms | 18.829 | 17.852 | 20.261 | 3 |
| records_list (after stop) | latency p99 | ms | 20.871 | 19.415 | 28.199 | 3 |
| records_list (before recording) | latency max | ms | 33.896 | 21.914 | 42.982 | 3 |
| records_list (before recording) | latency p50 | ms | 11.018 | 10.853 | 11.622 | 3 |
| records_list (before recording) | latency p95 | ms | 14.47 | 14.043 | 14.768 | 3 |
| records_list (before recording) | latency p99 | ms | 16.866 | 16.186 | 26.875 | 3 |
| records_list (recording) | latency max | ms | 42.634 | 32.086 | 49.927 | 3 |
| records_list (recording) | latency p50 | ms | 10.75 | 10.652 | 11.601 | 3 |
| records_list (recording) | latency p95 | ms | 14.271 | 13.734 | 14.28 | 3 |
| records_list (recording) | latency p99 | ms | 18.159 | 16.098 | 20.402 | 3 |
| whole_run | cgroup_peak | bytes | 315912192 | 297582592 | 317702144 | 3 |
| whole_run | cpu_ms | ms | 18330 | 17960 | 18480 | 3 |
| whole_run | database_file_updates | count | 0 | 0 | 0 | 3 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 3 |
| whole_run | epg_updates | count | 10 | 10 | 10 | 3 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 3 |
| whole_run | peak_rss | bytes | 112713728 | 94158848 | 114057216 | 3 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
