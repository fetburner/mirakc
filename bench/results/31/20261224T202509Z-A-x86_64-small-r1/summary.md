# A (x86_64-small-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:25:09+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 18348 | 18348 | 18348 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 172990464 | 172990464 | 172990464 | 1 |
| idle | pss | bytes | 117321728 | 117321728 | 117321728 | 1 |
| idle | rss | bytes | 119767040 | 119767040 | 119767040 | 1 |
| program_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.23 | 0.23 | 0.23 | 1 |
| program_by_id | latency p50 | ms | 0.13 | 0.13 | 0.13 | 1 |
| program_by_id | latency p95 | ms | 0.182 | 0.182 | 0.182 | 1 |
| program_by_id | latency p99 | ms | 0.202 | 0.202 | 0.202 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393184 | 1393184 | 1393184 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6626.519 | 6626.519 | 6626.519 | 1 |
| programs_all | cpu_ms | ms | 55400 | 55400 | 55400 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 101.302 | 101.302 | 101.302 | 1 |
| programs_all | latency p50 | ms | 49.922 | 49.922 | 49.922 | 1 |
| programs_all | latency p95 | ms | 68.949 | 68.949 | 68.949 | 1 |
| programs_all | latency p99 | ms | 72.291 | 72.291 | 72.291 | 1 |
| programs_all | logical_write_bytes | bytes | 20531718008 | 20531718008 | 20531718008 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.534 | 18.534 | 18.534 | 1 |
| programs_by_service | cpu_ms | ms | 580 | 580 | 580 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.017 | 1.017 | 1.017 | 1 |
| programs_by_service | latency p50 | ms | 0.683 | 0.683 | 0.683 | 1 |
| programs_by_service | latency p95 | ms | 0.772 | 0.772 | 0.772 | 1 |
| programs_by_service | latency p99 | ms | 0.823 | 0.823 | 0.823 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310827684 | 310827684 | 310827684 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1430.913 | 1430.913 | 1430.913 | 1 |
| record_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.869 | 0.869 | 0.869 | 1 |
| record_by_id | latency p50 | ms | 0.207 | 0.207 | 0.207 | 1 |
| record_by_id | latency p95 | ms | 0.255 | 0.255 | 0.255 | 1 |
| record_by_id | latency p99 | ms | 0.283 | 0.283 | 0.283 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480298 | 1480298 | 1480298 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4564.787 | 4564.787 | 4564.787 | 1 |
| records_list | cpu_ms | ms | 4290 | 4290 | 4290 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 6.786 | 6.786 | 6.786 | 1 |
| records_list | latency p50 | ms | 4.227 | 4.227 | 4.227 | 1 |
| records_list | latency p95 | ms | 4.727 | 4.727 | 4.727 | 1 |
| records_list | latency p99 | ms | 5.084 | 5.084 | 5.084 | 1 |
| records_list | logical_write_bytes | bytes | 129039272 | 129039272 | 129039272 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 234.434 | 234.434 | 234.434 | 1 |
| schedule_add | cpu_ms | ms | 1330 | 1330 | 1330 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 11.185 | 11.185 | 11.185 | 1 |
| schedule_add | latency p50 | ms | 5.02 | 5.02 | 5.02 | 1 |
| schedule_add | latency p95 | ms | 8.522 | 8.522 | 8.522 | 1 |
| schedule_add | latency p99 | ms | 9.274 | 9.274 | 9.274 | 1 |
| schedule_add | logical_write_bytes | bytes | 1016923473 | 1016923473 | 1016923473 | 1 |
| schedule_add | physical_write_bytes | bytes | 1017430016 | 1017430016 | 1017430016 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 191.528 | 191.528 | 191.528 | 1 |
| schedule_delete | cpu_ms | ms | 1350 | 1350 | 1350 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 13.183 | 13.183 | 13.183 | 1 |
| schedule_delete | latency p50 | ms | 4.276 | 4.276 | 4.276 | 1 |
| schedule_delete | latency p95 | ms | 9.097 | 9.097 | 9.097 | 1 |
| schedule_delete | latency p99 | ms | 10.048 | 10.048 | 10.048 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1024071332 | 1024071332 | 1024071332 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1026170880 | 1026170880 | 1026170880 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 213.638 | 213.638 | 213.638 | 1 |
| schedules_list | cpu_ms | ms | 100 | 100 | 100 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.27 | 0.27 | 0.27 | 1 |
| schedules_list | latency p50 | ms | 0.204 | 0.204 | 0.204 | 1 |
| schedules_list | latency p95 | ms | 0.229 | 0.229 | 0.229 | 1 |
| schedules_list | latency p99 | ms | 0.24 | 0.24 | 0.24 | 1 |
| schedules_list | logical_write_bytes | bytes | 15745000 | 15745000 | 15745000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4572.492 | 4572.492 | 4572.492 | 1 |
| startup | data_ready max | ms | 536.549 | 536.549 | 536.549 | 1 |
| startup | data_ready p50 | ms | 486.311 | 486.311 | 486.311 | 1 |
| startup | http_ready max | ms | 60.99 | 60.99 | 60.99 | 1 |
| startup | http_ready p50 | ms | 51.077 | 51.077 | 51.077 | 1 |
| whole_run | cgroup_peak | bytes | 290349056 | 290349056 | 290349056 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 230 | 230 | 230 | 1 |
| whole_run | cpu_ms | ms | 69500 | 69500 | 69500 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 232099840 | 232099840 | 232099840 | 1 |
