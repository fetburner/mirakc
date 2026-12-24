# B-wal (x86_64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:13:47+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2899968 | 2899968 | 2899968 | 1 |
| idle | cgroup_current | bytes | 172843008 | 172843008 | 172843008 | 1 |
| idle | pss | bytes | 117279744 | 117279744 | 117279744 | 1 |
| idle | rss | bytes | 119709696 | 119709696 | 119709696 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.701 | 0.701 | 0.701 | 1 |
| program_by_id | latency p50 | ms | 0.26 | 0.26 | 0.26 | 1 |
| program_by_id | latency p95 | ms | 0.331 | 0.331 | 0.331 | 1 |
| program_by_id | latency p99 | ms | 0.425 | 0.425 | 0.425 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387667 | 1387667 | 1387667 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3397.85 | 3397.85 | 3397.85 | 1 |
| programs_all | cpu_ms | ms | 71800 | 71800 | 71800 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 96.442 | 96.442 | 96.442 | 1 |
| programs_all | latency p50 | ms | 67.566 | 67.566 | 67.566 | 1 |
| programs_all | latency p95 | ms | 84.056 | 84.056 | 84.056 | 1 |
| programs_all | latency p99 | ms | 87.738 | 87.738 | 87.738 | 1 |
| programs_all | logical_write_bytes | bytes | 20531847112 | 20531847112 | 20531847112 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 13.947 | 13.947 | 13.947 | 1 |
| programs_by_service | cpu_ms | ms | 910 | 910 | 910 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.599 | 2.599 | 2.599 | 1 |
| programs_by_service | latency p50 | ms | 1.097 | 1.097 | 1.097 | 1 |
| programs_by_service | latency p95 | ms | 1.282 | 1.282 | 1.282 | 1 |
| programs_by_service | latency p99 | ms | 1.378 | 1.378 | 1.378 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311004065 | 311004065 | 311004065 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 881.14 | 881.14 | 881.14 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 4.901 | 4.901 | 4.901 | 1 |
| record_by_id | latency p50 | ms | 0.372 | 0.372 | 0.372 | 1 |
| record_by_id | latency p95 | ms | 0.435 | 0.435 | 0.435 | 1 |
| record_by_id | latency p99 | ms | 0.54 | 0.54 | 0.54 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477101 | 1477101 | 1477101 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2433.486 | 2433.486 | 2433.486 | 1 |
| records_list | cpu_ms | ms | 1450 | 1450 | 1450 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 4.07 | 4.07 | 4.07 | 1 |
| records_list | latency p50 | ms | 1.624 | 1.624 | 1.624 | 1 |
| records_list | latency p95 | ms | 1.767 | 1.767 | 1.767 | 1 |
| records_list | latency p99 | ms | 1.869 | 1.869 | 1.869 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 601.67 | 601.67 | 601.67 | 1 |
| schedule_add | cpu_ms | ms | 470 | 470 | 470 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 4.899 | 4.899 | 4.899 | 1 |
| schedule_add | latency p50 | ms | 0.799 | 0.799 | 0.799 | 1 |
| schedule_add | latency p95 | ms | 0.997 | 0.997 | 0.997 | 1 |
| schedule_add | latency p99 | ms | 2.396 | 2.396 | 2.396 | 1 |
| schedule_add | logical_write_bytes | bytes | 46773853 | 46773853 | 46773853 | 1 |
| schedule_add | physical_write_bytes | bytes | 49319936 | 49319936 | 49319936 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1166.889 | 1166.889 | 1166.889 | 1 |
| schedule_delete | cpu_ms | ms | 410 | 410 | 410 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 3.146 | 3.146 | 3.146 | 1 |
| schedule_delete | latency p50 | ms | 0.697 | 0.697 | 0.697 | 1 |
| schedule_delete | latency p95 | ms | 0.853 | 0.853 | 0.853 | 1 |
| schedule_delete | latency p99 | ms | 2.064 | 2.064 | 2.064 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39736892 | 39736892 | 39736892 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44044288 | 44044288 | 44044288 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1356.958 | 1356.958 | 1356.958 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 1.42 | 1.42 | 1.42 | 1 |
| schedules_list | latency p50 | ms | 0.305 | 0.305 | 0.305 | 1 |
| schedules_list | latency p95 | ms | 0.374 | 0.374 | 0.374 | 1 |
| schedules_list | latency p99 | ms | 0.447 | 0.447 | 0.447 | 1 |
| schedules_list | logical_write_bytes | bytes | 13955000 | 13955000 | 13955000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2952.662 | 2952.662 | 2952.662 | 1 |
| startup | data_ready max | ms | 679.873 | 679.873 | 679.873 | 1 |
| startup | data_ready p50 | ms | 666.675 | 666.675 | 666.675 | 1 |
| startup | http_ready max | ms | 76.671 | 76.671 | 76.671 | 1 |
| startup | http_ready p50 | ms | 69.924 | 69.924 | 69.924 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 320 | 320 | 320 | 1 |
| whole_run | cpu_ms | ms | 83960 | 83960 | 83960 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 212914176 | 212914176 | 212914176 | 1 |
