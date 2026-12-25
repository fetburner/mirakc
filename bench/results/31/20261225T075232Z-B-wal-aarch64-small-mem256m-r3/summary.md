# B-wal (aarch64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:52:33+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2936832 | 2936832 | 2936832 | 1 |
| idle | cgroup_current | bytes | 169881600 | 169881600 | 169881600 | 1 |
| idle | pss | bytes | 114947072 | 114947072 | 114947072 | 1 |
| idle | rss | bytes | 116686848 | 116686848 | 116686848 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.429 | 0.429 | 0.429 | 1 |
| program_by_id | latency p50 | ms | 0.279 | 0.279 | 0.279 | 1 |
| program_by_id | latency p95 | ms | 0.31 | 0.31 | 0.31 | 1 |
| program_by_id | latency p99 | ms | 0.327 | 0.327 | 0.327 | 1 |
| program_by_id | logical_write_bytes | bytes | 1368063 | 1368063 | 1368063 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3299.348 | 3299.348 | 3299.348 | 1 |
| programs_all | cpu_ms | ms | 60330 | 60330 | 60330 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 81.327 | 81.327 | 81.327 | 1 |
| programs_all | latency p50 | ms | 56.886 | 56.886 | 56.886 | 1 |
| programs_all | latency p95 | ms | 65.361 | 65.361 | 65.361 | 1 |
| programs_all | latency p99 | ms | 70.658 | 70.658 | 70.658 | 1 |
| programs_all | logical_write_bytes | bytes | 20531733672 | 20531733672 | 20531733672 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.383 | 17.383 | 17.383 | 1 |
| programs_by_service | cpu_ms | ms | 840 | 840 | 840 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.542 | 2.542 | 2.542 | 1 |
| programs_by_service | latency p50 | ms | 1.032 | 1.032 | 1.032 | 1 |
| programs_by_service | latency p95 | ms | 1.15 | 1.15 | 1.15 | 1 |
| programs_by_service | latency p99 | ms | 1.193 | 1.193 | 1.193 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310951752 | 310951752 | 310951752 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 937.486 | 937.486 | 937.486 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.594 | 0.594 | 0.594 | 1 |
| record_by_id | latency p50 | ms | 0.389 | 0.389 | 0.389 | 1 |
| record_by_id | latency p95 | ms | 0.479 | 0.479 | 0.479 | 1 |
| record_by_id | latency p99 | ms | 0.517 | 0.517 | 0.517 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483612 | 1483612 | 1483612 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2349.278 | 2349.278 | 2349.278 | 1 |
| records_list | cpu_ms | ms | 1210 | 1210 | 1210 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.638 | 1.638 | 1.638 | 1 |
| records_list | latency p50 | ms | 1.462 | 1.462 | 1.462 | 1 |
| records_list | latency p95 | ms | 1.517 | 1.517 | 1.517 | 1 |
| records_list | latency p99 | ms | 1.544 | 1.544 | 1.544 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 683.57 | 683.57 | 683.57 | 1 |
| schedule_add | cpu_ms | ms | 580 | 580 | 580 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 25.561 | 25.561 | 25.561 | 1 |
| schedule_add | latency p50 | ms | 0.979 | 0.979 | 0.979 | 1 |
| schedule_add | latency p95 | ms | 3.765 | 3.765 | 3.765 | 1 |
| schedule_add | latency p99 | ms | 13.559 | 13.559 | 13.559 | 1 |
| schedule_add | logical_write_bytes | bytes | 47110081 | 47110081 | 47110081 | 1 |
| schedule_add | physical_write_bytes | bytes | 49647616 | 49647616 | 49647616 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 649.721 | 649.721 | 649.721 | 1 |
| schedule_delete | cpu_ms | ms | 510 | 510 | 510 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.361 | 5.361 | 5.361 | 1 |
| schedule_delete | latency p50 | ms | 0.859 | 0.859 | 0.859 | 1 |
| schedule_delete | latency p95 | ms | 1.075 | 1.075 | 1.075 | 1 |
| schedule_delete | latency p99 | ms | 1.588 | 1.588 | 1.588 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39637876 | 39637876 | 39637876 | 1 |
| schedule_delete | physical_write_bytes | bytes | 43958272 | 43958272 | 43958272 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1073.018 | 1073.018 | 1073.018 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.577 | 0.577 | 0.577 | 1 |
| schedules_list | latency p50 | ms | 0.351 | 0.351 | 0.351 | 1 |
| schedules_list | latency p95 | ms | 0.385 | 0.385 | 0.385 | 1 |
| schedules_list | latency p99 | ms | 0.404 | 0.404 | 0.404 | 1 |
| schedules_list | logical_write_bytes | bytes | 13283000 | 13283000 | 13283000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2661.133 | 2661.133 | 2661.133 | 1 |
| startup | data_ready max | ms | 1320.528 | 1320.528 | 1320.528 | 1 |
| startup | data_ready p50 | ms | 867.52 | 867.52 | 867.52 | 1 |
| startup | http_ready max | ms | 505.889 | 505.889 | 505.889 | 1 |
| startup | http_ready p50 | ms | 114.3 | 114.3 | 114.3 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 280 | 280 | 280 | 1 |
| whole_run | cpu_ms | ms | 70990 | 70990 | 70990 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 221806592 | 221806592 | 221806592 | 1 |
