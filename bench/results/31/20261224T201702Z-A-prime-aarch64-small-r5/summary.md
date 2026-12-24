# A-prime (aarch64-small-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:17:02+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 19102 | 19102 | 19102 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 159444992 | 159444992 | 159444992 | 1 |
| idle | pss | bytes | 104643584 | 104643584 | 104643584 | 1 |
| idle | rss | bytes | 106319872 | 106319872 | 106319872 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.205 | 0.205 | 0.205 | 1 |
| program_by_id | latency p50 | ms | 0.079 | 0.079 | 0.079 | 1 |
| program_by_id | latency p95 | ms | 0.084 | 0.084 | 0.084 | 1 |
| program_by_id | latency p99 | ms | 0.096 | 0.096 | 0.096 | 1 |
| program_by_id | logical_write_bytes | bytes | 1391074 | 1391074 | 1391074 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11884.513 | 11884.513 | 11884.513 | 1 |
| programs_all | cpu_ms | ms | 45710 | 45710 | 45710 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 62.661 | 62.661 | 62.661 | 1 |
| programs_all | latency p50 | ms | 41.519 | 41.519 | 41.519 | 1 |
| programs_all | latency p95 | ms | 53.66 | 53.66 | 53.66 | 1 |
| programs_all | latency p99 | ms | 54.645 | 54.645 | 54.645 | 1 |
| programs_all | logical_write_bytes | bytes | 20531717128 | 20531717128 | 20531717128 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 22.24 | 22.24 | 22.24 | 1 |
| programs_by_service | cpu_ms | ms | 500 | 500 | 500 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.884 | 0.884 | 0.884 | 1 |
| programs_by_service | latency p50 | ms | 0.565 | 0.565 | 0.565 | 1 |
| programs_by_service | latency p95 | ms | 0.648 | 0.648 | 0.648 | 1 |
| programs_by_service | latency p99 | ms | 0.706 | 0.706 | 0.706 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310885200 | 310885200 | 310885200 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1732.219 | 1732.219 | 1732.219 | 1 |
| record_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.266 | 0.266 | 0.266 | 1 |
| record_by_id | latency p50 | ms | 0.116 | 0.116 | 0.116 | 1 |
| record_by_id | latency p95 | ms | 0.125 | 0.125 | 0.125 | 1 |
| record_by_id | latency p99 | ms | 0.137 | 0.137 | 0.137 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480271 | 1480271 | 1480271 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 8153.13 | 8153.13 | 8153.13 | 1 |
| records_list | cpu_ms | ms | 1150 | 1150 | 1150 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.628 | 1.628 | 1.628 | 1 |
| records_list | latency p50 | ms | 1.239 | 1.239 | 1.239 | 1 |
| records_list | latency p95 | ms | 1.267 | 1.267 | 1.267 | 1 |
| records_list | latency p99 | ms | 1.343 | 1.343 | 1.343 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 805.722 | 805.722 | 805.722 | 1 |
| schedule_add | cpu_ms | ms | 1230 | 1230 | 1230 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 25.003 | 25.003 | 25.003 | 1 |
| schedule_add | latency p50 | ms | 2.153 | 2.153 | 2.153 | 1 |
| schedule_add | latency p95 | ms | 7.121 | 7.121 | 7.121 | 1 |
| schedule_add | latency p99 | ms | 7.756 | 7.756 | 7.756 | 1 |
| schedule_add | logical_write_bytes | bytes | 1004371167 | 1004371167 | 1004371167 | 1 |
| schedule_add | physical_write_bytes | bytes | 1004863488 | 1004863488 | 1004863488 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 331.438 | 331.438 | 331.438 | 1 |
| schedule_delete | cpu_ms | ms | 1260 | 1260 | 1260 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 12.906 | 12.906 | 12.906 | 1 |
| schedule_delete | latency p50 | ms | 1.971 | 1.971 | 1.971 | 1 |
| schedule_delete | latency p95 | ms | 7.107 | 7.107 | 7.107 | 1 |
| schedule_delete | latency p99 | ms | 7.953 | 7.953 | 7.953 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1011505128 | 1011505128 | 1011505128 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1013587968 | 1013587968 | 1013587968 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 359.637 | 359.637 | 359.637 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.238 | 0.238 | 0.238 | 1 |
| schedules_list | latency p50 | ms | 0.103 | 0.103 | 0.103 | 1 |
| schedules_list | latency p95 | ms | 0.11 | 0.11 | 0.11 | 1 |
| schedules_list | latency p99 | ms | 0.127 | 0.127 | 0.127 | 1 |
| schedules_list | logical_write_bytes | bytes | 16484000 | 16484000 | 16484000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9126.195 | 9126.195 | 9126.195 | 1 |
| startup | data_ready max | ms | 376.148 | 376.148 | 376.148 | 1 |
| startup | data_ready p50 | ms | 374.008 | 374.008 | 374.008 | 1 |
| startup | http_ready max | ms | 48.765 | 48.765 | 48.765 | 1 |
| startup | http_ready p50 | ms | 37.461 | 37.461 | 37.461 | 1 |
| whole_run | cgroup_peak | bytes | 252866560 | 252866560 | 252866560 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 150 | 150 | 150 | 1 |
| whole_run | cpu_ms | ms | 55210 | 55210 | 55210 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 194506752 | 194506752 | 194506752 | 1 |
