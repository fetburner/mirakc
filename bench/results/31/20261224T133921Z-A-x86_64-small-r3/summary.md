# A (x86_64-small-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T13:39:22+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 18162 | 18162 | 18162 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 168574976 | 168574976 | 168574976 | 1 |
| idle | pss | bytes | 112886784 | 112886784 | 112886784 | 1 |
| idle | rss | bytes | 115331072 | 115331072 | 115331072 | 1 |
| program_by_id | cpu_ms | ms | 20 | 20 | 20 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.514 | 0.514 | 0.514 | 1 |
| program_by_id | latency p50 | ms | 0.107 | 0.107 | 0.107 | 1 |
| program_by_id | latency p95 | ms | 0.129 | 0.129 | 0.129 | 1 |
| program_by_id | latency p99 | ms | 0.151 | 0.151 | 0.151 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380095 | 1380095 | 1380095 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8429.879 | 8429.879 | 8429.879 | 1 |
| programs_all | cpu_ms | ms | 45840 | 45840 | 45840 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 60.457 | 60.457 | 60.457 | 1 |
| programs_all | latency p50 | ms | 45.473 | 45.473 | 45.473 | 1 |
| programs_all | latency p95 | ms | 52.502 | 52.502 | 52.502 | 1 |
| programs_all | latency p99 | ms | 55.621 | 55.621 | 55.621 | 1 |
| programs_all | logical_write_bytes | bytes | 20531873464 | 20531873464 | 20531873464 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.351 | 21.351 | 21.351 | 1 |
| programs_by_service | cpu_ms | ms | 580 | 580 | 580 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.889 | 0.889 | 0.889 | 1 |
| programs_by_service | latency p50 | ms | 0.711 | 0.711 | 0.711 | 1 |
| programs_by_service | latency p95 | ms | 0.799 | 0.799 | 0.799 | 1 |
| programs_by_service | latency p99 | ms | 0.824 | 0.824 | 0.824 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310855148 | 310855148 | 310855148 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1368.445 | 1368.445 | 1368.445 | 1 |
| record_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.384 | 0.384 | 0.384 | 1 |
| record_by_id | latency p50 | ms | 0.168 | 0.168 | 0.168 | 1 |
| record_by_id | latency p95 | ms | 0.212 | 0.212 | 0.212 | 1 |
| record_by_id | latency p99 | ms | 0.259 | 0.259 | 0.259 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484994 | 1484994 | 1484994 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5547.081 | 5547.081 | 5547.081 | 1 |
| records_list | cpu_ms | ms | 4340 | 4340 | 4340 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 6.945 | 6.945 | 6.945 | 1 |
| records_list | latency p50 | ms | 4.037 | 4.037 | 4.037 | 1 |
| records_list | latency p95 | ms | 4.554 | 4.554 | 4.554 | 1 |
| records_list | latency p99 | ms | 4.61 | 4.61 | 4.61 | 1 |
| records_list | logical_write_bytes | bytes | 129046520 | 129046520 | 129046520 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 250.597 | 250.597 | 250.597 | 1 |
| schedule_add | cpu_ms | ms | 1420 | 1420 | 1420 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.801 | 8.801 | 8.801 | 1 |
| schedule_add | latency p50 | ms | 1.782 | 1.782 | 1.782 | 1 |
| schedule_add | latency p95 | ms | 7.985 | 7.985 | 7.985 | 1 |
| schedule_add | latency p99 | ms | 8.372 | 8.372 | 8.372 | 1 |
| schedule_add | logical_write_bytes | bytes | 1012805175 | 1012805175 | 1012805175 | 1 |
| schedule_add | physical_write_bytes | bytes | 1013202944 | 1013202944 | 1013202944 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 294.82 | 294.82 | 294.82 | 1 |
| schedule_delete | cpu_ms | ms | 1390 | 1390 | 1390 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 7.319 | 7.319 | 7.319 | 1 |
| schedule_delete | latency p50 | ms | 2.914 | 2.914 | 2.914 | 1 |
| schedule_delete | latency p95 | ms | 6.578 | 6.578 | 6.578 | 1 |
| schedule_delete | latency p99 | ms | 6.889 | 6.889 | 6.889 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1019378426 | 1019378426 | 1019378426 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1021411328 | 1021411328 | 1021411328 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 292.148 | 292.148 | 292.148 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.647 | 0.647 | 0.647 | 1 |
| schedules_list | latency p50 | ms | 0.141 | 0.141 | 0.141 | 1 |
| schedules_list | latency p95 | ms | 0.176 | 0.176 | 0.176 | 1 |
| schedules_list | latency p99 | ms | 0.193 | 0.193 | 0.193 | 1 |
| schedules_list | logical_write_bytes | bytes | 15657000 | 15657000 | 15657000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6526.396 | 6526.396 | 6526.396 | 1 |
| startup | data_ready max | ms | 436.166 | 436.166 | 436.166 | 1 |
| startup | data_ready p50 | ms | 421.048 | 421.048 | 421.048 | 1 |
| startup | http_ready max | ms | 61.775 | 61.775 | 61.775 | 1 |
| startup | http_ready p50 | ms | 51.497 | 51.497 | 51.497 | 1 |
| whole_run | cgroup_peak | bytes | 255959040 | 255959040 | 255959040 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 59380 | 59380 | 59380 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 197300224 | 197300224 | 197300224 | 1 |
