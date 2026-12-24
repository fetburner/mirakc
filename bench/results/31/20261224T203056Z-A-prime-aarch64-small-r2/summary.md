# A-prime (aarch64-small-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:30:56+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15100 | 15100 | 15100 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 169816064 | 169816064 | 169816064 | 1 |
| idle | pss | bytes | 114813952 | 114813952 | 114813952 | 1 |
| idle | rss | bytes | 116490240 | 116490240 | 116490240 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.445 | 0.445 | 0.445 | 1 |
| program_by_id | latency p50 | ms | 0.308 | 0.308 | 0.308 | 1 |
| program_by_id | latency p95 | ms | 0.34 | 0.34 | 0.34 | 1 |
| program_by_id | latency p99 | ms | 0.353 | 0.353 | 0.353 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393408 | 1393408 | 1393408 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3005.302 | 3005.302 | 3005.302 | 1 |
| programs_all | cpu_ms | ms | 58430 | 58430 | 58430 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 74.545 | 74.545 | 74.545 | 1 |
| programs_all | latency p50 | ms | 55.491 | 55.491 | 55.491 | 1 |
| programs_all | latency p95 | ms | 65.217 | 65.217 | 65.217 | 1 |
| programs_all | latency p99 | ms | 67.681 | 67.681 | 67.681 | 1 |
| programs_all | logical_write_bytes | bytes | 20531745736 | 20531745736 | 20531745736 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.795 | 17.795 | 17.795 | 1 |
| programs_by_service | cpu_ms | ms | 840 | 840 | 840 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.295 | 1.295 | 1.295 | 1 |
| programs_by_service | latency p50 | ms | 1.041 | 1.041 | 1.041 | 1 |
| programs_by_service | latency p95 | ms | 1.171 | 1.171 | 1.171 | 1 |
| programs_by_service | latency p99 | ms | 1.23 | 1.23 | 1.23 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310853652 | 310853652 | 310853652 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 927.535 | 927.535 | 927.535 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.618 | 0.618 | 0.618 | 1 |
| record_by_id | latency p50 | ms | 0.416 | 0.416 | 0.416 | 1 |
| record_by_id | latency p95 | ms | 0.456 | 0.456 | 0.456 | 1 |
| record_by_id | latency p99 | ms | 0.496 | 0.496 | 0.496 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480458 | 1480458 | 1480458 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2253.106 | 2253.106 | 2253.106 | 1 |
| records_list | cpu_ms | ms | 1760 | 1760 | 1760 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.276 | 2.276 | 2.276 | 1 |
| records_list | latency p50 | ms | 1.985 | 1.985 | 1.985 | 1 |
| records_list | latency p95 | ms | 2.052 | 2.052 | 2.052 | 1 |
| records_list | latency p99 | ms | 2.083 | 2.083 | 2.083 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 497.615 | 497.615 | 497.615 | 1 |
| schedule_add | cpu_ms | ms | 2510 | 2510 | 2510 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.945 | 9.945 | 9.945 | 1 |
| schedule_add | latency p50 | ms | 5.059 | 5.059 | 5.059 | 1 |
| schedule_add | latency p95 | ms | 8.431 | 8.431 | 8.431 | 1 |
| schedule_add | latency p99 | ms | 9.374 | 9.374 | 9.374 | 1 |
| schedule_add | logical_write_bytes | bytes | 996721867 | 996721867 | 996721867 | 1 |
| schedule_add | physical_write_bytes | bytes | 997265408 | 997265408 | 997265408 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 189.264 | 189.264 | 189.264 | 1 |
| schedule_delete | cpu_ms | ms | 2530 | 2530 | 2530 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 9.728 | 9.728 | 9.728 | 1 |
| schedule_delete | latency p50 | ms | 4.905 | 4.905 | 4.905 | 1 |
| schedule_delete | latency p95 | ms | 8.465 | 8.465 | 8.465 | 1 |
| schedule_delete | latency p99 | ms | 9.071 | 9.071 | 9.071 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1003171051 | 1003171051 | 1003171051 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1005305856 | 1005305856 | 1005305856 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 206.846 | 206.846 | 206.846 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.461 | 0.461 | 0.461 | 1 |
| schedules_list | latency p50 | ms | 0.345 | 0.345 | 0.345 | 1 |
| schedules_list | latency p95 | ms | 0.378 | 0.378 | 0.378 | 1 |
| schedules_list | latency p99 | ms | 0.395 | 0.395 | 0.395 | 1 |
| schedules_list | logical_write_bytes | bytes | 12426000 | 12426000 | 12426000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2708.666 | 2708.666 | 2708.666 | 1 |
| startup | data_ready max | ms | 1115.574 | 1115.574 | 1115.574 | 1 |
| startup | data_ready p50 | ms | 658.749 | 658.749 | 658.749 | 1 |
| startup | http_ready max | ms | 292.538 | 292.538 | 292.538 | 1 |
| startup | http_ready p50 | ms | 64.912 | 64.912 | 64.912 | 1 |
| whole_run | cgroup_peak | bytes | 286969856 | 286969856 | 286969856 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 280 | 280 | 280 | 1 |
| whole_run | cpu_ms | ms | 73320 | 73320 | 73320 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 228884480 | 228884480 | 228884480 | 1 |
