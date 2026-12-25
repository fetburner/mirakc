# A (x86_64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T07:35:57+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 13863 | 13863 | 13863 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 173576192 | 173576192 | 173576192 | 1 |
| idle | pss | bytes | 118247424 | 118247424 | 118247424 | 1 |
| idle | rss | bytes | 120692736 | 120692736 | 120692736 | 1 |
| program_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.197 | 0.197 | 0.197 | 1 |
| program_by_id | latency p50 | ms | 0.149 | 0.149 | 0.149 | 1 |
| program_by_id | latency p95 | ms | 0.17 | 0.17 | 0.17 | 1 |
| program_by_id | latency p99 | ms | 0.183 | 0.183 | 0.183 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373218 | 1373218 | 1373218 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6349.963 | 6349.963 | 6349.963 | 1 |
| programs_all | cpu_ms | ms | 45040 | 45040 | 45040 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 86.309 | 86.309 | 86.309 | 1 |
| programs_all | latency p50 | ms | 41.532 | 41.532 | 41.532 | 1 |
| programs_all | latency p95 | ms | 53.901 | 53.901 | 53.901 | 1 |
| programs_all | latency p99 | ms | 56.185 | 56.185 | 56.185 | 1 |
| programs_all | logical_write_bytes | bytes | 20531686120 | 20531686120 | 20531686120 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 22.89 | 22.89 | 22.89 | 1 |
| programs_by_service | cpu_ms | ms | 480 | 480 | 480 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.87 | 0.87 | 0.87 | 1 |
| programs_by_service | latency p50 | ms | 0.595 | 0.595 | 0.595 | 1 |
| programs_by_service | latency p95 | ms | 0.689 | 0.689 | 0.689 | 1 |
| programs_by_service | latency p99 | ms | 0.762 | 0.762 | 0.762 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310922568 | 310922568 | 310922568 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1641.109 | 1641.109 | 1641.109 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.253 | 0.253 | 0.253 | 1 |
| record_by_id | latency p50 | ms | 0.192 | 0.192 | 0.192 | 1 |
| record_by_id | latency p95 | ms | 0.225 | 0.225 | 0.225 | 1 |
| record_by_id | latency p99 | ms | 0.232 | 0.232 | 0.232 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484578 | 1484578 | 1484578 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5051.654 | 5051.654 | 5051.654 | 1 |
| records_list | cpu_ms | ms | 3680 | 3680 | 3680 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 8.885 | 8.885 | 8.885 | 1 |
| records_list | latency p50 | ms | 3.67 | 3.67 | 3.67 | 1 |
| records_list | latency p95 | ms | 3.848 | 3.848 | 3.848 | 1 |
| records_list | latency p99 | ms | 4.127 | 4.127 | 4.127 | 1 |
| records_list | logical_write_bytes | bytes | 129047912 | 129047912 | 129047912 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 273.706 | 273.706 | 273.706 | 1 |
| schedule_add | cpu_ms | ms | 1020 | 1020 | 1020 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 54.691 | 54.691 | 54.691 | 1 |
| schedule_add | latency p50 | ms | 2.751 | 2.751 | 2.751 | 1 |
| schedule_add | latency p95 | ms | 9.597 | 9.597 | 9.597 | 1 |
| schedule_add | latency p99 | ms | 9.886 | 9.886 | 9.886 | 1 |
| schedule_add | logical_write_bytes | bytes | 1002537557 | 1002537557 | 1002537557 | 1 |
| schedule_add | physical_write_bytes | bytes | 1003069440 | 1003069440 | 1003069440 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 262.558 | 262.558 | 262.558 | 1 |
| schedule_delete | cpu_ms | ms | 1020 | 1020 | 1020 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 37.792 | 37.792 | 37.792 | 1 |
| schedule_delete | latency p50 | ms | 2.081 | 2.081 | 2.081 | 1 |
| schedule_delete | latency p95 | ms | 8.41 | 8.41 | 8.41 | 1 |
| schedule_delete | latency p99 | ms | 9.857 | 9.857 | 9.857 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1009470075 | 1009470075 | 1009470075 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1011585024 | 1011585024 | 1011585024 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 282.883 | 282.883 | 282.883 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.235 | 0.235 | 0.235 | 1 |
| schedules_list | latency p50 | ms | 0.125 | 0.125 | 0.125 | 1 |
| schedules_list | latency p95 | ms | 0.19 | 0.19 | 0.19 | 1 |
| schedules_list | latency p99 | ms | 0.203 | 0.203 | 0.203 | 1 |
| schedules_list | logical_write_bytes | bytes | 11254000 | 11254000 | 11254000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6687.565 | 6687.565 | 6687.565 | 1 |
| startup | data_ready max | ms | 444 | 444 | 444 | 1 |
| startup | data_ready p50 | ms | 430.287 | 430.287 | 430.287 | 1 |
| startup | http_ready max | ms | 70.279 | 70.279 | 70.279 | 1 |
| startup | http_ready p50 | ms | 57.737 | 57.737 | 57.737 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 200 | 200 | 200 | 1 |
| whole_run | cpu_ms | ms | 57170 | 57170 | 57170 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 239648768 | 239648768 | 239648768 | 1 |
