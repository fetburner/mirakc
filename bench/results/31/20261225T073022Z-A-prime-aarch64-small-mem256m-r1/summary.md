# A-prime (aarch64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:30:23+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16958 | 16958 | 16958 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 168812544 | 168812544 | 168812544 | 1 |
| idle | pss | bytes | 113466368 | 113466368 | 113466368 | 1 |
| idle | rss | bytes | 115126272 | 115126272 | 115126272 | 1 |
| program_by_id | cpu_ms | ms | 20 | 20 | 20 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.209 | 0.209 | 0.209 | 1 |
| program_by_id | latency p50 | ms | 0.078 | 0.078 | 0.078 | 1 |
| program_by_id | latency p95 | ms | 0.085 | 0.085 | 0.085 | 1 |
| program_by_id | latency p99 | ms | 0.098 | 0.098 | 0.098 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373218 | 1373218 | 1373218 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11888.253 | 11888.253 | 11888.253 | 1 |
| programs_all | cpu_ms | ms | 44550 | 44550 | 44550 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 82.311 | 82.311 | 82.311 | 1 |
| programs_all | latency p50 | ms | 42.771 | 42.771 | 42.771 | 1 |
| programs_all | latency p95 | ms | 52.552 | 52.552 | 52.552 | 1 |
| programs_all | latency p99 | ms | 55.318 | 55.318 | 55.318 | 1 |
| programs_all | logical_write_bytes | bytes | 20531663080 | 20531663080 | 20531663080 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 22.879 | 22.879 | 22.879 | 1 |
| programs_by_service | cpu_ms | ms | 520 | 520 | 520 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.102 | 2.102 | 2.102 | 1 |
| programs_by_service | latency p50 | ms | 0.569 | 0.569 | 0.569 | 1 |
| programs_by_service | latency p95 | ms | 0.657 | 0.657 | 0.657 | 1 |
| programs_by_service | latency p99 | ms | 0.797 | 0.797 | 0.797 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310922568 | 310922568 | 310922568 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1713.311 | 1713.311 | 1713.311 | 1 |
| record_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.225 | 0.225 | 0.225 | 1 |
| record_by_id | latency p50 | ms | 0.116 | 0.116 | 0.116 | 1 |
| record_by_id | latency p95 | ms | 0.125 | 0.125 | 0.125 | 1 |
| record_by_id | latency p99 | ms | 0.141 | 0.141 | 0.141 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484578 | 1484578 | 1484578 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 8134.53 | 8134.53 | 8134.53 | 1 |
| records_list | cpu_ms | ms | 1170 | 1170 | 1170 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.577 | 2.577 | 2.577 | 1 |
| records_list | latency p50 | ms | 1.257 | 1.257 | 1.257 | 1 |
| records_list | latency p95 | ms | 1.326 | 1.326 | 1.326 | 1 |
| records_list | latency p99 | ms | 1.473 | 1.473 | 1.473 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 793.643 | 793.643 | 793.643 | 1 |
| schedule_add | cpu_ms | ms | 1250 | 1250 | 1250 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 10.64 | 10.64 | 10.64 | 1 |
| schedule_add | latency p50 | ms | 2.2 | 2.2 | 2.2 | 1 |
| schedule_add | latency p95 | ms | 7.412 | 7.412 | 7.412 | 1 |
| schedule_add | latency p99 | ms | 7.794 | 7.794 | 7.794 | 1 |
| schedule_add | logical_write_bytes | bytes | 1016641970 | 1016641970 | 1016641970 | 1 |
| schedule_add | physical_write_bytes | bytes | 1017069568 | 1017069568 | 1017069568 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 332.442 | 332.442 | 332.442 | 1 |
| schedule_delete | cpu_ms | ms | 1240 | 1240 | 1240 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 24.502 | 24.502 | 24.502 | 1 |
| schedule_delete | latency p50 | ms | 1.963 | 1.963 | 1.963 | 1 |
| schedule_delete | latency p95 | ms | 6.912 | 6.912 | 6.912 | 1 |
| schedule_delete | latency p99 | ms | 7.831 | 7.831 | 7.831 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1023847649 | 1023847649 | 1023847649 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1025896448 | 1025896448 | 1025896448 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 354.458 | 354.458 | 354.458 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.225 | 0.225 | 0.225 | 1 |
| schedules_list | latency p50 | ms | 0.099 | 0.099 | 0.099 | 1 |
| schedules_list | latency p95 | ms | 0.106 | 0.106 | 0.106 | 1 |
| schedules_list | latency p99 | ms | 0.119 | 0.119 | 0.119 | 1 |
| schedules_list | logical_write_bytes | bytes | 14382000 | 14382000 | 14382000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9516.219 | 9516.219 | 9516.219 | 1 |
| startup | data_ready max | ms | 379.593 | 379.593 | 379.593 | 1 |
| startup | data_ready p50 | ms | 374.102 | 374.102 | 374.102 | 1 |
| startup | http_ready max | ms | 49.438 | 49.438 | 49.438 | 1 |
| startup | http_ready p50 | ms | 39.898 | 39.898 | 39.898 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 140 | 140 | 140 | 1 |
| whole_run | cpu_ms | ms | 53900 | 53900 | 53900 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 233951232 | 233951232 | 233951232 | 1 |
