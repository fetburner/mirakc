# B-delete (x86_64-large-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:36:48+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 27271168 | 27271168 | 27271168 | 1 |
| idle | cgroup_current | bytes | 231133184 | 231133184 | 231133184 | 1 |
| idle | pss | bytes | 122192896 | 122192896 | 122192896 | 1 |
| idle | rss | bytes | 124739584 | 124739584 | 124739584 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.331 | 0.331 | 0.331 | 1 |
| program_by_id | latency p50 | ms | 0.108 | 0.108 | 0.108 | 1 |
| program_by_id | latency p95 | ms | 0.143 | 0.143 | 0.143 | 1 |
| program_by_id | latency p99 | ms | 0.162 | 0.162 | 0.162 | 1 |
| program_by_id | logical_write_bytes | bytes | 1389130 | 1389130 | 1389130 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8080.409 | 8080.409 | 8080.409 | 1 |
| programs_all | cpu_ms | ms | 46270 | 46270 | 46270 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 58.912 | 58.912 | 58.912 | 1 |
| programs_all | latency p50 | ms | 47.396 | 47.396 | 47.396 | 1 |
| programs_all | latency p95 | ms | 53.496 | 53.496 | 53.496 | 1 |
| programs_all | latency p99 | ms | 56.214 | 56.214 | 56.214 | 1 |
| programs_all | logical_write_bytes | bytes | 20531870528 | 20531870528 | 20531870528 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 20.871 | 20.871 | 20.871 | 1 |
| programs_by_service | cpu_ms | ms | 600 | 600 | 600 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 5.355 | 5.355 | 5.355 | 1 |
| programs_by_service | latency p50 | ms | 0.727 | 0.727 | 0.727 | 1 |
| programs_by_service | latency p95 | ms | 0.82 | 0.82 | 0.82 | 1 |
| programs_by_service | latency p99 | ms | 0.85 | 0.85 | 0.85 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310964289 | 310964289 | 310964289 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1323.296 | 1323.296 | 1323.296 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.359 | 0.359 | 0.359 | 1 |
| record_by_id | latency p50 | ms | 0.196 | 0.196 | 0.196 | 1 |
| record_by_id | latency p95 | ms | 0.244 | 0.244 | 0.244 | 1 |
| record_by_id | latency p99 | ms | 0.265 | 0.265 | 0.265 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473552 | 1473552 | 1473552 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4878.265 | 4878.265 | 4878.265 | 1 |
| records_list | cpu_ms | ms | 67010 | 67010 | 67010 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 73.733 | 73.733 | 73.733 | 1 |
| records_list | latency p50 | ms | 67.711 | 67.711 | 67.711 | 1 |
| records_list | latency p95 | ms | 71.277 | 71.277 | 71.277 | 1 |
| records_list | latency p99 | ms | 72.573 | 72.573 | 72.573 | 1 |
| records_list | logical_write_bytes | bytes | 12743643000 | 12743643000 | 12743643000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 14.667 | 14.667 | 14.667 | 1 |
| schedule_add | cpu_ms | ms | 550 | 550 | 550 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 1.984 | 1.984 | 1.984 | 1 |
| schedule_add | latency p50 | ms | 0.975 | 0.975 | 0.975 | 1 |
| schedule_add | latency p95 | ms | 1.08 | 1.08 | 1.08 | 1 |
| schedule_add | latency p99 | ms | 1.236 | 1.236 | 1.236 | 1 |
| schedule_add | logical_write_bytes | bytes | 78948352 | 78948352 | 78948352 | 1 |
| schedule_add | physical_write_bytes | bytes | 456855552 | 456855552 | 456855552 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1004.382 | 1004.382 | 1004.382 | 1 |
| schedule_delete | cpu_ms | ms | 510 | 510 | 510 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 2.063 | 2.063 | 2.063 | 1 |
| schedule_delete | latency p50 | ms | 0.877 | 0.877 | 0.877 | 1 |
| schedule_delete | latency p95 | ms | 0.97 | 0.97 | 0.97 | 1 |
| schedule_delete | latency p99 | ms | 1.116 | 1.116 | 1.116 | 1 |
| schedule_delete | logical_write_bytes | bytes | 69490748 | 69490748 | 69490748 | 1 |
| schedule_delete | physical_write_bytes | bytes | 371159040 | 371159040 | 371159040 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1109.986 | 1109.986 | 1109.986 | 1 |
| schedules_list | cpu_ms | ms | 2690 | 2690 | 2690 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 3.164 | 3.164 | 3.164 | 1 |
| schedules_list | latency p50 | ms | 2.926 | 2.926 | 2.926 | 1 |
| schedules_list | latency p95 | ms | 2.962 | 2.962 | 2.962 | 1 |
| schedules_list | latency p99 | ms | 2.986 | 2.986 | 2.986 | 1 |
| schedules_list | logical_write_bytes | bytes | 1274913000 | 1274913000 | 1274913000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 338.456 | 338.456 | 338.456 | 1 |
| startup | data_ready max | ms | 572.689 | 572.689 | 572.689 | 1 |
| startup | data_ready p50 | ms | 561.314 | 561.314 | 561.314 | 1 |
| startup | http_ready max | ms | 60.281 | 60.281 | 60.281 | 1 |
| startup | http_ready p50 | ms | 57.887 | 57.887 | 57.887 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 200 | 200 | 200 | 1 |
| whole_run | cpu_ms | ms | 130650 | 130650 | 130650 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 235233280 | 235233280 | 235233280 | 1 |
