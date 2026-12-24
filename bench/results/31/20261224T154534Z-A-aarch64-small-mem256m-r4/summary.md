# A (aarch64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:45:34+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15399 | 15399 | 15399 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 167747584 | 167747584 | 167747584 | 1 |
| idle | pss | bytes | 112595968 | 112595968 | 112595968 | 1 |
| idle | rss | bytes | 114274304 | 114274304 | 114274304 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.507 | 0.507 | 0.507 | 1 |
| program_by_id | latency p50 | ms | 0.284 | 0.284 | 0.284 | 1 |
| program_by_id | latency p95 | ms | 0.322 | 0.322 | 0.322 | 1 |
| program_by_id | latency p99 | ms | 0.338 | 0.338 | 0.338 | 1 |
| program_by_id | logical_write_bytes | bytes | 1385161 | 1385161 | 1385161 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3247.163 | 3247.163 | 3247.163 | 1 |
| programs_all | cpu_ms | ms | 55330 | 55330 | 55330 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 66.556 | 66.556 | 66.556 | 1 |
| programs_all | latency p50 | ms | 52.44 | 52.44 | 52.44 | 1 |
| programs_all | latency p95 | ms | 58.934 | 58.934 | 58.934 | 1 |
| programs_all | latency p99 | ms | 61.192 | 61.192 | 61.192 | 1 |
| programs_all | logical_write_bytes | bytes | 20531743288 | 20531743288 | 20531743288 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.892 | 18.892 | 18.892 | 1 |
| programs_by_service | cpu_ms | ms | 820 | 820 | 820 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.872 | 2.872 | 2.872 | 1 |
| programs_by_service | latency p50 | ms | 0.973 | 0.973 | 0.973 | 1 |
| programs_by_service | latency p95 | ms | 1.172 | 1.172 | 1.172 | 1 |
| programs_by_service | latency p99 | ms | 1.253 | 1.253 | 1.253 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311229683 | 311229683 | 311229683 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 972.122 | 972.122 | 972.122 | 1 |
| record_by_id | cpu_ms | ms | 200 | 200 | 200 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.523 | 0.523 | 0.523 | 1 |
| record_by_id | latency p50 | ms | 0.384 | 0.384 | 0.384 | 1 |
| record_by_id | latency p95 | ms | 0.433 | 0.433 | 0.433 | 1 |
| record_by_id | latency p99 | ms | 0.468 | 0.468 | 0.468 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477511 | 1477511 | 1477511 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2443.831 | 2443.831 | 2443.831 | 1 |
| records_list | cpu_ms | ms | 5140 | 5140 | 5140 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 8.918 | 8.918 | 8.918 | 1 |
| records_list | latency p50 | ms | 5.309 | 5.309 | 5.309 | 1 |
| records_list | latency p95 | ms | 5.603 | 5.603 | 5.603 | 1 |
| records_list | latency p99 | ms | 5.75 | 5.75 | 5.75 | 1 |
| records_list | logical_write_bytes | bytes | 129047864 | 129047864 | 129047864 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 186.876 | 186.876 | 186.876 | 1 |
| schedule_add | cpu_ms | ms | 1990 | 1990 | 1990 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 7.914 | 7.914 | 7.914 | 1 |
| schedule_add | latency p50 | ms | 2.804 | 2.804 | 2.804 | 1 |
| schedule_add | latency p95 | ms | 6.089 | 6.089 | 6.089 | 1 |
| schedule_add | latency p99 | ms | 6.641 | 6.641 | 6.641 | 1 |
| schedule_add | logical_write_bytes | bytes | 1007353154 | 1007353154 | 1007353154 | 1 |
| schedule_add | physical_write_bytes | bytes | 1007861760 | 1007861760 | 1007861760 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 321.277 | 321.277 | 321.277 | 1 |
| schedule_delete | cpu_ms | ms | 1960 | 1960 | 1960 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 8.032 | 8.032 | 8.032 | 1 |
| schedule_delete | latency p50 | ms | 2.534 | 2.534 | 2.534 | 1 |
| schedule_delete | latency p95 | ms | 6.242 | 6.242 | 6.242 | 1 |
| schedule_delete | latency p99 | ms | 6.667 | 6.667 | 6.667 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1013624475 | 1013624475 | 1013624475 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1015726080 | 1015726080 | 1015726080 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 345.288 | 345.288 | 345.288 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.418 | 0.418 | 0.418 | 1 |
| schedules_list | latency p50 | ms | 0.329 | 0.329 | 0.329 | 1 |
| schedules_list | latency p95 | ms | 0.371 | 0.371 | 0.371 | 1 |
| schedules_list | latency p99 | ms | 0.385 | 0.385 | 0.385 | 1 |
| schedules_list | logical_write_bytes | bytes | 12768000 | 12768000 | 12768000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2858.682 | 2858.682 | 2858.682 | 1 |
| startup | data_ready max | ms | 504.735 | 504.735 | 504.735 | 1 |
| startup | data_ready p50 | ms | 490.297 | 490.297 | 490.297 | 1 |
| startup | http_ready max | ms | 55.533 | 55.533 | 55.533 | 1 |
| startup | http_ready p50 | ms | 50.034 | 50.034 | 50.034 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 72390 | 72390 | 72390 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 232255488 | 232255488 | 232255488 | 1 |
