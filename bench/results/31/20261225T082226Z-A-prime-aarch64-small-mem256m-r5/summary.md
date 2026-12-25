# A-prime (aarch64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T08:22:27+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16848 | 16848 | 16848 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 169877504 | 169877504 | 169877504 | 1 |
| idle | pss | bytes | 115104768 | 115104768 | 115104768 | 1 |
| idle | rss | bytes | 116781056 | 116781056 | 116781056 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.447 | 0.447 | 0.447 | 1 |
| program_by_id | latency p50 | ms | 0.317 | 0.317 | 0.317 | 1 |
| program_by_id | latency p95 | ms | 0.36 | 0.36 | 0.36 | 1 |
| program_by_id | latency p99 | ms | 0.386 | 0.386 | 0.386 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364495 | 1364495 | 1364495 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2905.895 | 2905.895 | 2905.895 | 1 |
| programs_all | cpu_ms | ms | 59500 | 59500 | 59500 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 69.715 | 69.715 | 69.715 | 1 |
| programs_all | latency p50 | ms | 55.723 | 55.723 | 55.723 | 1 |
| programs_all | latency p95 | ms | 65.097 | 65.097 | 65.097 | 1 |
| programs_all | latency p99 | ms | 67.273 | 67.273 | 67.273 | 1 |
| programs_all | logical_write_bytes | bytes | 20531729800 | 20531729800 | 20531729800 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.72 | 17.72 | 17.72 | 1 |
| programs_by_service | cpu_ms | ms | 990 | 990 | 990 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.629 | 1.629 | 1.629 | 1 |
| programs_by_service | latency p50 | ms | 1.231 | 1.231 | 1.231 | 1 |
| programs_by_service | latency p95 | ms | 1.46 | 1.46 | 1.46 | 1 |
| programs_by_service | latency p99 | ms | 1.54 | 1.54 | 1.54 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068411 | 311068411 | 311068411 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 806.411 | 806.411 | 806.411 | 1 |
| record_by_id | cpu_ms | ms | 240 | 240 | 240 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.645 | 0.645 | 0.645 | 1 |
| record_by_id | latency p50 | ms | 0.449 | 0.449 | 0.449 | 1 |
| record_by_id | latency p95 | ms | 0.517 | 0.517 | 0.517 | 1 |
| record_by_id | latency p99 | ms | 0.551 | 0.551 | 0.551 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484040 | 1484040 | 1484040 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2089.212 | 2089.212 | 2089.212 | 1 |
| records_list | cpu_ms | ms | 1780 | 1780 | 1780 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.257 | 2.257 | 2.257 | 1 |
| records_list | latency p50 | ms | 1.959 | 1.959 | 1.959 | 1 |
| records_list | latency p95 | ms | 2.159 | 2.159 | 2.159 | 1 |
| records_list | latency p99 | ms | 2.207 | 2.207 | 2.207 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 495.089 | 495.089 | 495.089 | 1 |
| schedule_add | cpu_ms | ms | 2810 | 2810 | 2810 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.425 | 9.425 | 9.425 | 1 |
| schedule_add | latency p50 | ms | 4.593 | 4.593 | 4.593 | 1 |
| schedule_add | latency p95 | ms | 6.517 | 6.517 | 6.517 | 1 |
| schedule_add | latency p99 | ms | 8.485 | 8.485 | 8.485 | 1 |
| schedule_add | logical_write_bytes | bytes | 1012704458 | 1012704458 | 1012704458 | 1 |
| schedule_add | physical_write_bytes | bytes | 1013166080 | 1013166080 | 1013166080 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 217.039 | 217.039 | 217.039 | 1 |
| schedule_delete | cpu_ms | ms | 2820 | 2820 | 2820 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 9.617 | 9.617 | 9.617 | 1 |
| schedule_delete | latency p50 | ms | 4.146 | 4.146 | 4.146 | 1 |
| schedule_delete | latency p95 | ms | 6.303 | 6.303 | 6.303 | 1 |
| schedule_delete | latency p99 | ms | 8.209 | 8.209 | 8.209 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1019562449 | 1019562449 | 1019562449 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1021644800 | 1021644800 | 1021644800 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 236.487 | 236.487 | 236.487 | 1 |
| schedules_list | cpu_ms | ms | 190 | 190 | 190 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.558 | 0.558 | 0.558 | 1 |
| schedules_list | latency p50 | ms | 0.396 | 0.396 | 0.396 | 1 |
| schedules_list | latency p95 | ms | 0.452 | 0.452 | 0.452 | 1 |
| schedules_list | latency p99 | ms | 0.482 | 0.482 | 0.482 | 1 |
| schedules_list | logical_write_bytes | bytes | 14321000 | 14321000 | 14321000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2353.556 | 2353.556 | 2353.556 | 1 |
| startup | data_ready max | ms | 572.016 | 572.016 | 572.016 | 1 |
| startup | data_ready p50 | ms | 565.16 | 565.16 | 565.16 | 1 |
| startup | http_ready max | ms | 74.919 | 74.919 | 74.919 | 1 |
| startup | http_ready p50 | ms | 71.447 | 71.447 | 71.447 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 75430 | 75430 | 75430 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 228069376 | 228069376 | 228069376 | 1 |
