# A (x86_64-large-rec-writes-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T21:36:47+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 34.741 | 34.741 | 34.741 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 3.339 | 3.339 | 3.339 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 32.308 | 32.308 | 32.308 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 34.741 | 34.741 | 34.741 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.807 | 2.807 | 2.807 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.676 | 1.676 | 1.676 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.645 | 2.645 | 2.645 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.807 | 2.807 | 2.807 | 1 |
| programs_by_service (recording) | latency max | ms | 236.994 | 236.994 | 236.994 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.845 | 1.845 | 1.845 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.889 | 2.889 | 2.889 | 1 |
| programs_by_service (recording) | latency p99 | ms | 7.496 | 7.496 | 7.496 | 1 |
| record_by_id (after stop) | latency max | ms | 555.029 | 555.029 | 555.029 | 1 |
| record_by_id (after stop) | latency p50 | ms | 7.584 | 7.584 | 7.584 | 1 |
| record_by_id (after stop) | latency p95 | ms | 329.21 | 329.21 | 329.21 | 1 |
| record_by_id (after stop) | latency p99 | ms | 555.029 | 555.029 | 555.029 | 1 |
| record_by_id (before recording) | latency max | ms | 649.109 | 649.109 | 649.109 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.3 | 2.3 | 2.3 | 1 |
| record_by_id (before recording) | latency p95 | ms | 341.354 | 341.354 | 341.354 | 1 |
| record_by_id (before recording) | latency p99 | ms | 649.109 | 649.109 | 649.109 | 1 |
| record_by_id (recording) | latency max | ms | 1156.831 | 1156.831 | 1156.831 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.523 | 2.523 | 2.523 | 1 |
| record_by_id (recording) | latency p95 | ms | 141.676 | 141.676 | 141.676 | 1 |
| record_by_id (recording) | latency p99 | ms | 377.478 | 377.478 | 377.478 | 1 |
| record_delete (recording) | latency max | ms | 720.711 | 720.711 | 720.711 | 1 |
| record_delete (recording) | latency p50 | ms | 17.852 | 17.852 | 17.852 | 1 |
| record_delete (recording) | latency p95 | ms | 535.759 | 535.759 | 535.759 | 1 |
| record_delete (recording) | latency p99 | ms | 720.711 | 720.711 | 720.711 | 1 |
| recording | cgroup_current max | bytes | 857337856 | 857337856 | 857337856 | 1 |
| recording | cgroup_current p50 | bytes | 847253504 | 847253504 | 847253504 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 645599 | 645599 | 645599 | 1 |
| recording | packets p50 | packets | 643159 | 643159 | 643159 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 536.035 | 536.035 | 536.035 | 1 |
| recording | start_delay p50 | ms | 36.613 | 36.613 | 36.613 | 1 |
| recording | start_request max | ms | 523.137 | 523.137 | 523.137 | 1 |
| recording | start_request p50 | ms | 27.527 | 27.527 | 27.527 | 1 |
| recording | stop_delay max | ms | 443.063 | 443.063 | 443.063 | 1 |
| recording | stop_delay p50 | ms | 0.673 | 0.673 | 0.673 | 1 |
| recording | stop_request max | ms | 460.445 | 460.445 | 460.445 | 1 |
| recording | stop_request p50 | ms | 8.589 | 8.589 | 8.589 | 1 |
| recording | truncated_bytes max | bytes | 176 | 176 | 176 | 1 |
| recording | truncated_bytes p50 | bytes | 62 | 62 | 62 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1007.052 | 1007.052 | 1007.052 | 1 |
| records_list (after stop) | latency p50 | ms | 607.248 | 607.248 | 607.248 | 1 |
| records_list (after stop) | latency p95 | ms | 966.047 | 966.047 | 966.047 | 1 |
| records_list (after stop) | latency p99 | ms | 1007.052 | 1007.052 | 1007.052 | 1 |
| records_list (before recording) | latency max | ms | 635.248 | 635.248 | 635.248 | 1 |
| records_list (before recording) | latency p50 | ms | 573.863 | 573.863 | 573.863 | 1 |
| records_list (before recording) | latency p95 | ms | 620.649 | 620.649 | 620.649 | 1 |
| records_list (before recording) | latency p99 | ms | 635.248 | 635.248 | 635.248 | 1 |
| records_list (recording) | latency max | ms | 1010.414 | 1010.414 | 1010.414 | 1 |
| records_list (recording) | latency p50 | ms | 586.167 | 586.167 | 586.167 | 1 |
| records_list (recording) | latency p95 | ms | 644.33 | 644.33 | 644.33 | 1 |
| records_list (recording) | latency p99 | ms | 781.185 | 781.185 | 781.185 | 1 |
| schedule_add (after stop) | latency max | ms | 843.662 | 843.662 | 843.662 | 1 |
| schedule_add (after stop) | latency p50 | ms | 359.448 | 359.448 | 359.448 | 1 |
| schedule_add (after stop) | latency p95 | ms | 797.398 | 797.398 | 797.398 | 1 |
| schedule_add (after stop) | latency p99 | ms | 843.662 | 843.662 | 843.662 | 1 |
| schedule_add (before recording) | latency max | ms | 618.311 | 618.311 | 618.311 | 1 |
| schedule_add (before recording) | latency p50 | ms | 358.266 | 358.266 | 358.266 | 1 |
| schedule_add (before recording) | latency p95 | ms | 435.51 | 435.51 | 435.51 | 1 |
| schedule_add (before recording) | latency p99 | ms | 618.311 | 618.311 | 618.311 | 1 |
| schedule_add (recording) | latency max | ms | 1671.323 | 1671.323 | 1671.323 | 1 |
| schedule_add (recording) | latency p50 | ms | 383.151 | 383.151 | 383.151 | 1 |
| schedule_add (recording) | latency p95 | ms | 458.91 | 458.91 | 458.91 | 1 |
| schedule_add (recording) | latency p99 | ms | 729.106 | 729.106 | 729.106 | 1 |
| whole_run | cgroup_peak | bytes | 913776640 | 913776640 | 913776640 | 1 |
| whole_run | cpu_ms | ms | 285340 | 285340 | 285340 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 324673536 | 324673536 | 324673536 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
