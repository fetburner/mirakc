# A-prime (aarch64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:56:55+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17774 | 17774 | 17774 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 155799552 | 155799552 | 155799552 | 1 |
| idle | pss | bytes | 101194752 | 101194752 | 101194752 | 1 |
| idle | rss | bytes | 102871040 | 102871040 | 102871040 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.488 | 0.488 | 0.488 | 1 |
| program_by_id | latency p50 | ms | 0.316 | 0.316 | 0.316 | 1 |
| program_by_id | latency p95 | ms | 0.347 | 0.347 | 0.347 | 1 |
| program_by_id | latency p99 | ms | 0.368 | 0.368 | 0.368 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387287 | 1387287 | 1387287 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2933.115 | 2933.115 | 2933.115 | 1 |
| programs_all | cpu_ms | ms | 58260 | 58260 | 58260 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 85.606 | 85.606 | 85.606 | 1 |
| programs_all | latency p50 | ms | 55.027 | 55.027 | 55.027 | 1 |
| programs_all | latency p95 | ms | 61.927 | 61.927 | 61.927 | 1 |
| programs_all | latency p99 | ms | 65.056 | 65.056 | 65.056 | 1 |
| programs_all | logical_write_bytes | bytes | 20531728672 | 20531728672 | 20531728672 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.029 | 18.029 | 18.029 | 1 |
| programs_by_service | cpu_ms | ms | 980 | 980 | 980 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.114 | 2.114 | 2.114 | 1 |
| programs_by_service | latency p50 | ms | 1.211 | 1.211 | 1.211 | 1 |
| programs_by_service | latency p95 | ms | 1.391 | 1.391 | 1.391 | 1 |
| programs_by_service | latency p99 | ms | 1.473 | 1.473 | 1.473 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311126660 | 311126660 | 311126660 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 825.293 | 825.293 | 825.293 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.549 | 0.549 | 0.549 | 1 |
| record_by_id | latency p50 | ms | 0.413 | 0.413 | 0.413 | 1 |
| record_by_id | latency p95 | ms | 0.49 | 0.49 | 0.49 | 1 |
| record_by_id | latency p99 | ms | 0.522 | 0.522 | 0.522 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477387 | 1477387 | 1477387 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2220.426 | 2220.426 | 2220.426 | 1 |
| records_list | cpu_ms | ms | 1760 | 1760 | 1760 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.275 | 2.275 | 2.275 | 1 |
| records_list | latency p50 | ms | 1.939 | 1.939 | 1.939 | 1 |
| records_list | latency p95 | ms | 2.124 | 2.124 | 2.124 | 1 |
| records_list | latency p99 | ms | 2.178 | 2.178 | 2.178 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 501.013 | 501.013 | 501.013 | 1 |
| schedule_add | cpu_ms | ms | 2460 | 2460 | 2460 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.947 | 9.947 | 9.947 | 1 |
| schedule_add | latency p50 | ms | 5.088 | 5.088 | 5.088 | 1 |
| schedule_add | latency p95 | ms | 8.313 | 8.313 | 8.313 | 1 |
| schedule_add | latency p99 | ms | 9.023 | 9.023 | 9.023 | 1 |
| schedule_add | logical_write_bytes | bytes | 1001508320 | 1001508320 | 1001508320 | 1 |
| schedule_add | physical_write_bytes | bytes | 1001979904 | 1001979904 | 1001979904 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 190.023 | 190.023 | 190.023 | 1 |
| schedule_delete | cpu_ms | ms | 2420 | 2420 | 2420 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.827 | 10.827 | 10.827 | 1 |
| schedule_delete | latency p50 | ms | 4.88 | 4.88 | 4.88 | 1 |
| schedule_delete | latency p95 | ms | 8.353 | 8.353 | 8.353 | 1 |
| schedule_delete | latency p99 | ms | 8.984 | 8.984 | 8.984 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1008165264 | 1008165264 | 1008165264 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1010225152 | 1010225152 | 1010225152 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 206.034 | 206.034 | 206.034 | 1 |
| schedules_list | cpu_ms | ms | 190 | 190 | 190 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.531 | 0.531 | 0.531 | 1 |
| schedules_list | latency p50 | ms | 0.397 | 0.397 | 0.397 | 1 |
| schedules_list | latency p95 | ms | 0.431 | 0.431 | 0.431 | 1 |
| schedules_list | latency p99 | ms | 0.45 | 0.45 | 0.45 | 1 |
| schedules_list | logical_write_bytes | bytes | 15166000 | 15166000 | 15166000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2364.364 | 2364.364 | 2364.364 | 1 |
| startup | data_ready max | ms | 1375.813 | 1375.813 | 1375.813 | 1 |
| startup | data_ready p50 | ms | 762.128 | 762.128 | 762.128 | 1 |
| startup | http_ready max | ms | 621.562 | 621.562 | 621.562 | 1 |
| startup | http_ready p50 | ms | 76.383 | 76.383 | 76.383 | 1 |
| whole_run | cgroup_peak | bytes | 268419072 | 268419072 | 268419072 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 290 | 290 | 290 | 1 |
| whole_run | cpu_ms | ms | 73290 | 73290 | 73290 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 210448384 | 210448384 | 210448384 | 1 |
