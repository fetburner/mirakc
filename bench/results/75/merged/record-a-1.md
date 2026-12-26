# fix (x86_64)

- binary: mirakc 4.0.0-dev.0 ace11693998b80abea3b64f2847d46e6c13030bc
- started at: 2026-12-26T11:40:42+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 9.946 | 9.946 | 9.946 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.33 | 3.33 | 3.33 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 7.611 | 7.611 | 7.611 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 9.946 | 9.946 | 9.946 | 1 |
| programs_by_service (before recording) | latency max | ms | 5.159 | 5.159 | 5.159 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.659 | 1.659 | 1.659 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.467 | 2.467 | 2.467 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.171 | 3.171 | 3.171 | 1 |
| programs_by_service (recording) | latency max | ms | 10.265 | 10.265 | 10.265 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.874 | 1.874 | 1.874 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.602 | 2.602 | 2.602 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.05 | 3.05 | 3.05 | 1 |
| record_by_id (after stop) | latency max | ms | 7.09 | 7.09 | 7.09 | 1 |
| record_by_id (after stop) | latency p50 | ms | 3.189 | 3.189 | 3.189 | 1 |
| record_by_id (after stop) | latency p95 | ms | 6.496 | 6.496 | 6.496 | 1 |
| record_by_id (after stop) | latency p99 | ms | 7.09 | 7.09 | 7.09 | 1 |
| record_by_id (before recording) | latency max | ms | 2.62 | 2.62 | 2.62 | 1 |
| record_by_id (before recording) | latency p50 | ms | 0.812 | 0.812 | 0.812 | 1 |
| record_by_id (before recording) | latency p95 | ms | 1.215 | 1.215 | 1.215 | 1 |
| record_by_id (before recording) | latency p99 | ms | 1.769 | 1.769 | 1.769 | 1 |
| record_by_id (recording) | latency max | ms | 5.515 | 5.515 | 5.515 | 1 |
| record_by_id (recording) | latency p50 | ms | 0.78 | 0.78 | 0.78 | 1 |
| record_by_id (recording) | latency p95 | ms | 1.244 | 1.244 | 1.244 | 1 |
| record_by_id (recording) | latency p99 | ms | 1.616 | 1.616 | 1.616 | 1 |
| record_delete (recording) | latency max | ms | 24.541 | 24.541 | 24.541 | 1 |
| record_delete (recording) | latency p50 | ms | 2.042 | 2.042 | 2.042 | 1 |
| record_delete (recording) | latency p95 | ms | 22.698 | 22.698 | 22.698 | 1 |
| record_delete (recording) | latency p99 | ms | 24.541 | 24.541 | 24.541 | 1 |
| recording | cgroup_current max | bytes | 508997632 | 508997632 | 508997632 | 1 |
| recording | cgroup_current p50 | bytes | 507871232 | 507871232 | 507871232 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 425809 | 425809 | 425809 | 1 |
| recording | packets p50 | packets | 425461 | 425461 | 425461 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 44.925 | 44.925 | 44.925 | 1 |
| recording | start_delay p50 | ms | 27.82 | 27.82 | 27.82 | 1 |
| recording | start_request max | ms | 24.05 | 24.05 | 24.05 | 1 |
| recording | start_request p50 | ms | 8.664 | 8.664 | 8.664 | 1 |
| recording | stop_delay max | ms | 0.919 | 0.919 | 0.919 | 1 |
| recording | stop_delay p50 | ms | -3.129 | -3.129 | -3.129 | 1 |
| recording | stop_request max | ms | 2.574 | 2.574 | 2.574 | 1 |
| recording | stop_request p50 | ms | 0.571 | 0.571 | 0.571 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 48 | 48 | 48 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 9.756 | 9.756 | 9.756 | 1 |
| records_list (after stop) | latency p50 | ms | 3.502 | 3.502 | 3.502 | 1 |
| records_list (after stop) | latency p95 | ms | 7.158 | 7.158 | 7.158 | 1 |
| records_list (after stop) | latency p99 | ms | 9.756 | 9.756 | 9.756 | 1 |
| records_list (before recording) | latency max | ms | 4.288 | 4.288 | 4.288 | 1 |
| records_list (before recording) | latency p50 | ms | 3.056 | 3.056 | 3.056 | 1 |
| records_list (before recording) | latency p95 | ms | 3.851 | 3.851 | 3.851 | 1 |
| records_list (before recording) | latency p99 | ms | 4.211 | 4.211 | 4.211 | 1 |
| records_list (recording) | latency max | ms | 18.559 | 18.559 | 18.559 | 1 |
| records_list (recording) | latency p50 | ms | 2.75 | 2.75 | 2.75 | 1 |
| records_list (recording) | latency p95 | ms | 3.461 | 3.461 | 3.461 | 1 |
| records_list (recording) | latency p99 | ms | 4.297 | 4.297 | 4.297 | 1 |
| whole_run | cgroup_peak | bytes | 533446656 | 533446656 | 533446656 | 1 |
| whole_run | cpu_ms | ms | 20620 | 20620 | 20620 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 16 | 16 | 16 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 173801472 | 173801472 | 173801472 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
