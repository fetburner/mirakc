# A-prime (x86_64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:14:17+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16650 | 16650 | 16650 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 167591936 | 167591936 | 167591936 | 1 |
| idle | pss | bytes | 112498688 | 112498688 | 112498688 | 1 |
| idle | rss | bytes | 114823168 | 114823168 | 114823168 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.757 | 0.757 | 0.757 | 1 |
| program_by_id | latency p50 | ms | 0.253 | 0.253 | 0.253 | 1 |
| program_by_id | latency p95 | ms | 0.321 | 0.321 | 0.321 | 1 |
| program_by_id | latency p99 | ms | 0.371 | 0.371 | 0.371 | 1 |
| program_by_id | logical_write_bytes | bytes | 1386649 | 1386649 | 1386649 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3500.041 | 3500.041 | 3500.041 | 1 |
| programs_all | cpu_ms | ms | 65810 | 65810 | 65810 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 88.992 | 88.992 | 88.992 | 1 |
| programs_all | latency p50 | ms | 64.377 | 64.377 | 64.377 | 1 |
| programs_all | latency p95 | ms | 75.246 | 75.246 | 75.246 | 1 |
| programs_all | latency p99 | ms | 78.606 | 78.606 | 78.606 | 1 |
| programs_all | logical_write_bytes | bytes | 20531867336 | 20531867336 | 20531867336 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.072 | 15.072 | 15.072 | 1 |
| programs_by_service | cpu_ms | ms | 820 | 820 | 820 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.525 | 1.525 | 1.525 | 1 |
| programs_by_service | latency p50 | ms | 1.012 | 1.012 | 1.012 | 1 |
| programs_by_service | latency p95 | ms | 1.137 | 1.137 | 1.137 | 1 |
| programs_by_service | latency p99 | ms | 1.19 | 1.19 | 1.19 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310958874 | 310958874 | 310958874 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 959.338 | 959.338 | 959.338 | 1 |
| record_by_id | cpu_ms | ms | 190 | 190 | 190 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.641 | 0.641 | 0.641 | 1 |
| record_by_id | latency p50 | ms | 0.344 | 0.344 | 0.344 | 1 |
| record_by_id | latency p95 | ms | 0.398 | 0.398 | 0.398 | 1 |
| record_by_id | latency p99 | ms | 0.41 | 0.41 | 0.41 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477189 | 1477189 | 1477189 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2695.522 | 2695.522 | 2695.522 | 1 |
| records_list | cpu_ms | ms | 2380 | 2380 | 2380 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 4.809 | 4.809 | 4.809 | 1 |
| records_list | latency p50 | ms | 2.546 | 2.546 | 2.546 | 1 |
| records_list | latency p95 | ms | 2.618 | 2.618 | 2.618 | 1 |
| records_list | latency p99 | ms | 2.801 | 2.801 | 2.801 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 387.715 | 387.715 | 387.715 | 1 |
| schedule_add | cpu_ms | ms | 1840 | 1840 | 1840 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.392 | 8.392 | 8.392 | 1 |
| schedule_add | latency p50 | ms | 2.627 | 2.627 | 2.627 | 1 |
| schedule_add | latency p95 | ms | 4.086 | 4.086 | 4.086 | 1 |
| schedule_add | latency p99 | ms | 5.648 | 5.648 | 5.648 | 1 |
| schedule_add | logical_write_bytes | bytes | 1003291947 | 1003291947 | 1003291947 | 1 |
| schedule_add | physical_write_bytes | bytes | 1003732992 | 1003732992 | 1003732992 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 364.215 | 364.215 | 364.215 | 1 |
| schedule_delete | cpu_ms | ms | 1870 | 1870 | 1870 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.489 | 10.489 | 10.489 | 1 |
| schedule_delete | latency p50 | ms | 2.536 | 2.536 | 2.536 | 1 |
| schedule_delete | latency p95 | ms | 3.897 | 3.897 | 3.897 | 1 |
| schedule_delete | latency p99 | ms | 5.763 | 5.763 | 5.763 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1009557132 | 1009557132 | 1009557132 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1011613696 | 1011613696 | 1011613696 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 384.837 | 384.837 | 384.837 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.594 | 0.594 | 0.594 | 1 |
| schedules_list | latency p50 | ms | 0.315 | 0.315 | 0.315 | 1 |
| schedules_list | latency p95 | ms | 0.369 | 0.369 | 0.369 | 1 |
| schedules_list | latency p99 | ms | 0.384 | 0.384 | 0.384 | 1 |
| schedules_list | logical_write_bytes | bytes | 14034000 | 14034000 | 14034000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2950.033 | 2950.033 | 2950.033 | 1 |
| startup | data_ready max | ms | 687.478 | 687.478 | 687.478 | 1 |
| startup | data_ready p50 | ms | 668.804 | 668.804 | 668.804 | 1 |
| startup | http_ready max | ms | 62.274 | 62.274 | 62.274 | 1 |
| startup | http_ready p50 | ms | 58.005 | 58.005 | 58.005 | 1 |
| whole_run | cgroup_peak | bytes | 258936832 | 258936832 | 258936832 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 80940 | 80940 | 80940 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 200515584 | 200515584 | 200515584 | 1 |
