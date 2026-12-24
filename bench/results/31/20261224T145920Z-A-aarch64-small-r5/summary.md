# A (aarch64-small-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T14:59:20+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16838 | 16838 | 16838 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 165810176 | 165810176 | 165810176 | 1 |
| idle | pss | bytes | 110726144 | 110726144 | 110726144 | 1 |
| idle | rss | bytes | 112402432 | 112402432 | 112402432 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.409 | 0.409 | 0.409 | 1 |
| program_by_id | latency p50 | ms | 0.306 | 0.306 | 0.306 | 1 |
| program_by_id | latency p95 | ms | 0.339 | 0.339 | 0.339 | 1 |
| program_by_id | latency p99 | ms | 0.35 | 0.35 | 0.35 | 1 |
| program_by_id | logical_write_bytes | bytes | 1372387 | 1372387 | 1372387 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3022.053 | 3022.053 | 3022.053 | 1 |
| programs_all | cpu_ms | ms | 57620 | 57620 | 57620 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 67.877 | 67.877 | 67.877 | 1 |
| programs_all | latency p50 | ms | 54.39 | 54.39 | 54.39 | 1 |
| programs_all | latency p95 | ms | 60.428 | 60.428 | 60.428 | 1 |
| programs_all | latency p99 | ms | 62.636 | 62.636 | 62.636 | 1 |
| programs_all | logical_write_bytes | bytes | 20531728512 | 20531728512 | 20531728512 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.279 | 18.279 | 18.279 | 1 |
| programs_by_service | cpu_ms | ms | 900 | 900 | 900 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.424 | 1.424 | 1.424 | 1 |
| programs_by_service | latency p50 | ms | 1.103 | 1.103 | 1.103 | 1 |
| programs_by_service | latency p95 | ms | 1.23 | 1.23 | 1.23 | 1 |
| programs_by_service | latency p99 | ms | 1.306 | 1.306 | 1.306 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311159521 | 311159521 | 311159521 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 876.931 | 876.931 | 876.931 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.507 | 0.507 | 0.507 | 1 |
| record_by_id | latency p50 | ms | 0.401 | 0.401 | 0.401 | 1 |
| record_by_id | latency p95 | ms | 0.428 | 0.428 | 0.428 | 1 |
| record_by_id | latency p99 | ms | 0.446 | 0.446 | 0.446 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483920 | 1483920 | 1483920 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2345.523 | 2345.523 | 2345.523 | 1 |
| records_list | cpu_ms | ms | 4920 | 4920 | 4920 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 7.489 | 7.489 | 7.489 | 1 |
| records_list | latency p50 | ms | 5.236 | 5.236 | 5.236 | 1 |
| records_list | latency p95 | ms | 5.428 | 5.428 | 5.428 | 1 |
| records_list | latency p99 | ms | 5.615 | 5.615 | 5.615 | 1 |
| records_list | logical_write_bytes | bytes | 129047832 | 129047832 | 129047832 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 189.574 | 189.574 | 189.574 | 1 |
| schedule_add | cpu_ms | ms | 2380 | 2380 | 2380 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 62.27 | 62.27 | 62.27 | 1 |
| schedule_add | latency p50 | ms | 4.882 | 4.882 | 4.882 | 1 |
| schedule_add | latency p95 | ms | 9.6 | 9.6 | 9.6 | 1 |
| schedule_add | latency p99 | ms | 10.961 | 10.961 | 10.961 | 1 |
| schedule_add | logical_write_bytes | bytes | 1015972078 | 1015972078 | 1015972078 | 1 |
| schedule_add | physical_write_bytes | bytes | 1016459264 | 1016459264 | 1016459264 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 197.31 | 197.31 | 197.31 | 1 |
| schedule_delete | cpu_ms | ms | 2280 | 2280 | 2280 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 68.781 | 68.781 | 68.781 | 1 |
| schedule_delete | latency p50 | ms | 3.989 | 3.989 | 3.989 | 1 |
| schedule_delete | latency p95 | ms | 8.015 | 8.015 | 8.015 | 1 |
| schedule_delete | latency p99 | ms | 8.943 | 8.943 | 8.943 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1022860243 | 1022860243 | 1022860243 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1024954368 | 1024954368 | 1024954368 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 221.113 | 221.113 | 221.113 | 1 |
| schedules_list | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.425 | 0.425 | 0.425 | 1 |
| schedules_list | latency p50 | ms | 0.352 | 0.352 | 0.352 | 1 |
| schedules_list | latency p95 | ms | 0.382 | 0.382 | 0.382 | 1 |
| schedules_list | latency p99 | ms | 0.398 | 0.398 | 0.398 | 1 |
| schedules_list | logical_write_bytes | bytes | 14199000 | 14199000 | 14199000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2652.856 | 2652.856 | 2652.856 | 1 |
| startup | data_ready max | ms | 1338.567 | 1338.567 | 1338.567 | 1 |
| startup | data_ready p50 | ms | 681.507 | 681.507 | 681.507 | 1 |
| startup | http_ready max | ms | 531.508 | 531.508 | 531.508 | 1 |
| startup | http_ready p50 | ms | 59.062 | 59.062 | 59.062 | 1 |
| whole_run | cgroup_peak | bytes | 268484608 | 268484608 | 268484608 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 75740 | 75740 | 75740 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 213938176 | 213938176 | 213938176 | 1 |
