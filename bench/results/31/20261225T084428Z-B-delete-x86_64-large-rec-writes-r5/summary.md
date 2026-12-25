# B-delete (x86_64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:44:29+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 12.05 | 12.05 | 12.05 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 4.925 | 4.925 | 4.925 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.102 | 10.102 | 10.102 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 12.05 | 12.05 | 12.05 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.737 | 2.737 | 2.737 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.442 | 1.442 | 1.442 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.203 | 2.203 | 2.203 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.737 | 2.737 | 2.737 | 1 |
| programs_by_service (recording) | latency max | ms | 9.745 | 9.745 | 9.745 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.628 | 1.628 | 1.628 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.489 | 2.489 | 2.489 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.211 | 3.211 | 3.211 | 1 |
| record_by_id (after stop) | latency max | ms | 248.499 | 248.499 | 248.499 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.738 | 7.738 | 7.738 | 1 |
| record_by_id (after stop) | latency p95 | ms | 111.736 | 111.736 | 111.736 | 1 |
| record_by_id (after stop) | latency p99 | ms | 248.499 | 248.499 | 248.499 | 1 |
| record_by_id (before recording) | latency max | ms | 245.968 | 245.968 | 245.968 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.409 | 3.409 | 3.409 | 1 |
| record_by_id (before recording) | latency p95 | ms | 7.024 | 7.024 | 7.024 | 1 |
| record_by_id (before recording) | latency p99 | ms | 245.968 | 245.968 | 245.968 | 1 |
| record_by_id (recording) | latency max | ms | 504.806 | 504.806 | 504.806 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.265 | 3.265 | 3.265 | 1 |
| record_by_id (recording) | latency p95 | ms | 6.724 | 6.724 | 6.724 | 1 |
| record_by_id (recording) | latency p99 | ms | 110.927 | 110.927 | 110.927 | 1 |
| record_delete (recording) | latency max | ms | 268.19 | 268.19 | 268.19 | 1 |
| record_delete (recording) | latency p50 | ms | 14.411 | 14.411 | 14.411 | 1 |
| record_delete (recording) | latency p95 | ms | 144.212 | 144.212 | 144.212 | 1 |
| record_delete (recording) | latency p99 | ms | 268.19 | 268.19 | 268.19 | 1 |
| recording | cgroup_current max | bytes | 836960256 | 836960256 | 836960256 | 1 |
| recording | cgroup_current p50 | bytes | 818544640 | 818544640 | 818544640 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640893 | 640893 | 640893 | 1 |
| recording | packets p50 | packets | 639847 | 639847 | 639847 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 123.048 | 123.048 | 123.048 | 1 |
| recording | start_delay p50 | ms | 43.121 | 43.121 | 43.121 | 1 |
| recording | start_request max | ms | 268.173 | 268.173 | 268.173 | 1 |
| recording | start_request p50 | ms | 20.148 | 20.148 | 20.148 | 1 |
| recording | stop_delay max | ms | 6.936 | 6.936 | 6.936 | 1 |
| recording | stop_delay p50 | ms | -1.974 | -1.974 | -1.974 | 1 |
| recording | stop_request max | ms | 16.654 | 16.654 | 16.654 | 1 |
| recording | stop_request p50 | ms | 3.098 | 3.098 | 3.098 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 112 | 112 | 112 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 340.545 | 340.545 | 340.545 | 1 |
| records_list (after stop) | latency p50 | ms | 128.107 | 128.107 | 128.107 | 1 |
| records_list (after stop) | latency p95 | ms | 257.41 | 257.41 | 257.41 | 1 |
| records_list (after stop) | latency p99 | ms | 340.545 | 340.545 | 340.545 | 1 |
| records_list (before recording) | latency max | ms | 249.454 | 249.454 | 249.454 | 1 |
| records_list (before recording) | latency p50 | ms | 102.618 | 102.618 | 102.618 | 1 |
| records_list (before recording) | latency p95 | ms | 110.674 | 110.674 | 110.674 | 1 |
| records_list (before recording) | latency p99 | ms | 249.454 | 249.454 | 249.454 | 1 |
| records_list (recording) | latency max | ms | 569.287 | 569.287 | 569.287 | 1 |
| records_list (recording) | latency p50 | ms | 105.053 | 105.053 | 105.053 | 1 |
| records_list (recording) | latency p95 | ms | 117.588 | 117.588 | 117.588 | 1 |
| records_list (recording) | latency p99 | ms | 234.035 | 234.035 | 234.035 | 1 |
| schedule_add (after stop) | latency max | ms | 407.368 | 407.368 | 407.368 | 1 |
| schedule_add (after stop) | latency p50 | ms | 7.101 | 7.101 | 7.101 | 1 |
| schedule_add (after stop) | latency p95 | ms | 127.551 | 127.551 | 127.551 | 1 |
| schedule_add (after stop) | latency p99 | ms | 407.368 | 407.368 | 407.368 | 1 |
| schedule_add (before recording) | latency max | ms | 215.232 | 215.232 | 215.232 | 1 |
| schedule_add (before recording) | latency p50 | ms | 124.499 | 124.499 | 124.499 | 1 |
| schedule_add (before recording) | latency p95 | ms | 136.986 | 136.986 | 136.986 | 1 |
| schedule_add (before recording) | latency p99 | ms | 215.232 | 215.232 | 215.232 | 1 |
| schedule_add (recording) | latency max | ms | 648.564 | 648.564 | 648.564 | 1 |
| schedule_add (recording) | latency p50 | ms | 6.536 | 6.536 | 6.536 | 1 |
| schedule_add (recording) | latency p95 | ms | 140.02 | 140.02 | 140.02 | 1 |
| schedule_add (recording) | latency p99 | ms | 232.116 | 232.116 | 232.116 | 1 |
| whole_run | cgroup_peak | bytes | 880861184 | 880861184 | 880861184 | 1 |
| whole_run | cpu_ms | ms | 143060 | 143060 | 143060 | 1 |
| whole_run | database_file_updates | count | 1711 | 1711 | 1711 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 321064960 | 321064960 | 321064960 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
