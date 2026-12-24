# B-wal (aarch64-large-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:30:31+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 27348992 | 27348992 | 27348992 | 1 |
| idle | cgroup_current | bytes | 241561600 | 241561600 | 241561600 | 1 |
| idle | pss | bytes | 156648448 | 156648448 | 156648448 | 1 |
| idle | rss | bytes | 158388224 | 158388224 | 158388224 | 1 |
| program_by_id | cpu_ms | ms | 20 | 20 | 20 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.22 | 0.22 | 0.22 | 1 |
| program_by_id | latency p50 | ms | 0.078 | 0.078 | 0.078 | 1 |
| program_by_id | latency p95 | ms | 0.087 | 0.087 | 0.087 | 1 |
| program_by_id | latency p99 | ms | 0.104 | 0.104 | 0.104 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364495 | 1364495 | 1364495 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11777.085 | 11777.085 | 11777.085 | 1 |
| programs_all | cpu_ms | ms | 42350 | 42350 | 42350 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 81.563 | 81.563 | 81.563 | 1 |
| programs_all | latency p50 | ms | 43.94 | 43.94 | 43.94 | 1 |
| programs_all | latency p95 | ms | 45.643 | 45.643 | 45.643 | 1 |
| programs_all | latency p99 | ms | 46.546 | 46.546 | 46.546 | 1 |
| programs_all | logical_write_bytes | bytes | 20531876968 | 20531876968 | 20531876968 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 22.682 | 22.682 | 22.682 | 1 |
| programs_by_service | cpu_ms | ms | 470 | 470 | 470 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.669 | 0.669 | 0.669 | 1 |
| programs_by_service | latency p50 | ms | 0.526 | 0.526 | 0.526 | 1 |
| programs_by_service | latency p95 | ms | 0.571 | 0.571 | 0.571 | 1 |
| programs_by_service | latency p99 | ms | 0.605 | 0.605 | 0.605 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068411 | 311068411 | 311068411 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1873.732 | 1873.732 | 1873.732 | 1 |
| record_by_id | cpu_ms | ms | 80 | 80 | 80 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.716 | 0.716 | 0.716 | 1 |
| record_by_id | latency p50 | ms | 0.248 | 0.248 | 0.248 | 1 |
| record_by_id | latency p95 | ms | 0.34 | 0.34 | 0.34 | 1 |
| record_by_id | latency p99 | ms | 0.377 | 0.377 | 0.377 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474304 | 1474304 | 1474304 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4011.733 | 4011.733 | 4011.733 | 1 |
| records_list | cpu_ms | ms | 101030 | 101030 | 101030 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 227.929 | 227.929 | 227.929 | 1 |
| records_list | latency p50 | ms | 108.223 | 108.223 | 108.223 | 1 |
| records_list | latency p95 | ms | 122.17 | 122.17 | 122.17 | 1 |
| records_list | latency p99 | ms | 129.5 | 129.5 | 129.5 | 1 |
| records_list | logical_write_bytes | bytes | 12743643008 | 12743643008 | 12743643008 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 9.249 | 9.249 | 9.249 | 1 |
| schedule_add | cpu_ms | ms | 200 | 200 | 200 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 28.86 | 28.86 | 28.86 | 1 |
| schedule_add | latency p50 | ms | 0.368 | 0.368 | 0.368 | 1 |
| schedule_add | latency p95 | ms | 0.592 | 0.592 | 0.592 | 1 |
| schedule_add | latency p99 | ms | 1.141 | 1.141 | 1.141 | 1 |
| schedule_add | logical_write_bytes | bytes | 52011212 | 52011212 | 52011212 | 1 |
| schedule_add | physical_write_bytes | bytes | 63090688 | 63090688 | 63090688 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 2230.928 | 2230.928 | 2230.928 | 1 |
| schedule_delete | cpu_ms | ms | 190 | 190 | 190 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 2.041 | 2.041 | 2.041 | 1 |
| schedule_delete | latency p50 | ms | 0.298 | 0.298 | 0.298 | 1 |
| schedule_delete | latency p95 | ms | 0.454 | 0.454 | 0.454 | 1 |
| schedule_delete | latency p99 | ms | 0.64 | 0.64 | 0.64 | 1 |
| schedule_delete | logical_write_bytes | bytes | 40645500 | 40645500 | 40645500 | 1 |
| schedule_delete | physical_write_bytes | bytes | 53886976 | 53886976 | 53886976 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 2854.993 | 2854.993 | 2854.993 | 1 |
| schedules_list | cpu_ms | ms | 2430 | 2430 | 2430 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 3.218 | 3.218 | 3.218 | 1 |
| schedules_list | latency p50 | ms | 2.57 | 2.57 | 2.57 | 1 |
| schedules_list | latency p95 | ms | 2.637 | 2.637 | 2.637 | 1 |
| schedules_list | latency p99 | ms | 2.691 | 2.691 | 2.691 | 1 |
| schedules_list | logical_write_bytes | bytes | 1287996000 | 1287996000 | 1287996000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 385.953 | 385.953 | 385.953 | 1 |
| startup | data_ready max | ms | 604.962 | 604.962 | 604.962 | 1 |
| startup | data_ready p50 | ms | 518.473 | 518.473 | 518.473 | 1 |
| startup | http_ready max | ms | 93.467 | 93.467 | 93.467 | 1 |
| startup | http_ready p50 | ms | 45.675 | 45.675 | 45.675 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 150 | 150 | 150 | 1 |
| whole_run | cpu_ms | ms | 162030 | 162030 | 162030 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 266883072 | 266883072 | 266883072 | 1 |
