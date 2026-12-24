# B-delete (x86_64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T22:24:36+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2932736 | 2932736 | 2932736 | 1 |
| idle | cgroup_current | bytes | 173486080 | 173486080 | 173486080 | 1 |
| idle | pss | bytes | 118354944 | 118354944 | 118354944 | 1 |
| idle | rss | bytes | 120807424 | 120807424 | 120807424 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.405 | 0.405 | 0.405 | 1 |
| program_by_id | latency p50 | ms | 0.248 | 0.248 | 0.248 | 1 |
| program_by_id | latency p95 | ms | 0.288 | 0.288 | 0.288 | 1 |
| program_by_id | latency p99 | ms | 0.318 | 0.318 | 0.318 | 1 |
| program_by_id | logical_write_bytes | bytes | 1382072 | 1382072 | 1382072 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3658.243 | 3658.243 | 3658.243 | 1 |
| programs_all | cpu_ms | ms | 61910 | 61910 | 61910 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 93.05 | 93.05 | 93.05 | 1 |
| programs_all | latency p50 | ms | 58.874 | 58.874 | 58.874 | 1 |
| programs_all | latency p95 | ms | 71.212 | 71.212 | 71.212 | 1 |
| programs_all | latency p99 | ms | 74.022 | 74.022 | 74.022 | 1 |
| programs_all | logical_write_bytes | bytes | 20531839912 | 20531839912 | 20531839912 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 16.203 | 16.203 | 16.203 | 1 |
| programs_by_service | cpu_ms | ms | 840 | 840 | 840 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.518 | 1.518 | 1.518 | 1 |
| programs_by_service | latency p50 | ms | 1.026 | 1.026 | 1.026 | 1 |
| programs_by_service | latency p95 | ms | 1.128 | 1.128 | 1.128 | 1 |
| programs_by_service | latency p99 | ms | 1.2 | 1.2 | 1.2 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310824884 | 310824884 | 310824884 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 951.109 | 951.109 | 951.109 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.572 | 0.572 | 0.572 | 1 |
| record_by_id | latency p50 | ms | 0.384 | 0.384 | 0.384 | 1 |
| record_by_id | latency p95 | ms | 0.425 | 0.425 | 0.425 | 1 |
| record_by_id | latency p99 | ms | 0.461 | 0.461 | 0.461 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482843 | 1482843 | 1482843 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2472.955 | 2472.955 | 2472.955 | 1 |
| records_list | cpu_ms | ms | 1440 | 1440 | 1440 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.317 | 2.317 | 2.317 | 1 |
| records_list | latency p50 | ms | 1.612 | 1.612 | 1.612 | 1 |
| records_list | latency p95 | ms | 1.676 | 1.676 | 1.676 | 1 |
| records_list | latency p99 | ms | 1.829 | 1.829 | 1.829 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 608.463 | 608.463 | 608.463 | 1 |
| schedule_add | cpu_ms | ms | 730 | 730 | 730 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 4.119 | 4.119 | 4.119 | 1 |
| schedule_add | latency p50 | ms | 1.555 | 1.555 | 1.555 | 1 |
| schedule_add | latency p95 | ms | 1.848 | 1.848 | 1.848 | 1 |
| schedule_add | latency p99 | ms | 2.66 | 2.66 | 2.66 | 1 |
| schedule_add | logical_write_bytes | bytes | 75836955 | 75836955 | 75836955 | 1 |
| schedule_add | physical_write_bytes | bytes | 81883136 | 81883136 | 81883136 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 619.052 | 619.052 | 619.052 | 1 |
| schedule_delete | cpu_ms | ms | 680 | 680 | 680 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.529 | 4.529 | 4.529 | 1 |
| schedule_delete | latency p50 | ms | 1.417 | 1.417 | 1.417 | 1 |
| schedule_delete | latency p95 | ms | 1.715 | 1.715 | 1.715 | 1 |
| schedule_delete | latency p99 | ms | 2.539 | 2.539 | 2.539 | 1 |
| schedule_delete | logical_write_bytes | bytes | 71343092 | 71343092 | 71343092 | 1 |
| schedule_delete | physical_write_bytes | bytes | 79527936 | 79527936 | 79527936 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 672.976 | 672.976 | 672.976 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.394 | 0.394 | 0.394 | 1 |
| schedules_list | latency p50 | ms | 0.305 | 0.305 | 0.305 | 1 |
| schedules_list | latency p95 | ms | 0.371 | 0.371 | 0.371 | 1 |
| schedules_list | latency p99 | ms | 0.381 | 0.381 | 0.381 | 1 |
| schedules_list | logical_write_bytes | bytes | 14086000 | 14086000 | 14086000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2976.158 | 2976.158 | 2976.158 | 1 |
| startup | data_ready max | ms | 647.398 | 647.398 | 647.398 | 1 |
| startup | data_ready p50 | ms | 632.159 | 632.159 | 632.159 | 1 |
| startup | http_ready max | ms | 67.8 | 67.8 | 67.8 | 1 |
| startup | http_ready p50 | ms | 62.238 | 62.238 | 62.238 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 72950 | 72950 | 72950 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 235147264 | 235147264 | 235147264 | 1 |
