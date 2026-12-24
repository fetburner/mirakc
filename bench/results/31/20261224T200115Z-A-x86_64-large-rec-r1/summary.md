# A (x86_64-large-rec-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:01:15+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 9.132 | 9.132 | 9.132 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.526 | 2.526 | 2.526 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 5.779 | 5.779 | 5.779 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 9.132 | 9.132 | 9.132 | 1 |
| programs_by_service (before recording) | latency max | ms | 16.409 | 16.409 | 16.409 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.636 | 1.636 | 1.636 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 3.828 | 3.828 | 3.828 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 16.409 | 16.409 | 16.409 | 1 |
| programs_by_service (recording) | latency max | ms | 13.786 | 13.786 | 13.786 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.66 | 1.66 | 1.66 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.183 | 2.183 | 2.183 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.373 | 3.373 | 3.373 | 1 |
| record_by_id (after stop) | latency max | ms | 1246.84 | 1246.84 | 1246.84 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.39 | 7.39 | 7.39 | 1 |
| record_by_id (after stop) | latency p95 | ms | 308.748 | 308.748 | 308.748 | 1 |
| record_by_id (after stop) | latency p99 | ms | 1246.84 | 1246.84 | 1246.84 | 1 |
| record_by_id (before recording) | latency max | ms | 498.722 | 498.722 | 498.722 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.934 | 1.934 | 1.934 | 1 |
| record_by_id (before recording) | latency p95 | ms | 452.234 | 452.234 | 452.234 | 1 |
| record_by_id (before recording) | latency p99 | ms | 498.722 | 498.722 | 498.722 | 1 |
| record_by_id (recording) | latency max | ms | 1687.738 | 1687.738 | 1687.738 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.184 | 2.184 | 2.184 | 1 |
| record_by_id (recording) | latency p95 | ms | 255.521 | 255.521 | 255.521 | 1 |
| record_by_id (recording) | latency p99 | ms | 517.119 | 517.119 | 517.119 | 1 |
| record_delete (recording) | latency max | ms | 616.924 | 616.924 | 616.924 | 1 |
| record_delete (recording) | latency p50 | ms | 28.598 | 28.598 | 28.598 | 1 |
| record_delete (recording) | latency p95 | ms | 413.049 | 413.049 | 413.049 | 1 |
| record_delete (recording) | latency p99 | ms | 616.924 | 616.924 | 616.924 | 1 |
| recording | cgroup_current max | bytes | 842338304 | 842338304 | 842338304 | 1 |
| recording | cgroup_current p50 | bytes | 815243264 | 815243264 | 815243264 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 644727 | 644727 | 644727 | 1 |
| recording | packets p50 | packets | 640893 | 640893 | 640893 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 439.001 | 439.001 | 439.001 | 1 |
| recording | start_delay p50 | ms | 32.141 | 32.141 | 32.141 | 1 |
| recording | start_request max | ms | 428.215 | 428.215 | 428.215 | 1 |
| recording | start_request p50 | ms | 62.73 | 62.73 | 62.73 | 1 |
| recording | stop_delay max | ms | 389.074 | 389.074 | 389.074 | 1 |
| recording | stop_delay p50 | ms | -2.259 | -2.259 | -2.259 | 1 |
| recording | stop_request max | ms | 392.816 | 392.816 | 392.816 | 1 |
| recording | stop_request p50 | ms | 1.223 | 1.223 | 1.223 | 1 |
| recording | truncated_bytes max | bytes | 176 | 176 | 176 | 1 |
| recording | truncated_bytes p50 | bytes | 60 | 60 | 60 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 849.64 | 849.64 | 849.64 | 1 |
| records_list (after stop) | latency p50 | ms | 501.964 | 501.964 | 501.964 | 1 |
| records_list (after stop) | latency p95 | ms | 847.075 | 847.075 | 847.075 | 1 |
| records_list (after stop) | latency p99 | ms | 849.64 | 849.64 | 849.64 | 1 |
| records_list (before recording) | latency max | ms | 658.964 | 658.964 | 658.964 | 1 |
| records_list (before recording) | latency p50 | ms | 474.722 | 474.722 | 474.722 | 1 |
| records_list (before recording) | latency p95 | ms | 562.754 | 562.754 | 562.754 | 1 |
| records_list (before recording) | latency p99 | ms | 658.964 | 658.964 | 658.964 | 1 |
| records_list (recording) | latency max | ms | 928.477 | 928.477 | 928.477 | 1 |
| records_list (recording) | latency p50 | ms | 476.068 | 476.068 | 476.068 | 1 |
| records_list (recording) | latency p95 | ms | 563.636 | 563.636 | 563.636 | 1 |
| records_list (recording) | latency p99 | ms | 779.172 | 779.172 | 779.172 | 1 |
| whole_run | cgroup_peak | bytes | 875782144 | 875782144 | 875782144 | 1 |
| whole_run | cpu_ms | ms | 266850 | 266850 | 266850 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 316989440 | 316989440 | 316989440 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
