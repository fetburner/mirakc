# A (x86_64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T08:12:18+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17956 | 17956 | 17956 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 172175360 | 172175360 | 172175360 | 1 |
| idle | pss | bytes | 116850688 | 116850688 | 116850688 | 1 |
| idle | rss | bytes | 119304192 | 119304192 | 119304192 | 1 |
| program_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.322 | 0.322 | 0.322 | 1 |
| program_by_id | latency p50 | ms | 0.191 | 0.191 | 0.191 | 1 |
| program_by_id | latency p95 | ms | 0.236 | 0.236 | 0.236 | 1 |
| program_by_id | latency p99 | ms | 0.246 | 0.246 | 0.246 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364495 | 1364495 | 1364495 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 4739.427 | 4739.427 | 4739.427 | 1 |
| programs_all | cpu_ms | ms | 58030 | 58030 | 58030 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 73.282 | 73.282 | 73.282 | 1 |
| programs_all | latency p50 | ms | 53.304 | 53.304 | 53.304 | 1 |
| programs_all | latency p95 | ms | 66.38 | 66.38 | 66.38 | 1 |
| programs_all | latency p99 | ms | 68.201 | 68.201 | 68.201 | 1 |
| programs_all | logical_write_bytes | bytes | 20531822592 | 20531822592 | 20531822592 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.371 | 17.371 | 17.371 | 1 |
| programs_by_service | cpu_ms | ms | 660 | 660 | 660 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.169 | 1.169 | 1.169 | 1 |
| programs_by_service | latency p50 | ms | 0.81 | 0.81 | 0.81 | 1 |
| programs_by_service | latency p95 | ms | 0.899 | 0.899 | 0.899 | 1 |
| programs_by_service | latency p99 | ms | 0.988 | 0.988 | 0.988 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068411 | 311068411 | 311068411 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1200.903 | 1200.903 | 1200.903 | 1 |
| record_by_id | cpu_ms | ms | 160 | 160 | 160 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.345 | 0.345 | 0.345 | 1 |
| record_by_id | latency p50 | ms | 0.278 | 0.278 | 0.278 | 1 |
| record_by_id | latency p95 | ms | 0.305 | 0.305 | 0.305 | 1 |
| record_by_id | latency p99 | ms | 0.314 | 0.314 | 0.314 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484048 | 1484048 | 1484048 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3456.222 | 3456.222 | 3456.222 | 1 |
| records_list | cpu_ms | ms | 4530 | 4530 | 4530 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.644 | 5.644 | 5.644 | 1 |
| records_list | latency p50 | ms | 4.54 | 4.54 | 4.54 | 1 |
| records_list | latency p95 | ms | 4.688 | 4.688 | 4.688 | 1 |
| records_list | latency p99 | ms | 4.917 | 4.917 | 4.917 | 1 |
| records_list | logical_write_bytes | bytes | 129047976 | 129047976 | 129047976 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 226.237 | 226.237 | 226.237 | 1 |
| schedule_add | cpu_ms | ms | 1450 | 1450 | 1450 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 400.266 | 400.266 | 400.266 | 1 |
| schedule_add | latency p50 | ms | 2.473 | 2.473 | 2.473 | 1 |
| schedule_add | latency p95 | ms | 9.341 | 9.341 | 9.341 | 1 |
| schedule_add | latency p99 | ms | 63.084 | 63.084 | 63.084 | 1 |
| schedule_add | logical_write_bytes | bytes | 995910721 | 995910721 | 995910721 | 1 |
| schedule_add | physical_write_bytes | bytes | 996429824 | 996429824 | 996429824 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 169.411 | 169.411 | 169.411 | 1 |
| schedule_delete | cpu_ms | ms | 1410 | 1410 | 1410 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 113.099 | 113.099 | 113.099 | 1 |
| schedule_delete | latency p50 | ms | 2.211 | 2.211 | 2.211 | 1 |
| schedule_delete | latency p95 | ms | 8.119 | 8.119 | 8.119 | 1 |
| schedule_delete | latency p99 | ms | 9.847 | 9.847 | 9.847 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1002196208 | 1002196208 | 1002196208 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1004290048 | 1004290048 | 1004290048 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 278.719 | 278.719 | 278.719 | 1 |
| schedules_list | cpu_ms | ms | 120 | 120 | 120 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.408 | 0.408 | 0.408 | 1 |
| schedules_list | latency p50 | ms | 0.253 | 0.253 | 0.253 | 1 |
| schedules_list | latency p95 | ms | 0.28 | 0.28 | 0.28 | 1 |
| schedules_list | latency p99 | ms | 0.29 | 0.29 | 0.29 | 1 |
| schedules_list | logical_write_bytes | bytes | 15402000 | 15402000 | 15402000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3971.856 | 3971.856 | 3971.856 | 1 |
| startup | data_ready max | ms | 596.299 | 596.299 | 596.299 | 1 |
| startup | data_ready p50 | ms | 563.864 | 563.864 | 563.864 | 1 |
| startup | http_ready max | ms | 68.856 | 68.856 | 68.856 | 1 |
| startup | http_ready p50 | ms | 57.562 | 57.562 | 57.562 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 73450 | 73450 | 73450 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 212164608 | 212164608 | 212164608 | 1 |
