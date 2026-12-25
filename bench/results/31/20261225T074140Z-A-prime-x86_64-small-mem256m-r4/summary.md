# A-prime (x86_64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:41:40+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16327 | 16327 | 16327 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 176123904 | 176123904 | 176123904 | 1 |
| idle | pss | bytes | 120668160 | 120668160 | 120668160 | 1 |
| idle | rss | bytes | 123092992 | 123092992 | 123092992 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.292 | 0.292 | 0.292 | 1 |
| program_by_id | latency p50 | ms | 0.154 | 0.154 | 0.154 | 1 |
| program_by_id | latency p95 | ms | 0.196 | 0.196 | 0.196 | 1 |
| program_by_id | latency p99 | ms | 0.213 | 0.213 | 0.213 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373218 | 1373218 | 1373218 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6298.667 | 6298.667 | 6298.667 | 1 |
| programs_all | cpu_ms | ms | 49940 | 49940 | 49940 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 67.49 | 67.49 | 67.49 | 1 |
| programs_all | latency p50 | ms | 48.41 | 48.41 | 48.41 | 1 |
| programs_all | latency p95 | ms | 60.123 | 60.123 | 60.123 | 1 |
| programs_all | latency p99 | ms | 63.059 | 63.059 | 63.059 | 1 |
| programs_all | logical_write_bytes | bytes | 20531863032 | 20531863032 | 20531863032 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.75 | 19.75 | 19.75 | 1 |
| programs_by_service | cpu_ms | ms | 680 | 680 | 680 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.534 | 1.534 | 1.534 | 1 |
| programs_by_service | latency p50 | ms | 0.818 | 0.818 | 0.818 | 1 |
| programs_by_service | latency p95 | ms | 1.015 | 1.015 | 1.015 | 1 |
| programs_by_service | latency p99 | ms | 1.057 | 1.057 | 1.057 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310922568 | 310922568 | 310922568 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1160.42 | 1160.42 | 1160.42 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.384 | 0.384 | 0.384 | 1 |
| record_by_id | latency p50 | ms | 0.203 | 0.203 | 0.203 | 1 |
| record_by_id | latency p95 | ms | 0.27 | 0.27 | 0.27 | 1 |
| record_by_id | latency p99 | ms | 0.3 | 0.3 | 0.3 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484578 | 1484578 | 1484578 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4470.491 | 4470.491 | 4470.491 | 1 |
| records_list | cpu_ms | ms | 1330 | 1330 | 1330 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.984 | 1.984 | 1.984 | 1 |
| records_list | latency p50 | ms | 1.501 | 1.501 | 1.501 | 1 |
| records_list | latency p95 | ms | 1.576 | 1.576 | 1.576 | 1 |
| records_list | latency p99 | ms | 1.607 | 1.607 | 1.607 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 656.107 | 656.107 | 656.107 | 1 |
| schedule_add | cpu_ms | ms | 1500 | 1500 | 1500 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 11.955 | 11.955 | 11.955 | 1 |
| schedule_add | latency p50 | ms | 4.999 | 4.999 | 4.999 | 1 |
| schedule_add | latency p95 | ms | 8.937 | 8.937 | 8.937 | 1 |
| schedule_add | latency p99 | ms | 9.158 | 9.158 | 9.158 | 1 |
| schedule_add | logical_write_bytes | bytes | 995375608 | 995375608 | 995375608 | 1 |
| schedule_add | physical_write_bytes | bytes | 995876864 | 995876864 | 995876864 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 197.864 | 197.864 | 197.864 | 1 |
| schedule_delete | cpu_ms | ms | 1470 | 1470 | 1470 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 22.342 | 22.342 | 22.342 | 1 |
| schedule_delete | latency p50 | ms | 4.875 | 4.875 | 4.875 | 1 |
| schedule_delete | latency p95 | ms | 8.866 | 8.866 | 8.866 | 1 |
| schedule_delete | latency p99 | ms | 9.061 | 9.061 | 9.061 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1001888996 | 1001888996 | 1001888996 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1003974656 | 1003974656 | 1003974656 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 212.779 | 212.779 | 212.779 | 1 |
| schedules_list | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.319 | 0.319 | 0.319 | 1 |
| schedules_list | latency p50 | ms | 0.216 | 0.216 | 0.216 | 1 |
| schedules_list | latency p95 | ms | 0.257 | 0.257 | 0.257 | 1 |
| schedules_list | latency p99 | ms | 0.272 | 0.272 | 0.272 | 1 |
| schedules_list | logical_write_bytes | bytes | 13782000 | 13782000 | 13782000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4769.774 | 4769.774 | 4769.774 | 1 |
| startup | data_ready max | ms | 1753.539 | 1753.539 | 1753.539 | 1 |
| startup | data_ready p50 | ms | 1235.58 | 1235.58 | 1235.58 | 1 |
| startup | http_ready max | ms | 1012.109 | 1012.109 | 1012.109 | 1 |
| startup | http_ready p50 | ms | 503.935 | 503.935 | 503.935 | 1 |
| whole_run | cgroup_peak | bytes | 267767808 | 267767808 | 267767808 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 210 | 210 | 210 | 1 |
| whole_run | cpu_ms | ms | 61040 | 61040 | 61040 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 209342464 | 209342464 | 209342464 | 1 |
