# B-delete (x86_64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:43:49+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2977792 | 2977792 | 2977792 | 1 |
| idle | cgroup_current | bytes | 169955328 | 169955328 | 169955328 | 1 |
| idle | pss | bytes | 114751488 | 114751488 | 114751488 | 1 |
| idle | rss | bytes | 117313536 | 117313536 | 117313536 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.248 | 0.248 | 0.248 | 1 |
| program_by_id | latency p50 | ms | 0.127 | 0.127 | 0.127 | 1 |
| program_by_id | latency p95 | ms | 0.189 | 0.189 | 0.189 | 1 |
| program_by_id | latency p99 | ms | 0.208 | 0.208 | 0.208 | 1 |
| program_by_id | logical_write_bytes | bytes | 1383568 | 1383568 | 1383568 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6765.644 | 6765.644 | 6765.644 | 1 |
| programs_all | cpu_ms | ms | 55030 | 55030 | 55030 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 92.951 | 92.951 | 92.951 | 1 |
| programs_all | latency p50 | ms | 48.127 | 48.127 | 48.127 | 1 |
| programs_all | latency p95 | ms | 69.134 | 69.134 | 69.134 | 1 |
| programs_all | latency p99 | ms | 72.538 | 72.538 | 72.538 | 1 |
| programs_all | logical_write_bytes | bytes | 20531723184 | 20531723184 | 20531723184 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.695 | 18.695 | 18.695 | 1 |
| programs_by_service | cpu_ms | ms | 580 | 580 | 580 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.968 | 1.968 | 1.968 | 1 |
| programs_by_service | latency p50 | ms | 0.673 | 0.673 | 0.673 | 1 |
| programs_by_service | latency p95 | ms | 0.818 | 0.818 | 0.818 | 1 |
| programs_by_service | latency p99 | ms | 1.059 | 1.059 | 1.059 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310808280 | 310808280 | 310808280 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1411.773 | 1411.773 | 1411.773 | 1 |
| record_by_id | cpu_ms | ms | 140 | 140 | 140 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.518 | 0.518 | 0.518 | 1 |
| record_by_id | latency p50 | ms | 0.247 | 0.247 | 0.247 | 1 |
| record_by_id | latency p95 | ms | 0.291 | 0.291 | 0.291 | 1 |
| record_by_id | latency p99 | ms | 0.299 | 0.299 | 0.299 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483367 | 1483367 | 1483367 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3820.533 | 3820.533 | 3820.533 | 1 |
| records_list | cpu_ms | ms | 1030 | 1030 | 1030 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.281 | 1.281 | 1.281 | 1 |
| records_list | latency p50 | ms | 1.152 | 1.152 | 1.152 | 1 |
| records_list | latency p95 | ms | 1.203 | 1.203 | 1.203 | 1 |
| records_list | latency p99 | ms | 1.235 | 1.235 | 1.235 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 856.315 | 856.315 | 856.315 | 1 |
| schedule_add | cpu_ms | ms | 550 | 550 | 550 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 128.249 | 128.249 | 128.249 | 1 |
| schedule_add | latency p50 | ms | 1.507 | 1.507 | 1.507 | 1 |
| schedule_add | latency p95 | ms | 2.196 | 2.196 | 2.196 | 1 |
| schedule_add | latency p99 | ms | 5.415 | 5.415 | 5.415 | 1 |
| schedule_add | logical_write_bytes | bytes | 77459841 | 77459841 | 77459841 | 1 |
| schedule_add | physical_write_bytes | bytes | 83480576 | 83480576 | 83480576 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 556.44 | 556.44 | 556.44 | 1 |
| schedule_delete | cpu_ms | ms | 500 | 500 | 500 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 163.115 | 163.115 | 163.115 | 1 |
| schedule_delete | latency p50 | ms | 1.418 | 1.418 | 1.418 | 1 |
| schedule_delete | latency p95 | ms | 1.922 | 1.922 | 1.922 | 1 |
| schedule_delete | latency p99 | ms | 4.534 | 4.534 | 4.534 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70727884 | 70727884 | 70727884 | 1 |
| schedule_delete | physical_write_bytes | bytes | 78913536 | 78913536 | 78913536 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 585.327 | 585.327 | 585.327 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.27 | 0.27 | 0.27 | 1 |
| schedules_list | latency p50 | ms | 0.146 | 0.146 | 0.146 | 1 |
| schedules_list | latency p95 | ms | 0.218 | 0.218 | 0.218 | 1 |
| schedules_list | latency p99 | ms | 0.234 | 0.234 | 0.234 | 1 |
| schedules_list | logical_write_bytes | bytes | 15056000 | 15056000 | 15056000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 5891.285 | 5891.285 | 5891.285 | 1 |
| startup | data_ready max | ms | 480.073 | 480.073 | 480.073 | 1 |
| startup | data_ready p50 | ms | 461.696 | 461.696 | 461.696 | 1 |
| startup | http_ready max | ms | 69.304 | 69.304 | 69.304 | 1 |
| startup | http_ready p50 | ms | 63.385 | 63.385 | 63.385 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 64250 | 64250 | 64250 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 236953600 | 236953600 | 236953600 | 1 |
