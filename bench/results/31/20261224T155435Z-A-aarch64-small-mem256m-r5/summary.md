# A (aarch64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:54:35+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17774 | 17774 | 17774 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 160002048 | 160002048 | 160002048 | 1 |
| idle | pss | bytes | 104832000 | 104832000 | 104832000 | 1 |
| idle | rss | bytes | 106496000 | 106496000 | 106496000 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.468 | 0.468 | 0.468 | 1 |
| program_by_id | latency p50 | ms | 0.315 | 0.315 | 0.315 | 1 |
| program_by_id | latency p95 | ms | 0.348 | 0.348 | 0.348 | 1 |
| program_by_id | latency p99 | ms | 0.363 | 0.363 | 0.363 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387287 | 1387287 | 1387287 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2947.183 | 2947.183 | 2947.183 | 1 |
| programs_all | cpu_ms | ms | 60630 | 60630 | 60630 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 75.258 | 75.258 | 75.258 | 1 |
| programs_all | latency p50 | ms | 58.029 | 58.029 | 58.029 | 1 |
| programs_all | latency p95 | ms | 66.496 | 66.496 | 66.496 | 1 |
| programs_all | latency p99 | ms | 69.913 | 69.913 | 69.913 | 1 |
| programs_all | logical_write_bytes | bytes | 20531736464 | 20531736464 | 20531736464 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.13 | 17.13 | 17.13 | 1 |
| programs_by_service | cpu_ms | ms | 850 | 850 | 850 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.31 | 1.31 | 1.31 | 1 |
| programs_by_service | latency p50 | ms | 1.056 | 1.056 | 1.056 | 1 |
| programs_by_service | latency p95 | ms | 1.178 | 1.178 | 1.178 | 1 |
| programs_by_service | latency p99 | ms | 1.25 | 1.25 | 1.25 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311126660 | 311126660 | 311126660 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 913.372 | 913.372 | 913.372 | 1 |
| record_by_id | cpu_ms | ms | 240 | 240 | 240 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.56 | 0.56 | 0.56 | 1 |
| record_by_id | latency p50 | ms | 0.425 | 0.425 | 0.425 | 1 |
| record_by_id | latency p95 | ms | 0.49 | 0.49 | 0.49 | 1 |
| record_by_id | latency p99 | ms | 0.508 | 0.508 | 0.508 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477395 | 1477395 | 1477395 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2180.333 | 2180.333 | 2180.333 | 1 |
| records_list | cpu_ms | ms | 4860 | 4860 | 4860 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 6.307 | 6.307 | 6.307 | 1 |
| records_list | latency p50 | ms | 5.166 | 5.166 | 5.166 | 1 |
| records_list | latency p95 | ms | 5.759 | 5.759 | 5.759 | 1 |
| records_list | latency p99 | ms | 6.07 | 6.07 | 6.07 | 1 |
| records_list | logical_write_bytes | bytes | 129047824 | 129047824 | 129047824 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 190.536 | 190.536 | 190.536 | 1 |
| schedule_add | cpu_ms | ms | 2450 | 2450 | 2450 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 50.568 | 50.568 | 50.568 | 1 |
| schedule_add | latency p50 | ms | 5.751 | 5.751 | 5.751 | 1 |
| schedule_add | latency p95 | ms | 8.656 | 8.656 | 8.656 | 1 |
| schedule_add | latency p99 | ms | 11.948 | 11.948 | 11.948 | 1 |
| schedule_add | logical_write_bytes | bytes | 1001508512 | 1001508512 | 1001508512 | 1 |
| schedule_add | physical_write_bytes | bytes | 1001979904 | 1001979904 | 1001979904 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 187.054 | 187.054 | 187.054 | 1 |
| schedule_delete | cpu_ms | ms | 2380 | 2380 | 2380 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 14.608 | 14.608 | 14.608 | 1 |
| schedule_delete | latency p50 | ms | 4.293 | 4.293 | 4.293 | 1 |
| schedule_delete | latency p95 | ms | 8.034 | 8.034 | 8.034 | 1 |
| schedule_delete | latency p99 | ms | 8.958 | 8.958 | 8.958 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1008165408 | 1008165408 | 1008165408 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1010225152 | 1010225152 | 1010225152 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 213.67 | 213.67 | 213.67 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.477 | 0.477 | 0.477 | 1 |
| schedules_list | latency p50 | ms | 0.371 | 0.371 | 0.371 | 1 |
| schedules_list | latency p95 | ms | 0.401 | 0.401 | 0.401 | 1 |
| schedules_list | latency p99 | ms | 0.416 | 0.416 | 0.416 | 1 |
| schedules_list | logical_write_bytes | bytes | 15166000 | 15166000 | 15166000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2527.946 | 2527.946 | 2527.946 | 1 |
| startup | data_ready max | ms | 1352.246 | 1352.246 | 1352.246 | 1 |
| startup | data_ready p50 | ms | 763.071 | 763.071 | 763.071 | 1 |
| startup | http_ready max | ms | 541.234 | 541.234 | 541.234 | 1 |
| startup | http_ready p50 | ms | 63.378 | 63.378 | 63.378 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 300 | 300 | 300 | 1 |
| whole_run | cpu_ms | ms | 78710 | 78710 | 78710 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 228974592 | 228974592 | 228974592 | 1 |
