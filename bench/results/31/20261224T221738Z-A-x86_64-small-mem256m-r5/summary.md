# A (x86_64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T22:17:38+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16674 | 16674 | 16674 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 164966400 | 164966400 | 164966400 | 1 |
| idle | pss | bytes | 109629440 | 109629440 | 109629440 | 1 |
| idle | rss | bytes | 111931392 | 111931392 | 111931392 | 1 |
| program_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.394 | 0.394 | 0.394 | 1 |
| program_by_id | latency p50 | ms | 0.295 | 0.295 | 0.295 | 1 |
| program_by_id | latency p95 | ms | 0.328 | 0.328 | 0.328 | 1 |
| program_by_id | latency p99 | ms | 0.339 | 0.339 | 0.339 | 1 |
| program_by_id | logical_write_bytes | bytes | 1382072 | 1382072 | 1382072 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3269.811 | 3269.811 | 3269.811 | 1 |
| programs_all | cpu_ms | ms | 63100 | 63100 | 63100 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 81.365 | 81.365 | 81.365 | 1 |
| programs_all | latency p50 | ms | 60.588 | 60.588 | 60.588 | 1 |
| programs_all | latency p95 | ms | 70.368 | 70.368 | 70.368 | 1 |
| programs_all | latency p99 | ms | 73.839 | 73.839 | 73.839 | 1 |
| programs_all | logical_write_bytes | bytes | 20531823832 | 20531823832 | 20531823832 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.928 | 15.928 | 15.928 | 1 |
| programs_by_service | cpu_ms | ms | 840 | 840 | 840 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.56 | 2.56 | 2.56 | 1 |
| programs_by_service | latency p50 | ms | 1.028 | 1.028 | 1.028 | 1 |
| programs_by_service | latency p95 | ms | 1.157 | 1.157 | 1.157 | 1 |
| programs_by_service | latency p99 | ms | 1.199 | 1.199 | 1.199 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310824884 | 310824884 | 310824884 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 944.738 | 944.738 | 944.738 | 1 |
| record_by_id | cpu_ms | ms | 200 | 200 | 200 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.429 | 0.429 | 0.429 | 1 |
| record_by_id | latency p50 | ms | 0.348 | 0.348 | 0.348 | 1 |
| record_by_id | latency p95 | ms | 0.396 | 0.396 | 0.396 | 1 |
| record_by_id | latency p99 | ms | 0.405 | 0.405 | 0.405 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482843 | 1482843 | 1482843 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2685.579 | 2685.579 | 2685.579 | 1 |
| records_list | cpu_ms | ms | 6190 | 6190 | 6190 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 8.309 | 8.309 | 8.309 | 1 |
| records_list | latency p50 | ms | 6.242 | 6.242 | 6.242 | 1 |
| records_list | latency p95 | ms | 6.643 | 6.643 | 6.643 | 1 |
| records_list | latency p99 | ms | 7.1 | 7.1 | 7.1 | 1 |
| records_list | logical_write_bytes | bytes | 129047984 | 129047984 | 129047984 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 165.367 | 165.367 | 165.367 | 1 |
| schedule_add | cpu_ms | ms | 1730 | 1730 | 1730 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 4.622 | 4.622 | 4.622 | 1 |
| schedule_add | latency p50 | ms | 2.359 | 2.359 | 2.359 | 1 |
| schedule_add | latency p95 | ms | 3.589 | 3.589 | 3.589 | 1 |
| schedule_add | latency p99 | ms | 3.798 | 3.798 | 3.798 | 1 |
| schedule_add | logical_write_bytes | bytes | 1002436547 | 1002436547 | 1002436547 | 1 |
| schedule_add | physical_write_bytes | bytes | 1002967040 | 1002967040 | 1002967040 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 410.341 | 410.341 | 410.341 | 1 |
| schedule_delete | cpu_ms | ms | 1700 | 1700 | 1700 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 17.438 | 17.438 | 17.438 | 1 |
| schedule_delete | latency p50 | ms | 2.175 | 2.175 | 2.175 | 1 |
| schedule_delete | latency p95 | ms | 3.486 | 3.486 | 3.486 | 1 |
| schedule_delete | latency p99 | ms | 3.823 | 3.823 | 3.823 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1008997718 | 1008997718 | 1008997718 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1011122176 | 1011122176 | 1011122176 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 446.437 | 446.437 | 446.437 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.403 | 0.403 | 0.403 | 1 |
| schedules_list | latency p50 | ms | 0.293 | 0.293 | 0.293 | 1 |
| schedules_list | latency p95 | ms | 0.356 | 0.356 | 0.356 | 1 |
| schedules_list | latency p99 | ms | 0.37 | 0.37 | 0.37 | 1 |
| schedules_list | logical_write_bytes | bytes | 14089000 | 14089000 | 14089000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3103.386 | 3103.386 | 3103.386 | 1 |
| startup | data_ready max | ms | 685.486 | 685.486 | 685.486 | 1 |
| startup | data_ready p50 | ms | 677.756 | 677.756 | 677.756 | 1 |
| startup | http_ready max | ms | 61.161 | 61.161 | 61.161 | 1 |
| startup | http_ready p50 | ms | 59.175 | 59.175 | 59.175 | 1 |
| whole_run | cgroup_peak | bytes | 255062016 | 255062016 | 255062016 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 300 | 300 | 300 | 1 |
| whole_run | cpu_ms | ms | 81960 | 81960 | 81960 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 196206592 | 196206592 | 196206592 | 1 |
