# A-prime (x86_64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T14:13:58+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 13713 | 13713 | 13713 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 170807296 | 170807296 | 170807296 | 1 |
| idle | pss | bytes | 115590144 | 115590144 | 115590144 | 1 |
| idle | rss | bytes | 118030336 | 118030336 | 118030336 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.226 | 0.226 | 0.226 | 1 |
| program_by_id | latency p50 | ms | 0.106 | 0.106 | 0.106 | 1 |
| program_by_id | latency p95 | ms | 0.138 | 0.138 | 0.138 | 1 |
| program_by_id | latency p99 | ms | 0.157 | 0.157 | 0.157 | 1 |
| program_by_id | logical_write_bytes | bytes | 1379111 | 1379111 | 1379111 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8323.303 | 8323.303 | 8323.303 | 1 |
| programs_all | cpu_ms | ms | 46300 | 46300 | 46300 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 58.411 | 58.411 | 58.411 | 1 |
| programs_all | latency p50 | ms | 47.105 | 47.105 | 47.105 | 1 |
| programs_all | latency p95 | ms | 49.666 | 49.666 | 49.666 | 1 |
| programs_all | latency p99 | ms | 53.772 | 53.772 | 53.772 | 1 |
| programs_all | logical_write_bytes | bytes | 20531871760 | 20531871760 | 20531871760 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.127 | 21.127 | 21.127 | 1 |
| programs_by_service | cpu_ms | ms | 570 | 570 | 570 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.926 | 0.926 | 0.926 | 1 |
| programs_by_service | latency p50 | ms | 0.709 | 0.709 | 0.709 | 1 |
| programs_by_service | latency p95 | ms | 0.795 | 0.795 | 0.795 | 1 |
| programs_by_service | latency p99 | ms | 0.836 | 0.836 | 0.836 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310969644 | 310969644 | 310969644 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1373.435 | 1373.435 | 1373.435 | 1 |
| record_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.313 | 0.313 | 0.313 | 1 |
| record_by_id | latency p50 | ms | 0.172 | 0.172 | 0.172 | 1 |
| record_by_id | latency p95 | ms | 0.21 | 0.21 | 0.21 | 1 |
| record_by_id | latency p99 | ms | 0.22 | 0.22 | 0.22 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485426 | 1485426 | 1485426 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5587.293 | 5587.293 | 5587.293 | 1 |
| records_list | cpu_ms | ms | 1180 | 1180 | 1180 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.619 | 1.619 | 1.619 | 1 |
| records_list | latency p50 | ms | 1.278 | 1.278 | 1.278 | 1 |
| records_list | latency p95 | ms | 1.407 | 1.407 | 1.407 | 1 |
| records_list | latency p99 | ms | 1.471 | 1.471 | 1.471 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 762.395 | 762.395 | 762.395 | 1 |
| schedule_add | cpu_ms | ms | 1430 | 1430 | 1430 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 10.382 | 10.382 | 10.382 | 1 |
| schedule_add | latency p50 | ms | 1.811 | 1.811 | 1.811 | 1 |
| schedule_add | latency p95 | ms | 8.023 | 8.023 | 8.023 | 1 |
| schedule_add | latency p99 | ms | 8.383 | 8.383 | 8.383 | 1 |
| schedule_add | logical_write_bytes | bytes | 992388181 | 992388181 | 992388181 | 1 |
| schedule_add | physical_write_bytes | bytes | 992923648 | 992923648 | 992923648 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 265.884 | 265.884 | 265.884 | 1 |
| schedule_delete | cpu_ms | ms | 1390 | 1390 | 1390 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 7.616 | 7.616 | 7.616 | 1 |
| schedule_delete | latency p50 | ms | 3.018 | 3.018 | 3.018 | 1 |
| schedule_delete | latency p95 | ms | 6.564 | 6.564 | 6.564 | 1 |
| schedule_delete | latency p99 | ms | 6.898 | 6.898 | 6.898 | 1 |
| schedule_delete | logical_write_bytes | bytes | 998150268 | 998150268 | 998150268 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1000271872 | 1000271872 | 1000271872 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 286.124 | 286.124 | 286.124 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.437 | 0.437 | 0.437 | 1 |
| schedules_list | latency p50 | ms | 0.133 | 0.133 | 0.133 | 1 |
| schedules_list | latency p95 | ms | 0.168 | 0.168 | 0.168 | 1 |
| schedules_list | latency p99 | ms | 0.198 | 0.198 | 0.198 | 1 |
| schedules_list | logical_write_bytes | bytes | 11156000 | 11156000 | 11156000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6736.656 | 6736.656 | 6736.656 | 1 |
| startup | data_ready max | ms | 429.063 | 429.063 | 429.063 | 1 |
| startup | data_ready p50 | ms | 421.065 | 421.065 | 421.065 | 1 |
| startup | http_ready max | ms | 58.871 | 58.871 | 58.871 | 1 |
| startup | http_ready p50 | ms | 52.633 | 52.633 | 52.633 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 56520 | 56520 | 56520 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 222433280 | 222433280 | 222433280 | 1 |
