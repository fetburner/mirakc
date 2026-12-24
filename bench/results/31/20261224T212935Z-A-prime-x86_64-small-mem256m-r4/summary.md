# A-prime (x86_64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T21:29:35+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17766 | 17766 | 17766 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 167788544 | 167788544 | 167788544 | 1 |
| idle | pss | bytes | 112345088 | 112345088 | 112345088 | 1 |
| idle | rss | bytes | 114790400 | 114790400 | 114790400 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.24 | 0.24 | 0.24 | 1 |
| program_by_id | latency p50 | ms | 0.137 | 0.137 | 0.137 | 1 |
| program_by_id | latency p95 | ms | 0.165 | 0.165 | 0.165 | 1 |
| program_by_id | latency p99 | ms | 0.186 | 0.186 | 0.186 | 1 |
| program_by_id | logical_write_bytes | bytes | 1383568 | 1383568 | 1383568 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6599.238 | 6599.238 | 6599.238 | 1 |
| programs_all | cpu_ms | ms | 57310 | 57310 | 57310 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 73.004 | 73.004 | 73.004 | 1 |
| programs_all | latency p50 | ms | 57.903 | 57.903 | 57.903 | 1 |
| programs_all | latency p95 | ms | 60.5 | 60.5 | 60.5 | 1 |
| programs_all | latency p99 | ms | 64.847 | 64.847 | 64.847 | 1 |
| programs_all | logical_write_bytes | bytes | 20531852272 | 20531852272 | 20531852272 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.151 | 17.151 | 17.151 | 1 |
| programs_by_service | cpu_ms | ms | 710 | 710 | 710 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.1 | 1.1 | 1.1 | 1 |
| programs_by_service | latency p50 | ms | 0.83 | 0.83 | 0.83 | 1 |
| programs_by_service | latency p95 | ms | 0.981 | 0.981 | 0.981 | 1 |
| programs_by_service | latency p99 | ms | 1.031 | 1.031 | 1.031 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310808280 | 310808280 | 310808280 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1159.449 | 1159.449 | 1159.449 | 1 |
| record_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.475 | 0.475 | 0.475 | 1 |
| record_by_id | latency p50 | ms | 0.245 | 0.245 | 0.245 | 1 |
| record_by_id | latency p95 | ms | 0.321 | 0.321 | 0.321 | 1 |
| record_by_id | latency p99 | ms | 0.347 | 0.347 | 0.347 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483367 | 1483367 | 1483367 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3712.258 | 3712.258 | 3712.258 | 1 |
| records_list | cpu_ms | ms | 1540 | 1540 | 1540 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.117 | 2.117 | 2.117 | 1 |
| records_list | latency p50 | ms | 1.728 | 1.728 | 1.728 | 1 |
| records_list | latency p95 | ms | 1.83 | 1.83 | 1.83 | 1 |
| records_list | latency p99 | ms | 1.87 | 1.87 | 1.87 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 567.708 | 567.708 | 567.708 | 1 |
| schedule_add | cpu_ms | ms | 1920 | 1920 | 1920 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 12.142 | 12.142 | 12.142 | 1 |
| schedule_add | latency p50 | ms | 3.562 | 3.562 | 3.562 | 1 |
| schedule_add | latency p95 | ms | 9.849 | 9.849 | 9.849 | 1 |
| schedule_add | latency p99 | ms | 10.023 | 10.023 | 10.023 | 1 |
| schedule_add | logical_write_bytes | bytes | 1000530393 | 1000530393 | 1000530393 | 1 |
| schedule_add | physical_write_bytes | bytes | 1001074688 | 1001074688 | 1001074688 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 227.881 | 227.881 | 227.881 | 1 |
| schedule_delete | cpu_ms | ms | 1970 | 1970 | 1970 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 12.694 | 12.694 | 12.694 | 1 |
| schedule_delete | latency p50 | ms | 3.336 | 3.336 | 3.336 | 1 |
| schedule_delete | latency p95 | ms | 9.814 | 9.814 | 9.814 | 1 |
| schedule_delete | latency p99 | ms | 10.034 | 10.034 | 10.034 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1007543788 | 1007543788 | 1007543788 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1009680384 | 1009680384 | 1009680384 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 243.634 | 243.634 | 243.634 | 1 |
| schedules_list | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.456 | 0.456 | 0.456 | 1 |
| schedules_list | latency p50 | ms | 0.166 | 0.166 | 0.166 | 1 |
| schedules_list | latency p95 | ms | 0.283 | 0.283 | 0.283 | 1 |
| schedules_list | latency p99 | ms | 0.301 | 0.301 | 0.301 | 1 |
| schedules_list | logical_write_bytes | bytes | 15120000 | 15120000 | 15120000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4846.207 | 4846.207 | 4846.207 | 1 |
| startup | data_ready max | ms | 577.265 | 577.265 | 577.265 | 1 |
| startup | data_ready p50 | ms | 569.016 | 569.016 | 569.016 | 1 |
| startup | http_ready max | ms | 75.531 | 75.531 | 75.531 | 1 |
| startup | http_ready p50 | ms | 67.687 | 67.687 | 67.687 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 70410 | 70410 | 70410 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 222658560 | 222658560 | 222658560 | 1 |
