# A-prime (x86_64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T08:14:32+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17953 | 17953 | 17953 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 173817856 | 173817856 | 173817856 | 1 |
| idle | pss | bytes | 118239232 | 118239232 | 118239232 | 1 |
| idle | rss | bytes | 120770560 | 120770560 | 120770560 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.273 | 0.273 | 0.273 | 1 |
| program_by_id | latency p50 | ms | 0.222 | 0.222 | 0.222 | 1 |
| program_by_id | latency p95 | ms | 0.246 | 0.246 | 0.246 | 1 |
| program_by_id | latency p99 | ms | 0.255 | 0.255 | 0.255 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364495 | 1364495 | 1364495 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 4370.723 | 4370.723 | 4370.723 | 1 |
| programs_all | cpu_ms | ms | 54880 | 54880 | 54880 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 85.092 | 85.092 | 85.092 | 1 |
| programs_all | latency p50 | ms | 51.235 | 51.235 | 51.235 | 1 |
| programs_all | latency p95 | ms | 63.509 | 63.509 | 63.509 | 1 |
| programs_all | latency p99 | ms | 66.461 | 66.461 | 66.461 | 1 |
| programs_all | logical_write_bytes | bytes | 20531827944 | 20531827944 | 20531827944 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.379 | 18.379 | 18.379 | 1 |
| programs_by_service | cpu_ms | ms | 670 | 670 | 670 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.034 | 1.034 | 1.034 | 1 |
| programs_by_service | latency p50 | ms | 0.806 | 0.806 | 0.806 | 1 |
| programs_by_service | latency p95 | ms | 0.936 | 0.936 | 0.936 | 1 |
| programs_by_service | latency p99 | ms | 0.98 | 0.98 | 0.98 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068411 | 311068411 | 311068411 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1212.12 | 1212.12 | 1212.12 | 1 |
| record_by_id | cpu_ms | ms | 140 | 140 | 140 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.323 | 0.323 | 0.323 | 1 |
| record_by_id | latency p50 | ms | 0.266 | 0.266 | 0.266 | 1 |
| record_by_id | latency p95 | ms | 0.3 | 0.3 | 0.3 | 1 |
| record_by_id | latency p99 | ms | 0.309 | 0.309 | 0.309 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484048 | 1484048 | 1484048 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3542.19 | 3542.19 | 3542.19 | 1 |
| records_list | cpu_ms | ms | 1970 | 1970 | 1970 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.546 | 2.546 | 2.546 | 1 |
| records_list | latency p50 | ms | 2.097 | 2.097 | 2.097 | 1 |
| records_list | latency p95 | ms | 2.137 | 2.137 | 2.137 | 1 |
| records_list | latency p99 | ms | 2.184 | 2.184 | 2.184 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 472.062 | 472.062 | 472.062 | 1 |
| schedule_add | cpu_ms | ms | 1460 | 1460 | 1460 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 28.213 | 28.213 | 28.213 | 1 |
| schedule_add | latency p50 | ms | 2.654 | 2.654 | 2.654 | 1 |
| schedule_add | latency p95 | ms | 9.617 | 9.617 | 9.617 | 1 |
| schedule_add | latency p99 | ms | 9.908 | 9.908 | 9.908 | 1 |
| schedule_add | logical_write_bytes | bytes | 1003452025 | 1003452025 | 1003452025 | 1 |
| schedule_add | physical_write_bytes | bytes | 1003945984 | 1003945984 | 1003945984 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 256.198 | 256.198 | 256.198 | 1 |
| schedule_delete | cpu_ms | ms | 1490 | 1490 | 1490 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 409.536 | 409.536 | 409.536 | 1 |
| schedule_delete | latency p50 | ms | 2.431 | 2.431 | 2.431 | 1 |
| schedule_delete | latency p95 | ms | 9.688 | 9.688 | 9.688 | 1 |
| schedule_delete | latency p99 | ms | 58.4 | 58.4 | 58.4 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1010360233 | 1010360233 | 1010360233 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1012445184 | 1012445184 | 1012445184 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 171.445 | 171.445 | 171.445 | 1 |
| schedules_list | cpu_ms | ms | 130 | 130 | 130 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.325 | 0.325 | 0.325 | 1 |
| schedules_list | latency p50 | ms | 0.264 | 0.264 | 0.264 | 1 |
| schedules_list | latency p95 | ms | 0.288 | 0.288 | 0.288 | 1 |
| schedules_list | latency p99 | ms | 0.299 | 0.299 | 0.299 | 1 |
| schedules_list | logical_write_bytes | bytes | 15399000 | 15399000 | 15399000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3696.298 | 3696.298 | 3696.298 | 1 |
| startup | data_ready max | ms | 1061.749 | 1061.749 | 1061.749 | 1 |
| startup | data_ready p50 | ms | 630.335 | 630.335 | 630.335 | 1 |
| startup | http_ready max | ms | 120.843 | 120.843 | 120.843 | 1 |
| startup | http_ready p50 | ms | 63.288 | 63.288 | 63.288 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 67350 | 67350 | 67350 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 231997440 | 231997440 | 231997440 | 1 |
