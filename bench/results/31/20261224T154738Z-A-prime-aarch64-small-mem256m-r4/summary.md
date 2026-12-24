# A-prime (aarch64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:47:39+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15396 | 15396 | 15396 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 167088128 | 167088128 | 167088128 | 1 |
| idle | pss | bytes | 112149504 | 112149504 | 112149504 | 1 |
| idle | rss | bytes | 113827840 | 113827840 | 113827840 | 1 |
| program_by_id | cpu_ms | ms | 80 | 80 | 80 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.374 | 0.374 | 0.374 | 1 |
| program_by_id | latency p50 | ms | 0.277 | 0.277 | 0.277 | 1 |
| program_by_id | latency p95 | ms | 0.311 | 0.311 | 0.311 | 1 |
| program_by_id | latency p99 | ms | 0.327 | 0.327 | 0.327 | 1 |
| program_by_id | logical_write_bytes | bytes | 1385161 | 1385161 | 1385161 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3333.684 | 3333.684 | 3333.684 | 1 |
| programs_all | cpu_ms | ms | 54040 | 54040 | 54040 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 76.976 | 76.976 | 76.976 | 1 |
| programs_all | latency p50 | ms | 51.627 | 51.627 | 51.627 | 1 |
| programs_all | latency p95 | ms | 57.533 | 57.533 | 57.533 | 1 |
| programs_all | latency p99 | ms | 59.433 | 59.433 | 59.433 | 1 |
| programs_all | logical_write_bytes | bytes | 20531731056 | 20531731056 | 20531731056 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.242 | 19.242 | 19.242 | 1 |
| programs_by_service | cpu_ms | ms | 770 | 770 | 770 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.494 | 2.494 | 2.494 | 1 |
| programs_by_service | latency p50 | ms | 0.957 | 0.957 | 0.957 | 1 |
| programs_by_service | latency p95 | ms | 1.18 | 1.18 | 1.18 | 1 |
| programs_by_service | latency p99 | ms | 1.283 | 1.283 | 1.283 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311229683 | 311229683 | 311229683 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 997.482 | 997.482 | 997.482 | 1 |
| record_by_id | cpu_ms | ms | 200 | 200 | 200 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.495 | 0.495 | 0.495 | 1 |
| record_by_id | latency p50 | ms | 0.364 | 0.364 | 0.364 | 1 |
| record_by_id | latency p95 | ms | 0.428 | 0.428 | 0.428 | 1 |
| record_by_id | latency p99 | ms | 0.45 | 0.45 | 0.45 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477503 | 1477503 | 1477503 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2540.336 | 2540.336 | 2540.336 | 1 |
| records_list | cpu_ms | ms | 1660 | 1660 | 1660 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.136 | 2.136 | 2.136 | 1 |
| records_list | latency p50 | ms | 1.81 | 1.81 | 1.81 | 1 |
| records_list | latency p95 | ms | 1.991 | 1.991 | 1.991 | 1 |
| records_list | latency p99 | ms | 2.032 | 2.032 | 2.032 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 534.02 | 534.02 | 534.02 | 1 |
| schedule_add | cpu_ms | ms | 1950 | 1950 | 1950 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.453 | 8.453 | 8.453 | 1 |
| schedule_add | latency p50 | ms | 2.79 | 2.79 | 2.79 | 1 |
| schedule_add | latency p95 | ms | 6.172 | 6.172 | 6.172 | 1 |
| schedule_add | latency p99 | ms | 6.716 | 6.716 | 6.716 | 1 |
| schedule_add | logical_write_bytes | bytes | 1007350330 | 1007350330 | 1007350330 | 1 |
| schedule_add | physical_write_bytes | bytes | 1007853568 | 1007853568 | 1007853568 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 311.418 | 311.418 | 311.418 | 1 |
| schedule_delete | cpu_ms | ms | 1970 | 1970 | 1970 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 8.248 | 8.248 | 8.248 | 1 |
| schedule_delete | latency p50 | ms | 2.753 | 2.753 | 2.753 | 1 |
| schedule_delete | latency p95 | ms | 6.179 | 6.179 | 6.179 | 1 |
| schedule_delete | latency p99 | ms | 6.705 | 6.705 | 6.705 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1013621695 | 1013621695 | 1013621695 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1015717888 | 1015717888 | 1015717888 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 331.899 | 331.899 | 331.899 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.49 | 0.49 | 0.49 | 1 |
| schedules_list | latency p50 | ms | 0.335 | 0.335 | 0.335 | 1 |
| schedules_list | latency p95 | ms | 0.367 | 0.367 | 0.367 | 1 |
| schedules_list | latency p99 | ms | 0.382 | 0.382 | 0.382 | 1 |
| schedules_list | logical_write_bytes | bytes | 12765000 | 12765000 | 12765000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2793.828 | 2793.828 | 2793.828 | 1 |
| startup | data_ready max | ms | 489.63 | 489.63 | 489.63 | 1 |
| startup | data_ready p50 | ms | 484.337 | 484.337 | 484.337 | 1 |
| startup | http_ready max | ms | 58.063 | 58.063 | 58.063 | 1 |
| startup | http_ready p50 | ms | 51.668 | 51.668 | 51.668 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 67170 | 67170 | 67170 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 226414592 | 226414592 | 226414592 | 1 |
