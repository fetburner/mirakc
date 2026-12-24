# A (aarch64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:49:14+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16885 | 16885 | 16885 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 168345600 | 168345600 | 168345600 | 1 |
| idle | pss | bytes | 113318912 | 113318912 | 113318912 | 1 |
| idle | rss | bytes | 114995200 | 114995200 | 114995200 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.423 | 0.423 | 0.423 | 1 |
| program_by_id | latency p50 | ms | 0.318 | 0.318 | 0.318 | 1 |
| program_by_id | latency p95 | ms | 0.354 | 0.354 | 0.354 | 1 |
| program_by_id | latency p99 | ms | 0.37 | 0.37 | 0.37 | 1 |
| program_by_id | logical_write_bytes | bytes | 1385868 | 1385868 | 1385868 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2908.413 | 2908.413 | 2908.413 | 1 |
| programs_all | cpu_ms | ms | 58010 | 58010 | 58010 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 67.906 | 67.906 | 67.906 | 1 |
| programs_all | latency p50 | ms | 54.953 | 54.953 | 54.953 | 1 |
| programs_all | latency p95 | ms | 61.102 | 61.102 | 61.102 | 1 |
| programs_all | latency p99 | ms | 64.014 | 64.014 | 64.014 | 1 |
| programs_all | logical_write_bytes | bytes | 20531732824 | 20531732824 | 20531732824 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.083 | 18.083 | 18.083 | 1 |
| programs_by_service | cpu_ms | ms | 850 | 850 | 850 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.318 | 1.318 | 1.318 | 1 |
| programs_by_service | latency p50 | ms | 1.048 | 1.048 | 1.048 | 1 |
| programs_by_service | latency p95 | ms | 1.201 | 1.201 | 1.201 | 1 |
| programs_by_service | latency p99 | ms | 1.271 | 1.271 | 1.271 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311216816 | 311216816 | 311216816 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 925.979 | 925.979 | 925.979 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.559 | 0.559 | 0.559 | 1 |
| record_by_id | latency p50 | ms | 0.411 | 0.411 | 0.411 | 1 |
| record_by_id | latency p95 | ms | 0.472 | 0.472 | 0.472 | 1 |
| record_by_id | latency p99 | ms | 0.492 | 0.492 | 0.492 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477951 | 1477951 | 1477951 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2260.699 | 2260.699 | 2260.699 | 1 |
| records_list | cpu_ms | ms | 4890 | 4890 | 4890 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.69 | 5.69 | 5.69 | 1 |
| records_list | latency p50 | ms | 5.138 | 5.138 | 5.138 | 1 |
| records_list | latency p95 | ms | 5.423 | 5.423 | 5.423 | 1 |
| records_list | latency p99 | ms | 5.506 | 5.506 | 5.506 | 1 |
| records_list | logical_write_bytes | bytes | 129047840 | 129047840 | 129047840 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 193.024 | 193.024 | 193.024 | 1 |
| schedule_add | cpu_ms | ms | 2180 | 2180 | 2180 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.232 | 9.232 | 9.232 | 1 |
| schedule_add | latency p50 | ms | 4.11 | 4.11 | 4.11 | 1 |
| schedule_add | latency p95 | ms | 7.976 | 7.976 | 7.976 | 1 |
| schedule_add | latency p99 | ms | 8.659 | 8.659 | 8.659 | 1 |
| schedule_add | logical_write_bytes | bytes | 990810145 | 990810145 | 990810145 | 1 |
| schedule_add | physical_write_bytes | bytes | 991268864 | 991268864 | 991268864 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 215.176 | 215.176 | 215.176 | 1 |
| schedule_delete | cpu_ms | ms | 2200 | 2200 | 2200 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 9.798 | 9.798 | 9.798 | 1 |
| schedule_delete | latency p50 | ms | 3.986 | 3.986 | 3.986 | 1 |
| schedule_delete | latency p95 | ms | 7.929 | 7.929 | 7.929 | 1 |
| schedule_delete | latency p99 | ms | 8.053 | 8.053 | 8.053 | 1 |
| schedule_delete | logical_write_bytes | bytes | 997763254 | 997763254 | 997763254 | 1 |
| schedule_delete | physical_write_bytes | bytes | 999788544 | 999788544 | 999788544 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 234.85 | 234.85 | 234.85 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.409 | 0.409 | 0.409 | 1 |
| schedules_list | latency p50 | ms | 0.34 | 0.34 | 0.34 | 1 |
| schedules_list | latency p95 | ms | 0.366 | 0.366 | 0.366 | 1 |
| schedules_list | latency p99 | ms | 0.377 | 0.377 | 0.377 | 1 |
| schedules_list | logical_write_bytes | bytes | 14304000 | 14304000 | 14304000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2753.476 | 2753.476 | 2753.476 | 1 |
| startup | data_ready max | ms | 1340.612 | 1340.612 | 1340.612 | 1 |
| startup | data_ready p50 | ms | 890.261 | 890.261 | 890.261 | 1 |
| startup | http_ready max | ms | 545.249 | 545.249 | 545.249 | 1 |
| startup | http_ready p50 | ms | 148.418 | 148.418 | 148.418 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 75770 | 75770 | 75770 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 228073472 | 228073472 | 228073472 | 1 |
