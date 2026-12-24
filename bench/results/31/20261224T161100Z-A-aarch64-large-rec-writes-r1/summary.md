# A (aarch64-large-rec-writes-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T16:11:01+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 75.247 | 75.247 | 75.247 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.463 | 3.463 | 3.463 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.086 | 11.086 | 11.086 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 75.247 | 75.247 | 75.247 | 1 |
| programs_by_service (before recording) | latency max | ms | 16.406 | 16.406 | 16.406 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.843 | 1.843 | 1.843 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.593 | 2.593 | 2.593 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 16.406 | 16.406 | 16.406 | 1 |
| programs_by_service (recording) | latency max | ms | 9.366 | 9.366 | 9.366 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.829 | 1.829 | 1.829 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.968 | 2.968 | 2.968 | 1 |
| programs_by_service (recording) | latency p99 | ms | 5.949 | 5.949 | 5.949 | 1 |
| record_by_id (after stop) | latency max | ms | 368.323 | 368.323 | 368.323 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.673 | 8.673 | 8.673 | 1 |
| record_by_id (after stop) | latency p95 | ms | 360.69 | 360.69 | 360.69 | 1 |
| record_by_id (after stop) | latency p99 | ms | 368.323 | 368.323 | 368.323 | 1 |
| record_by_id (before recording) | latency max | ms | 161.66 | 161.66 | 161.66 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.6 | 2.6 | 2.6 | 1 |
| record_by_id (before recording) | latency p95 | ms | 63.382 | 63.382 | 63.382 | 1 |
| record_by_id (before recording) | latency p99 | ms | 161.66 | 161.66 | 161.66 | 1 |
| record_by_id (recording) | latency max | ms | 714.915 | 714.915 | 714.915 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.644 | 2.644 | 2.644 | 1 |
| record_by_id (recording) | latency p95 | ms | 33.189 | 33.189 | 33.189 | 1 |
| record_by_id (recording) | latency p99 | ms | 258.872 | 258.872 | 258.872 | 1 |
| record_delete (recording) | latency max | ms | 446.907 | 446.907 | 446.907 | 1 |
| record_delete (recording) | latency p50 | ms | 16.477 | 16.477 | 16.477 | 1 |
| record_delete (recording) | latency p95 | ms | 371.647 | 371.647 | 371.647 | 1 |
| record_delete (recording) | latency p99 | ms | 446.907 | 446.907 | 446.907 | 1 |
| recording | cgroup_current max | bytes | 846901248 | 846901248 | 846901248 | 1 |
| recording | cgroup_current p50 | bytes | 838131712 | 838131712 | 838131712 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 646645 | 646645 | 646645 | 1 |
| recording | packets p50 | packets | 644030 | 644030 | 644030 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 465.024 | 465.024 | 465.024 | 1 |
| recording | start_delay p50 | ms | 32.076 | 32.076 | 32.076 | 1 |
| recording | start_request max | ms | 450.776 | 450.776 | 450.776 | 1 |
| recording | start_request p50 | ms | 107.657 | 107.657 | 107.657 | 1 |
| recording | stop_delay max | ms | 387.894 | 387.894 | 387.894 | 1 |
| recording | stop_delay p50 | ms | -3.08 | -3.08 | -3.08 | 1 |
| recording | stop_request max | ms | 400.376 | 400.376 | 400.376 | 1 |
| recording | stop_request p50 | ms | 5.254 | 5.254 | 5.254 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 120 | 120 | 120 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 915.288 | 915.288 | 915.288 | 1 |
| records_list (after stop) | latency p50 | ms | 481.679 | 481.679 | 481.679 | 1 |
| records_list (after stop) | latency p95 | ms | 905.151 | 905.151 | 905.151 | 1 |
| records_list (after stop) | latency p99 | ms | 915.288 | 915.288 | 915.288 | 1 |
| records_list (before recording) | latency max | ms | 576.421 | 576.421 | 576.421 | 1 |
| records_list (before recording) | latency p50 | ms | 466.04 | 466.04 | 466.04 | 1 |
| records_list (before recording) | latency p95 | ms | 501.398 | 501.398 | 501.398 | 1 |
| records_list (before recording) | latency p99 | ms | 576.421 | 576.421 | 576.421 | 1 |
| records_list (recording) | latency max | ms | 762.304 | 762.304 | 762.304 | 1 |
| records_list (recording) | latency p50 | ms | 480.791 | 480.791 | 480.791 | 1 |
| records_list (recording) | latency p95 | ms | 545.241 | 545.241 | 545.241 | 1 |
| records_list (recording) | latency p99 | ms | 616.193 | 616.193 | 616.193 | 1 |
| schedule_add (after stop) | latency max | ms | 786.074 | 786.074 | 786.074 | 1 |
| schedule_add (after stop) | latency p50 | ms | 296.951 | 296.951 | 296.951 | 1 |
| schedule_add (after stop) | latency p95 | ms | 678.463 | 678.463 | 678.463 | 1 |
| schedule_add (after stop) | latency p99 | ms | 786.074 | 786.074 | 786.074 | 1 |
| schedule_add (before recording) | latency max | ms | 555.254 | 555.254 | 555.254 | 1 |
| schedule_add (before recording) | latency p50 | ms | 257.326 | 257.326 | 257.326 | 1 |
| schedule_add (before recording) | latency p95 | ms | 343.027 | 343.027 | 343.027 | 1 |
| schedule_add (before recording) | latency p99 | ms | 555.254 | 555.254 | 555.254 | 1 |
| schedule_add (recording) | latency max | ms | 1196.492 | 1196.492 | 1196.492 | 1 |
| schedule_add (recording) | latency p50 | ms | 280.38 | 280.38 | 280.38 | 1 |
| schedule_add (recording) | latency p95 | ms | 358.25 | 358.25 | 358.25 | 1 |
| schedule_add (recording) | latency p99 | ms | 562.303 | 562.303 | 562.303 | 1 |
| whole_run | cgroup_peak | bytes | 921038848 | 921038848 | 921038848 | 1 |
| whole_run | cpu_ms | ms | 280750 | 280750 | 280750 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 315047936 | 315047936 | 315047936 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
