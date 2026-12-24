# A-prime (x86_64-small-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:27:15+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 18348 | 18348 | 18348 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 169709568 | 169709568 | 169709568 | 1 |
| idle | pss | bytes | 114124800 | 114124800 | 114124800 | 1 |
| idle | rss | bytes | 116621312 | 116621312 | 116621312 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.25 | 0.25 | 0.25 | 1 |
| program_by_id | latency p50 | ms | 0.129 | 0.129 | 0.129 | 1 |
| program_by_id | latency p95 | ms | 0.182 | 0.182 | 0.182 | 1 |
| program_by_id | latency p99 | ms | 0.199 | 0.199 | 0.199 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393184 | 1393184 | 1393184 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6724.915 | 6724.915 | 6724.915 | 1 |
| programs_all | cpu_ms | ms | 51260 | 51260 | 51260 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 73.246 | 73.246 | 73.246 | 1 |
| programs_all | latency p50 | ms | 46.958 | 46.958 | 46.958 | 1 |
| programs_all | latency p95 | ms | 59.544 | 59.544 | 59.544 | 1 |
| programs_all | latency p99 | ms | 62.494 | 62.494 | 62.494 | 1 |
| programs_all | logical_write_bytes | bytes | 20531729512 | 20531729512 | 20531729512 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 20.085 | 20.085 | 20.085 | 1 |
| programs_by_service | cpu_ms | ms | 530 | 530 | 530 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.878 | 0.878 | 0.878 | 1 |
| programs_by_service | latency p50 | ms | 0.644 | 0.644 | 0.644 | 1 |
| programs_by_service | latency p95 | ms | 0.753 | 0.753 | 0.753 | 1 |
| programs_by_service | latency p99 | ms | 0.798 | 0.798 | 0.798 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310827684 | 310827684 | 310827684 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1509.193 | 1509.193 | 1509.193 | 1 |
| record_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.327 | 0.327 | 0.327 | 1 |
| record_by_id | latency p50 | ms | 0.216 | 0.216 | 0.216 | 1 |
| record_by_id | latency p95 | ms | 0.259 | 0.259 | 0.259 | 1 |
| record_by_id | latency p99 | ms | 0.292 | 0.292 | 0.292 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480298 | 1480298 | 1480298 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4497.286 | 4497.286 | 4497.286 | 1 |
| records_list | cpu_ms | ms | 1730 | 1730 | 1730 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 4.442 | 4.442 | 4.442 | 1 |
| records_list | latency p50 | ms | 1.822 | 1.822 | 1.822 | 1 |
| records_list | latency p95 | ms | 1.964 | 1.964 | 1.964 | 1 |
| records_list | latency p99 | ms | 2.746 | 2.746 | 2.746 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 537.851 | 537.851 | 537.851 | 1 |
| schedule_add | cpu_ms | ms | 1390 | 1390 | 1390 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 25.079 | 25.079 | 25.079 | 1 |
| schedule_add | latency p50 | ms | 5.019 | 5.019 | 5.019 | 1 |
| schedule_add | latency p95 | ms | 9.062 | 9.062 | 9.062 | 1 |
| schedule_add | latency p99 | ms | 9.869 | 9.869 | 9.869 | 1 |
| schedule_add | logical_write_bytes | bytes | 1016922929 | 1016922929 | 1016922929 | 1 |
| schedule_add | physical_write_bytes | bytes | 1017430016 | 1017430016 | 1017430016 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 189.968 | 189.968 | 189.968 | 1 |
| schedule_delete | cpu_ms | ms | 1530 | 1530 | 1530 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 12.95 | 12.95 | 12.95 | 1 |
| schedule_delete | latency p50 | ms | 4.802 | 4.802 | 4.802 | 1 |
| schedule_delete | latency p95 | ms | 8.832 | 8.832 | 8.832 | 1 |
| schedule_delete | latency p99 | ms | 10.249 | 10.249 | 10.249 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1024071356 | 1024071356 | 1024071356 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1026170880 | 1026170880 | 1026170880 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 202.142 | 202.142 | 202.142 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.28 | 0.28 | 0.28 | 1 |
| schedules_list | latency p50 | ms | 0.138 | 0.138 | 0.138 | 1 |
| schedules_list | latency p95 | ms | 0.207 | 0.207 | 0.207 | 1 |
| schedules_list | latency p99 | ms | 0.223 | 0.223 | 0.223 | 1 |
| schedules_list | logical_write_bytes | bytes | 15745000 | 15745000 | 15745000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6405.107 | 6405.107 | 6405.107 | 1 |
| startup | data_ready max | ms | 493.231 | 493.231 | 493.231 | 1 |
| startup | data_ready p50 | ms | 460.224 | 460.224 | 460.224 | 1 |
| startup | http_ready max | ms | 57.192 | 57.192 | 57.192 | 1 |
| startup | http_ready p50 | ms | 53.036 | 53.036 | 53.036 | 1 |
| whole_run | cgroup_peak | bytes | 289198080 | 289198080 | 289198080 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 230 | 230 | 230 | 1 |
| whole_run | cpu_ms | ms | 62670 | 62670 | 62670 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 230936576 | 230936576 | 230936576 | 1 |
