# A-prime (aarch64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:34:14+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 13860 | 13860 | 13860 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 168120320 | 168120320 | 168120320 | 1 |
| idle | pss | bytes | 113167360 | 113167360 | 113167360 | 1 |
| idle | rss | bytes | 114843648 | 114843648 | 114843648 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.422 | 0.422 | 0.422 | 1 |
| program_by_id | latency p50 | ms | 0.288 | 0.288 | 0.288 | 1 |
| program_by_id | latency p95 | ms | 0.325 | 0.325 | 0.325 | 1 |
| program_by_id | latency p99 | ms | 0.343 | 0.343 | 0.343 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373218 | 1373218 | 1373218 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3232.156 | 3232.156 | 3232.156 | 1 |
| programs_all | cpu_ms | ms | 55290 | 55290 | 55290 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 63.101 | 63.101 | 63.101 | 1 |
| programs_all | latency p50 | ms | 53.073 | 53.073 | 53.073 | 1 |
| programs_all | latency p95 | ms | 57.475 | 57.475 | 57.475 | 1 |
| programs_all | latency p99 | ms | 59.549 | 59.549 | 59.549 | 1 |
| programs_all | logical_write_bytes | bytes | 20531733400 | 20531733400 | 20531733400 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.764 | 18.764 | 18.764 | 1 |
| programs_by_service | cpu_ms | ms | 830 | 830 | 830 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.351 | 1.351 | 1.351 | 1 |
| programs_by_service | latency p50 | ms | 1.034 | 1.034 | 1.034 | 1 |
| programs_by_service | latency p95 | ms | 1.164 | 1.164 | 1.164 | 1 |
| programs_by_service | latency p99 | ms | 1.236 | 1.236 | 1.236 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310922568 | 310922568 | 310922568 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 933.829 | 933.829 | 933.829 | 1 |
| record_by_id | cpu_ms | ms | 190 | 190 | 190 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.527 | 0.527 | 0.527 | 1 |
| record_by_id | latency p50 | ms | 0.373 | 0.373 | 0.373 | 1 |
| record_by_id | latency p95 | ms | 0.41 | 0.41 | 0.41 | 1 |
| record_by_id | latency p99 | ms | 0.468 | 0.468 | 0.468 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484570 | 1484570 | 1484570 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2499.44 | 2499.44 | 2499.44 | 1 |
| records_list | cpu_ms | ms | 1660 | 1660 | 1660 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.143 | 2.143 | 2.143 | 1 |
| records_list | latency p50 | ms | 1.833 | 1.833 | 1.833 | 1 |
| records_list | latency p95 | ms | 1.99 | 1.99 | 1.99 | 1 |
| records_list | latency p99 | ms | 2.019 | 2.019 | 2.019 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 529.855 | 529.855 | 529.855 | 1 |
| schedule_add | cpu_ms | ms | 2020 | 2020 | 2020 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.648 | 9.648 | 9.648 | 1 |
| schedule_add | latency p50 | ms | 2.887 | 2.887 | 2.887 | 1 |
| schedule_add | latency p95 | ms | 6.102 | 6.102 | 6.102 | 1 |
| schedule_add | latency p99 | ms | 6.456 | 6.456 | 6.456 | 1 |
| schedule_add | logical_write_bytes | bytes | 1022979320 | 1022979320 | 1022979320 | 1 |
| schedule_add | physical_write_bytes | bytes | 1023430656 | 1023430656 | 1023430656 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 310.284 | 310.284 | 310.284 | 1 |
| schedule_delete | cpu_ms | ms | 2060 | 2060 | 2060 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 9.532 | 9.532 | 9.532 | 1 |
| schedule_delete | latency p50 | ms | 2.677 | 2.677 | 2.677 | 1 |
| schedule_delete | latency p95 | ms | 6.07 | 6.07 | 6.07 | 1 |
| schedule_delete | latency p99 | ms | 6.577 | 6.577 | 6.577 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1029910869 | 1029910869 | 1029910869 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1031987200 | 1031987200 | 1031987200 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 331.632 | 331.632 | 331.632 | 1 |
| schedules_list | cpu_ms | ms | 130 | 130 | 130 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.49 | 0.49 | 0.49 | 1 |
| schedules_list | latency p50 | ms | 0.343 | 0.343 | 0.343 | 1 |
| schedules_list | latency p95 | ms | 0.374 | 0.374 | 0.374 | 1 |
| schedules_list | latency p99 | ms | 0.389 | 0.389 | 0.389 | 1 |
| schedules_list | logical_write_bytes | bytes | 11251000 | 11251000 | 11251000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2722.671 | 2722.671 | 2722.671 | 1 |
| startup | data_ready max | ms | 497.387 | 497.387 | 497.387 | 1 |
| startup | data_ready p50 | ms | 485.972 | 485.972 | 485.972 | 1 |
| startup | http_ready max | ms | 58.899 | 58.899 | 58.899 | 1 |
| startup | http_ready p50 | ms | 51.97 | 51.97 | 51.97 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 68740 | 68740 | 68740 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 217280512 | 217280512 | 217280512 | 1 |
