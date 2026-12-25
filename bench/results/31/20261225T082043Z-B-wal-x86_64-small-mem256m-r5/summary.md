# B-wal (x86_64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:20:43+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2969600 | 2969600 | 2969600 | 1 |
| idle | cgroup_current | bytes | 169725952 | 169725952 | 169725952 | 1 |
| idle | pss | bytes | 114229248 | 114229248 | 114229248 | 1 |
| idle | rss | bytes | 116723712 | 116723712 | 116723712 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.476 | 0.476 | 0.476 | 1 |
| program_by_id | latency p50 | ms | 0.14 | 0.14 | 0.14 | 1 |
| program_by_id | latency p95 | ms | 0.232 | 0.232 | 0.232 | 1 |
| program_by_id | latency p99 | ms | 0.26 | 0.26 | 0.26 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364495 | 1364495 | 1364495 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 5828.462 | 5828.462 | 5828.462 | 1 |
| programs_all | cpu_ms | ms | 64530 | 64530 | 64530 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 82.586 | 82.586 | 82.586 | 1 |
| programs_all | latency p50 | ms | 60.914 | 60.914 | 60.914 | 1 |
| programs_all | latency p95 | ms | 75.447 | 75.447 | 75.447 | 1 |
| programs_all | latency p99 | ms | 78.658 | 78.658 | 78.658 | 1 |
| programs_all | logical_write_bytes | bytes | 20531857464 | 20531857464 | 20531857464 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.314 | 15.314 | 15.314 | 1 |
| programs_by_service | cpu_ms | ms | 790 | 790 | 790 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.858 | 2.858 | 2.858 | 1 |
| programs_by_service | latency p50 | ms | 0.93 | 0.93 | 0.93 | 1 |
| programs_by_service | latency p95 | ms | 1.104 | 1.104 | 1.104 | 1 |
| programs_by_service | latency p99 | ms | 1.162 | 1.162 | 1.162 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068411 | 311068411 | 311068411 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1031.75 | 1031.75 | 1031.75 | 1 |
| record_by_id | cpu_ms | ms | 150 | 150 | 150 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.47 | 0.47 | 0.47 | 1 |
| record_by_id | latency p50 | ms | 0.284 | 0.284 | 0.284 | 1 |
| record_by_id | latency p95 | ms | 0.328 | 0.328 | 0.328 | 1 |
| record_by_id | latency p99 | ms | 0.355 | 0.355 | 0.355 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484048 | 1484048 | 1484048 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3360.467 | 3360.467 | 3360.467 | 1 |
| records_list | cpu_ms | ms | 1050 | 1050 | 1050 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.618 | 1.618 | 1.618 | 1 |
| records_list | latency p50 | ms | 1.221 | 1.221 | 1.221 | 1 |
| records_list | latency p95 | ms | 1.334 | 1.334 | 1.334 | 1 |
| records_list | latency p99 | ms | 1.365 | 1.365 | 1.365 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 794.143 | 794.143 | 794.143 | 1 |
| schedule_add | cpu_ms | ms | 480 | 480 | 480 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 6.351 | 6.351 | 6.351 | 1 |
| schedule_add | latency p50 | ms | 0.977 | 0.977 | 0.977 | 1 |
| schedule_add | latency p95 | ms | 1.114 | 1.114 | 1.114 | 1 |
| schedule_add | latency p99 | ms | 1.41 | 1.41 | 1.41 | 1 |
| schedule_add | logical_write_bytes | bytes | 46700230 | 46700230 | 46700230 | 1 |
| schedule_add | physical_write_bytes | bytes | 49401856 | 49401856 | 49401856 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 959.502 | 959.502 | 959.502 | 1 |
| schedule_delete | cpu_ms | ms | 430 | 430 | 430 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 6.201 | 6.201 | 6.201 | 1 |
| schedule_delete | latency p50 | ms | 0.874 | 0.874 | 0.874 | 1 |
| schedule_delete | latency p95 | ms | 1.007 | 1.007 | 1.007 | 1 |
| schedule_delete | latency p99 | ms | 1.248 | 1.248 | 1.248 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39514092 | 39514092 | 39514092 | 1 |
| schedule_delete | physical_write_bytes | bytes | 43909120 | 43909120 | 43909120 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1095.073 | 1095.073 | 1095.073 | 1 |
| schedules_list | cpu_ms | ms | 130 | 130 | 130 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.413 | 0.413 | 0.413 | 1 |
| schedules_list | latency p50 | ms | 0.27 | 0.27 | 0.27 | 1 |
| schedules_list | latency p95 | ms | 0.306 | 0.306 | 0.306 | 1 |
| schedules_list | latency p99 | ms | 0.32 | 0.32 | 0.32 | 1 |
| schedules_list | logical_write_bytes | bytes | 15399000 | 15399000 | 15399000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3517.304 | 3517.304 | 3517.304 | 1 |
| startup | data_ready max | ms | 1584.428 | 1584.428 | 1584.428 | 1 |
| startup | data_ready p50 | ms | 1429.57 | 1429.57 | 1429.57 | 1 |
| startup | http_ready max | ms | 901.857 | 901.857 | 901.857 | 1 |
| startup | http_ready p50 | ms | 612.781 | 612.781 | 612.781 | 1 |
| whole_run | cgroup_peak | bytes | 259817472 | 259817472 | 259817472 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 75090 | 75090 | 75090 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 201371648 | 201371648 | 201371648 | 1 |
