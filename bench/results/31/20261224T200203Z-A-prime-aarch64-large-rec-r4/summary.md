# A-prime (aarch64-large-rec-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:02:03+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.307 | 4.307 | 4.307 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.147 | 2.147 | 2.147 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.291 | 4.291 | 4.291 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.307 | 4.307 | 4.307 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.543 | 1.543 | 1.543 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.891 | 0.891 | 0.891 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.127 | 1.127 | 1.127 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.543 | 1.543 | 1.543 | 1 |
| programs_by_service (recording) | latency max | ms | 8.154 | 8.154 | 8.154 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.046 | 1.046 | 1.046 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.291 | 1.291 | 1.291 | 1 |
| programs_by_service (recording) | latency p99 | ms | 2.053 | 2.053 | 2.053 | 1 |
| record_by_id (after stop) | latency max | ms | 66.706 | 66.706 | 66.706 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.893 | 4.893 | 4.893 | 1 |
| record_by_id (after stop) | latency p95 | ms | 36.9 | 36.9 | 36.9 | 1 |
| record_by_id (after stop) | latency p99 | ms | 66.706 | 66.706 | 66.706 | 1 |
| record_by_id (before recording) | latency max | ms | 213.047 | 213.047 | 213.047 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.345 | 1.345 | 1.345 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.749 | 2.749 | 2.749 | 1 |
| record_by_id (before recording) | latency p99 | ms | 213.047 | 213.047 | 213.047 | 1 |
| record_by_id (recording) | latency max | ms | 264.192 | 264.192 | 264.192 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.435 | 1.435 | 1.435 | 1 |
| record_by_id (recording) | latency p95 | ms | 2.387 | 2.387 | 2.387 | 1 |
| record_by_id (recording) | latency p99 | ms | 162.693 | 162.693 | 162.693 | 1 |
| record_delete (recording) | latency max | ms | 248.768 | 248.768 | 248.768 | 1 |
| record_delete (recording) | latency p50 | ms | 1.873 | 1.873 | 1.873 | 1 |
| record_delete (recording) | latency p95 | ms | 88.17 | 88.17 | 88.17 | 1 |
| record_delete (recording) | latency p99 | ms | 248.768 | 248.768 | 248.768 | 1 |
| recording | cgroup_current max | bytes | 958996480 | 958996480 | 958996480 | 1 |
| recording | cgroup_current p50 | bytes | 913133568 | 913133568 | 913133568 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638714 | 638714 | 638714 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 79.787 | 79.787 | 79.787 | 1 |
| recording | start_delay p50 | ms | 20.098 | 20.098 | 20.098 | 1 |
| recording | start_request max | ms | 137.554 | 137.554 | 137.554 | 1 |
| recording | start_request p50 | ms | 18.928 | 18.928 | 18.928 | 1 |
| recording | stop_delay max | ms | 44.818 | 44.818 | 44.818 | 1 |
| recording | stop_delay p50 | ms | -6.417 | -6.417 | -6.417 | 1 |
| recording | stop_request max | ms | 52.112 | 52.112 | 52.112 | 1 |
| recording | stop_request p50 | ms | 0.288 | 0.288 | 0.288 | 1 |
| recording | truncated_bytes max | bytes | 168 | 168 | 168 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 433.611 | 433.611 | 433.611 | 1 |
| records_list (after stop) | latency p50 | ms | 128.238 | 128.238 | 128.238 | 1 |
| records_list (after stop) | latency p95 | ms | 239.541 | 239.541 | 239.541 | 1 |
| records_list (after stop) | latency p99 | ms | 433.611 | 433.611 | 433.611 | 1 |
| records_list (before recording) | latency max | ms | 261.343 | 261.343 | 261.343 | 1 |
| records_list (before recording) | latency p50 | ms | 122.057 | 122.057 | 122.057 | 1 |
| records_list (before recording) | latency p95 | ms | 137.054 | 137.054 | 137.054 | 1 |
| records_list (before recording) | latency p99 | ms | 261.343 | 261.343 | 261.343 | 1 |
| records_list (recording) | latency max | ms | 328.384 | 328.384 | 328.384 | 1 |
| records_list (recording) | latency p50 | ms | 121.595 | 121.595 | 121.595 | 1 |
| records_list (recording) | latency p95 | ms | 126.414 | 126.414 | 126.414 | 1 |
| records_list (recording) | latency p99 | ms | 173.357 | 173.357 | 173.357 | 1 |
| whole_run | cgroup_peak | bytes | 1011957760 | 1011957760 | 1011957760 | 1 |
| whole_run | cpu_ms | ms | 158540 | 158540 | 158540 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 406319104 | 406319104 | 406319104 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
