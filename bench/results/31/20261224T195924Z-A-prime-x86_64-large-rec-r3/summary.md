# A-prime (x86_64-large-rec-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T19:59:25+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 104.514 | 104.514 | 104.514 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.659 | 2.659 | 2.659 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.961 | 4.961 | 4.961 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 104.514 | 104.514 | 104.514 | 1 |
| programs_by_service (before recording) | latency max | ms | 4.965 | 4.965 | 4.965 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.017 | 1.017 | 1.017 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.37 | 1.37 | 1.37 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 4.965 | 4.965 | 4.965 | 1 |
| programs_by_service (recording) | latency max | ms | 8.92 | 8.92 | 8.92 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.165 | 1.165 | 1.165 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.493 | 1.493 | 1.493 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.761 | 1.761 | 1.761 | 1 |
| record_by_id (after stop) | latency max | ms | 36.868 | 36.868 | 36.868 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.755 | 4.755 | 4.755 | 1 |
| record_by_id (after stop) | latency p95 | ms | 29.587 | 29.587 | 29.587 | 1 |
| record_by_id (after stop) | latency p99 | ms | 36.868 | 36.868 | 36.868 | 1 |
| record_by_id (before recording) | latency max | ms | 93.8 | 93.8 | 93.8 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.102 | 1.102 | 1.102 | 1 |
| record_by_id (before recording) | latency p95 | ms | 2.09 | 2.09 | 2.09 | 1 |
| record_by_id (before recording) | latency p99 | ms | 93.8 | 93.8 | 93.8 | 1 |
| record_by_id (recording) | latency max | ms | 96.138 | 96.138 | 96.138 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.11 | 1.11 | 1.11 | 1 |
| record_by_id (recording) | latency p95 | ms | 1.989 | 1.989 | 1.989 | 1 |
| record_by_id (recording) | latency p99 | ms | 34.172 | 34.172 | 34.172 | 1 |
| record_delete (recording) | latency max | ms | 103.218 | 103.218 | 103.218 | 1 |
| record_delete (recording) | latency p50 | ms | 2.02 | 2.02 | 2.02 | 1 |
| record_delete (recording) | latency p95 | ms | 79.365 | 79.365 | 79.365 | 1 |
| record_delete (recording) | latency p99 | ms | 103.218 | 103.218 | 103.218 | 1 |
| recording | cgroup_current max | bytes | 931356672 | 931356672 | 931356672 | 1 |
| recording | cgroup_current p50 | bytes | 927424512 | 927424512 | 927424512 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640893 | 640893 | 640893 | 1 |
| recording | packets p50 | packets | 638801 | 638801 | 638801 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 113.646 | 113.646 | 113.646 | 1 |
| recording | start_delay p50 | ms | 25.731 | 25.731 | 25.731 | 1 |
| recording | start_request max | ms | 115.947 | 115.947 | 115.947 | 1 |
| recording | start_request p50 | ms | 13.717 | 13.717 | 13.717 | 1 |
| recording | stop_delay max | ms | 64.588 | 64.588 | 64.588 | 1 |
| recording | stop_delay p50 | ms | -3.691 | -3.691 | -3.691 | 1 |
| recording | stop_request max | ms | 79.78 | 79.78 | 79.78 | 1 |
| recording | stop_request p50 | ms | 0.423 | 0.423 | 0.423 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 250.564 | 250.564 | 250.564 | 1 |
| records_list (after stop) | latency p50 | ms | 128.769 | 128.769 | 128.769 | 1 |
| records_list (after stop) | latency p95 | ms | 202.586 | 202.586 | 202.586 | 1 |
| records_list (after stop) | latency p99 | ms | 250.564 | 250.564 | 250.564 | 1 |
| records_list (before recording) | latency max | ms | 158.68 | 158.68 | 158.68 | 1 |
| records_list (before recording) | latency p50 | ms | 115.894 | 115.894 | 115.894 | 1 |
| records_list (before recording) | latency p95 | ms | 125.324 | 125.324 | 125.324 | 1 |
| records_list (before recording) | latency p99 | ms | 158.68 | 158.68 | 158.68 | 1 |
| records_list (recording) | latency max | ms | 185.596 | 185.596 | 185.596 | 1 |
| records_list (recording) | latency p50 | ms | 117.573 | 117.573 | 117.573 | 1 |
| records_list (recording) | latency p95 | ms | 123.112 | 123.112 | 123.112 | 1 |
| records_list (recording) | latency p99 | ms | 159.97 | 159.97 | 159.97 | 1 |
| whole_run | cgroup_peak | bytes | 996106240 | 996106240 | 996106240 | 1 |
| whole_run | cpu_ms | ms | 158600 | 158600 | 158600 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 412708864 | 412708864 | 412708864 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
