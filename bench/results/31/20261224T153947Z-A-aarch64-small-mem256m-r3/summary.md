# A (aarch64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:39:47+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15972 | 15972 | 15972 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 164737024 | 164737024 | 164737024 | 1 |
| idle | pss | bytes | 109677568 | 109677568 | 109677568 | 1 |
| idle | rss | bytes | 111341568 | 111341568 | 111341568 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.453 | 0.453 | 0.453 | 1 |
| program_by_id | latency p50 | ms | 0.302 | 0.302 | 0.302 | 1 |
| program_by_id | latency p95 | ms | 0.332 | 0.332 | 0.332 | 1 |
| program_by_id | latency p99 | ms | 0.346 | 0.346 | 0.346 | 1 |
| program_by_id | logical_write_bytes | bytes | 1385161 | 1385161 | 1385161 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3060.617 | 3060.617 | 3060.617 | 1 |
| programs_all | cpu_ms | ms | 54840 | 54840 | 54840 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 63.953 | 63.953 | 63.953 | 1 |
| programs_all | latency p50 | ms | 52.539 | 52.539 | 52.539 | 1 |
| programs_all | latency p95 | ms | 58.406 | 58.406 | 58.406 | 1 |
| programs_all | latency p99 | ms | 60.729 | 60.729 | 60.729 | 1 |
| programs_all | logical_write_bytes | bytes | 20531743352 | 20531743352 | 20531743352 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.953 | 18.953 | 18.953 | 1 |
| programs_by_service | cpu_ms | ms | 900 | 900 | 900 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.715 | 1.715 | 1.715 | 1 |
| programs_by_service | latency p50 | ms | 1.104 | 1.104 | 1.104 | 1 |
| programs_by_service | latency p95 | ms | 1.33 | 1.33 | 1.33 | 1 |
| programs_by_service | latency p99 | ms | 1.491 | 1.491 | 1.491 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311229675 | 311229675 | 311229675 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 871.115 | 871.115 | 871.115 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.512 | 0.512 | 0.512 | 1 |
| record_by_id | latency p50 | ms | 0.388 | 0.388 | 0.388 | 1 |
| record_by_id | latency p95 | ms | 0.426 | 0.426 | 0.426 | 1 |
| record_by_id | latency p99 | ms | 0.45 | 0.45 | 0.45 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477511 | 1477511 | 1477511 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2423.395 | 2423.395 | 2423.395 | 1 |
| records_list | cpu_ms | ms | 4560 | 4560 | 4560 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 6.584 | 6.584 | 6.584 | 1 |
| records_list | latency p50 | ms | 4.836 | 4.836 | 4.836 | 1 |
| records_list | latency p95 | ms | 5.076 | 5.076 | 5.076 | 1 |
| records_list | latency p99 | ms | 5.622 | 5.622 | 5.622 | 1 |
| records_list | logical_write_bytes | bytes | 129047840 | 129047840 | 129047840 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 204.774 | 204.774 | 204.774 | 1 |
| schedule_add | cpu_ms | ms | 1980 | 1980 | 1980 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.855 | 8.855 | 8.855 | 1 |
| schedule_add | latency p50 | ms | 4.05 | 4.05 | 4.05 | 1 |
| schedule_add | latency p95 | ms | 7.107 | 7.107 | 7.107 | 1 |
| schedule_add | latency p99 | ms | 8 | 8 | 8 | 1 |
| schedule_add | logical_write_bytes | bytes | 1004692463 | 1004692463 | 1004692463 | 1 |
| schedule_add | physical_write_bytes | bytes | 1005191168 | 1005191168 | 1005191168 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 227.573 | 227.573 | 227.573 | 1 |
| schedule_delete | cpu_ms | ms | 1950 | 1950 | 1950 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 9.497 | 9.497 | 9.497 | 1 |
| schedule_delete | latency p50 | ms | 3.966 | 3.966 | 3.966 | 1 |
| schedule_delete | latency p95 | ms | 7.044 | 7.044 | 7.044 | 1 |
| schedule_delete | latency p99 | ms | 7.929 | 7.929 | 7.929 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1010843708 | 1010843708 | 1010843708 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1012944896 | 1012944896 | 1012944896 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 249.245 | 249.245 | 249.245 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.45 | 0.45 | 0.45 | 1 |
| schedules_list | latency p50 | ms | 0.348 | 0.348 | 0.348 | 1 |
| schedules_list | latency p95 | ms | 0.385 | 0.385 | 0.385 | 1 |
| schedules_list | latency p99 | ms | 0.402 | 0.402 | 0.402 | 1 |
| schedules_list | logical_write_bytes | bytes | 13331000 | 13331000 | 13331000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2690.138 | 2690.138 | 2690.138 | 1 |
| startup | data_ready max | ms | 1129.876 | 1129.876 | 1129.876 | 1 |
| startup | data_ready p50 | ms | 559.392 | 559.392 | 559.392 | 1 |
| startup | http_ready max | ms | 343.077 | 343.077 | 343.077 | 1 |
| startup | http_ready p50 | ms | 71.285 | 71.285 | 71.285 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 71390 | 71390 | 71390 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 227123200 | 227123200 | 227123200 | 1 |
