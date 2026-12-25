# A (aarch64-large-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:03:18+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1610610 | 1610610 | 1610610 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 266539008 | 266539008 | 266539008 | 1 |
| idle | pss | bytes | 124562432 | 124562432 | 124562432 | 1 |
| idle | rss | bytes | 126238720 | 126238720 | 126238720 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 2.61 | 2.61 | 2.61 | 1 |
| program_by_id | latency p50 | ms | 0.077 | 0.077 | 0.077 | 1 |
| program_by_id | latency p95 | ms | 0.083 | 0.083 | 0.083 | 1 |
| program_by_id | latency p99 | ms | 0.095 | 0.095 | 0.095 | 1 |
| program_by_id | logical_write_bytes | bytes | 1388083 | 1388083 | 1388083 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11656.028 | 11656.028 | 11656.028 | 1 |
| programs_all | cpu_ms | ms | 40990 | 40990 | 40990 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 48.655 | 48.655 | 48.655 | 1 |
| programs_all | latency p50 | ms | 37.81 | 37.81 | 37.81 | 1 |
| programs_all | latency p95 | ms | 46.351 | 46.351 | 46.351 | 1 |
| programs_all | latency p99 | ms | 47.139 | 47.139 | 47.139 | 1 |
| programs_all | logical_write_bytes | bytes | 20531723256 | 20531723256 | 20531723256 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 24.822 | 24.822 | 24.822 | 1 |
| programs_by_service | cpu_ms | ms | 490 | 490 | 490 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.915 | 0.915 | 0.915 | 1 |
| programs_by_service | latency p50 | ms | 0.539 | 0.539 | 0.539 | 1 |
| programs_by_service | latency p95 | ms | 0.596 | 0.596 | 0.596 | 1 |
| programs_by_service | latency p99 | ms | 0.65 | 0.65 | 0.65 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310984314 | 310984314 | 310984314 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1823.576 | 1823.576 | 1823.576 | 1 |
| record_by_id | cpu_ms | ms | 80 | 80 | 80 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.277 | 0.277 | 0.277 | 1 |
| record_by_id | latency p50 | ms | 0.116 | 0.116 | 0.116 | 1 |
| record_by_id | latency p95 | ms | 0.131 | 0.131 | 0.131 | 1 |
| record_by_id | latency p99 | ms | 0.177 | 0.177 | 0.177 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473304 | 1473304 | 1473304 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 8106.824 | 8106.824 | 8106.824 | 1 |
| records_list | cpu_ms | ms | 298890 | 298890 | 298890 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 320.191 | 320.191 | 320.191 | 1 |
| records_list | latency p50 | ms | 308.6 | 308.6 | 308.6 | 1 |
| records_list | latency p95 | ms | 315.251 | 315.251 | 315.251 | 1 |
| records_list | latency p99 | ms | 318.041 | 318.041 | 318.041 | 1 |
| records_list | logical_write_bytes | bytes | 12853799832 | 12853799832 | 12853799832 | 1 |
| records_list | physical_write_bytes | bytes | 30228480 | 30228480 | 30228480 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 3.24 | 3.24 | 3.24 | 1 |
| schedule_add | cpu_ms | ms | 2750 | 2750 | 2750 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 16.206 | 16.206 | 16.206 | 1 |
| schedule_add | latency p50 | ms | 7.236 | 7.236 | 7.236 | 1 |
| schedule_add | latency p95 | ms | 10.068 | 10.068 | 10.068 | 1 |
| schedule_add | latency p99 | ms | 11.976 | 11.976 | 11.976 | 1 |
| schedule_add | logical_write_bytes | bytes | 2603530560 | 2603530560 | 2603530560 | 1 |
| schedule_add | physical_write_bytes | bytes | 2604064768 | 2604064768 | 2604064768 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 138.337 | 138.337 | 138.337 | 1 |
| schedule_delete | cpu_ms | ms | 2850 | 2850 | 2850 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 97.876 | 97.876 | 97.876 | 1 |
| schedule_delete | latency p50 | ms | 7.257 | 7.257 | 7.257 | 1 |
| schedule_delete | latency p95 | ms | 10.109 | 10.109 | 10.109 | 1 |
| schedule_delete | latency p99 | ms | 13.329 | 13.329 | 13.329 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2770014674 | 2770014674 | 2770014674 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2772152320 | 2772152320 | 2772152320 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 139.761 | 139.761 | 139.761 | 1 |
| schedules_list | cpu_ms | ms | 2380 | 2380 | 2380 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 3.092 | 3.092 | 3.092 | 1 |
| schedules_list | latency p50 | ms | 2.523 | 2.523 | 2.523 | 1 |
| schedules_list | latency p95 | ms | 2.588 | 2.588 | 2.588 | 1 |
| schedules_list | latency p99 | ms | 2.604 | 2.604 | 2.604 | 1 |
| schedules_list | logical_write_bytes | bytes | 1290956000 | 1290956000 | 1290956000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 392.837 | 392.837 | 392.837 | 1 |
| startup | data_ready max | ms | 2715.073 | 2715.073 | 2715.073 | 1 |
| startup | data_ready p50 | ms | 2680.375 | 2680.375 | 2680.375 | 1 |
| startup | http_ready max | ms | 45.228 | 45.228 | 45.228 | 1 |
| startup | http_ready p50 | ms | 36.568 | 36.568 | 36.568 | 1 |
| whole_run | cgroup_peak | bytes | 457773056 | 457773056 | 457773056 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 130 | 130 | 130 | 1 |
| whole_run | cpu_ms | ms | 384720 | 384720 | 384720 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 282169344 | 282169344 | 282169344 | 1 |
