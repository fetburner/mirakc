# A-prime (aarch64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T16:04:28+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 14040 | 14040 | 14040 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 168607744 | 168607744 | 168607744 | 1 |
| idle | pss | bytes | 114990080 | 114990080 | 114990080 | 1 |
| idle | rss | bytes | 116666368 | 116666368 | 116666368 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.458 | 0.458 | 0.458 | 1 |
| program_by_id | latency p50 | ms | 0.282 | 0.282 | 0.282 | 1 |
| program_by_id | latency p95 | ms | 0.328 | 0.328 | 0.328 | 1 |
| program_by_id | latency p99 | ms | 0.345 | 0.345 | 0.345 | 1 |
| program_by_id | logical_write_bytes | bytes | 1386239 | 1386239 | 1386239 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3274.353 | 3274.353 | 3274.353 | 1 |
| programs_all | cpu_ms | ms | 54390 | 54390 | 54390 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 64.336 | 64.336 | 64.336 | 1 |
| programs_all | latency p50 | ms | 51.662 | 51.662 | 51.662 | 1 |
| programs_all | latency p95 | ms | 57.617 | 57.617 | 57.617 | 1 |
| programs_all | latency p99 | ms | 60.55 | 60.55 | 60.55 | 1 |
| programs_all | logical_write_bytes | bytes | 20531726400 | 20531726400 | 20531726400 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.224 | 19.224 | 19.224 | 1 |
| programs_by_service | cpu_ms | ms | 790 | 790 | 790 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.186 | 1.186 | 1.186 | 1 |
| programs_by_service | latency p50 | ms | 0.999 | 0.999 | 0.999 | 1 |
| programs_by_service | latency p95 | ms | 1.103 | 1.103 | 1.103 | 1 |
| programs_by_service | latency p99 | ms | 1.143 | 1.143 | 1.143 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311200793 | 311200793 | 311200793 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 974.483 | 974.483 | 974.483 | 1 |
| record_by_id | cpu_ms | ms | 240 | 240 | 240 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.537 | 0.537 | 0.537 | 1 |
| record_by_id | latency p50 | ms | 0.4 | 0.4 | 0.4 | 1 |
| record_by_id | latency p95 | ms | 0.483 | 0.483 | 0.483 | 1 |
| record_by_id | latency p99 | ms | 0.503 | 0.503 | 0.503 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477501 | 1477501 | 1477501 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2283.483 | 2283.483 | 2283.483 | 1 |
| records_list | cpu_ms | ms | 1680 | 1680 | 1680 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.132 | 2.132 | 2.132 | 1 |
| records_list | latency p50 | ms | 1.853 | 1.853 | 1.853 | 1 |
| records_list | latency p95 | ms | 2.016 | 2.016 | 2.016 | 1 |
| records_list | latency p99 | ms | 2.077 | 2.077 | 2.077 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 523.354 | 523.354 | 523.354 | 1 |
| schedule_add | cpu_ms | ms | 2080 | 2080 | 2080 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.511 | 9.511 | 9.511 | 1 |
| schedule_add | latency p50 | ms | 2.976 | 2.976 | 2.976 | 1 |
| schedule_add | latency p95 | ms | 5.936 | 5.936 | 5.936 | 1 |
| schedule_add | latency p99 | ms | 7.584 | 7.584 | 7.584 | 1 |
| schedule_add | logical_write_bytes | bytes | 1013588845 | 1013588845 | 1013588845 | 1 |
| schedule_add | physical_write_bytes | bytes | 1014050816 | 1014050816 | 1014050816 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 304.27 | 304.27 | 304.27 | 1 |
| schedule_delete | cpu_ms | ms | 2040 | 2040 | 2040 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 9.277 | 9.277 | 9.277 | 1 |
| schedule_delete | latency p50 | ms | 2.768 | 2.768 | 2.768 | 1 |
| schedule_delete | latency p95 | ms | 6.093 | 6.093 | 6.093 | 1 |
| schedule_delete | latency p99 | ms | 7.211 | 7.211 | 7.211 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1020080613 | 1020080613 | 1020080613 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1022144512 | 1022144512 | 1022144512 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 325.662 | 325.662 | 325.662 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.51 | 0.51 | 0.51 | 1 |
| schedules_list | latency p50 | ms | 0.357 | 0.357 | 0.357 | 1 |
| schedules_list | latency p95 | ms | 0.39 | 0.39 | 0.39 | 1 |
| schedules_list | latency p99 | ms | 0.408 | 0.408 | 0.408 | 1 |
| schedules_list | logical_write_bytes | bytes | 11379000 | 11379000 | 11379000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2621.54 | 2621.54 | 2621.54 | 1 |
| startup | data_ready max | ms | 491.927 | 491.927 | 491.927 | 1 |
| startup | data_ready p50 | ms | 485.26 | 485.26 | 485.26 | 1 |
| startup | http_ready max | ms | 59.11 | 59.11 | 59.11 | 1 |
| startup | http_ready p50 | ms | 53.181 | 53.181 | 53.181 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 67840 | 67840 | 67840 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 217198592 | 217198592 | 217198592 | 1 |
