# A-prime (aarch64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T21:10:31+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16884 | 16884 | 16884 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 164868096 | 164868096 | 164868096 | 1 |
| idle | pss | bytes | 109980672 | 109980672 | 109980672 | 1 |
| idle | rss | bytes | 111656960 | 111656960 | 111656960 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.481 | 0.481 | 0.481 | 1 |
| program_by_id | latency p50 | ms | 0.312 | 0.312 | 0.312 | 1 |
| program_by_id | latency p95 | ms | 0.345 | 0.345 | 0.345 | 1 |
| program_by_id | latency p99 | ms | 0.364 | 0.364 | 0.364 | 1 |
| program_by_id | logical_write_bytes | bytes | 1384457 | 1384457 | 1384457 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2959.16 | 2959.16 | 2959.16 | 1 |
| programs_all | cpu_ms | ms | 57190 | 57190 | 57190 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 64.943 | 64.943 | 64.943 | 1 |
| programs_all | latency p50 | ms | 54.858 | 54.858 | 54.858 | 1 |
| programs_all | latency p95 | ms | 60.548 | 60.548 | 60.548 | 1 |
| programs_all | latency p99 | ms | 62.809 | 62.809 | 62.809 | 1 |
| programs_all | logical_write_bytes | bytes | 20531739016 | 20531739016 | 20531739016 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.163 | 18.163 | 18.163 | 1 |
| programs_by_service | cpu_ms | ms | 890 | 890 | 890 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.373 | 2.373 | 2.373 | 1 |
| programs_by_service | latency p50 | ms | 1.08 | 1.08 | 1.08 | 1 |
| programs_by_service | latency p95 | ms | 1.28 | 1.28 | 1.28 | 1 |
| programs_by_service | latency p99 | ms | 1.355 | 1.355 | 1.355 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310998809 | 310998809 | 310998809 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 882.811 | 882.811 | 882.811 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.536 | 0.536 | 0.536 | 1 |
| record_by_id | latency p50 | ms | 0.393 | 0.393 | 0.393 | 1 |
| record_by_id | latency p95 | ms | 0.453 | 0.453 | 0.453 | 1 |
| record_by_id | latency p99 | ms | 0.481 | 0.481 | 0.481 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482923 | 1482923 | 1482923 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2360.576 | 2360.576 | 2360.576 | 1 |
| records_list | cpu_ms | ms | 1690 | 1690 | 1690 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.176 | 2.176 | 2.176 | 1 |
| records_list | latency p50 | ms | 1.921 | 1.921 | 1.921 | 1 |
| records_list | latency p95 | ms | 2.027 | 2.027 | 2.027 | 1 |
| records_list | latency p99 | ms | 2.081 | 2.081 | 2.081 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 516.635 | 516.635 | 516.635 | 1 |
| schedule_add | cpu_ms | ms | 2320 | 2320 | 2320 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.767 | 9.767 | 9.767 | 1 |
| schedule_add | latency p50 | ms | 5.012 | 5.012 | 5.012 | 1 |
| schedule_add | latency p95 | ms | 8.061 | 8.061 | 8.061 | 1 |
| schedule_add | latency p99 | ms | 8.91 | 8.91 | 8.91 | 1 |
| schedule_add | logical_write_bytes | bytes | 1014295307 | 1014295307 | 1014295307 | 1 |
| schedule_add | physical_write_bytes | bytes | 1014800384 | 1014800384 | 1014800384 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 195.521 | 195.521 | 195.521 | 1 |
| schedule_delete | cpu_ms | ms | 2290 | 2290 | 2290 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 9.811 | 9.811 | 9.811 | 1 |
| schedule_delete | latency p50 | ms | 4.109 | 4.109 | 4.109 | 1 |
| schedule_delete | latency p95 | ms | 8.068 | 8.068 | 8.068 | 1 |
| schedule_delete | latency p99 | ms | 8.969 | 8.969 | 8.969 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1021116069 | 1021116069 | 1021116069 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1023221760 | 1023221760 | 1023221760 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 214.387 | 214.387 | 214.387 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.432 | 0.432 | 0.432 | 1 |
| schedules_list | latency p50 | ms | 0.351 | 0.351 | 0.351 | 1 |
| schedules_list | latency p95 | ms | 0.375 | 0.375 | 0.375 | 1 |
| schedules_list | latency p99 | ms | 0.392 | 0.392 | 0.392 | 1 |
| schedules_list | logical_write_bytes | bytes | 14307000 | 14307000 | 14307000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2664.799 | 2664.799 | 2664.799 | 1 |
| startup | data_ready max | ms | 1130.109 | 1130.109 | 1130.109 | 1 |
| startup | data_ready p50 | ms | 678.694 | 678.694 | 678.694 | 1 |
| startup | http_ready max | ms | 303.093 | 303.093 | 303.093 | 1 |
| startup | http_ready p50 | ms | 56.861 | 56.861 | 56.861 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 71500 | 71500 | 71500 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 221519872 | 221519872 | 221519872 | 1 |
