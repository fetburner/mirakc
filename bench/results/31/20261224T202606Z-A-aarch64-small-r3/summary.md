# A (aarch64-small-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:26:07+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15100 | 15100 | 15100 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 158404608 | 158404608 | 158404608 | 1 |
| idle | pss | bytes | 102988800 | 102988800 | 102988800 | 1 |
| idle | rss | bytes | 104665088 | 104665088 | 104665088 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.477 | 0.477 | 0.477 | 1 |
| program_by_id | latency p50 | ms | 0.295 | 0.295 | 0.295 | 1 |
| program_by_id | latency p95 | ms | 0.327 | 0.327 | 0.327 | 1 |
| program_by_id | latency p99 | ms | 0.34 | 0.34 | 0.34 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393184 | 1393184 | 1393184 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3134.135 | 3134.135 | 3134.135 | 1 |
| programs_all | cpu_ms | ms | 56940 | 56940 | 56940 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 65.603 | 65.603 | 65.603 | 1 |
| programs_all | latency p50 | ms | 54.419 | 54.419 | 54.419 | 1 |
| programs_all | latency p95 | ms | 60.586 | 60.586 | 60.586 | 1 |
| programs_all | latency p99 | ms | 62.804 | 62.804 | 62.804 | 1 |
| programs_all | logical_write_bytes | bytes | 20531744448 | 20531744448 | 20531744448 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.292 | 18.292 | 18.292 | 1 |
| programs_by_service | cpu_ms | ms | 850 | 850 | 850 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.333 | 1.333 | 1.333 | 1 |
| programs_by_service | latency p50 | ms | 1.037 | 1.037 | 1.037 | 1 |
| programs_by_service | latency p95 | ms | 1.201 | 1.201 | 1.201 | 1 |
| programs_by_service | latency p99 | ms | 1.263 | 1.263 | 1.263 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310827684 | 310827684 | 310827684 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 923.663 | 923.663 | 923.663 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.549 | 0.549 | 0.549 | 1 |
| record_by_id | latency p50 | ms | 0.408 | 0.408 | 0.408 | 1 |
| record_by_id | latency p95 | ms | 0.461 | 0.461 | 0.461 | 1 |
| record_by_id | latency p99 | ms | 0.508 | 0.508 | 0.508 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480282 | 1480282 | 1480282 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2293.377 | 2293.377 | 2293.377 | 1 |
| records_list | cpu_ms | ms | 5280 | 5280 | 5280 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 8.199 | 8.199 | 8.199 | 1 |
| records_list | latency p50 | ms | 5.5 | 5.5 | 5.5 | 1 |
| records_list | latency p95 | ms | 5.825 | 5.825 | 5.825 | 1 |
| records_list | latency p99 | ms | 6.262 | 6.262 | 6.262 | 1 |
| records_list | logical_write_bytes | bytes | 129047768 | 129047768 | 129047768 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 180.223 | 180.223 | 180.223 | 1 |
| schedule_add | cpu_ms | ms | 2180 | 2180 | 2180 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.438 | 9.438 | 9.438 | 1 |
| schedule_add | latency p50 | ms | 4.038 | 4.038 | 4.038 | 1 |
| schedule_add | latency p95 | ms | 8.057 | 8.057 | 8.057 | 1 |
| schedule_add | latency p99 | ms | 9.043 | 9.043 | 9.043 | 1 |
| schedule_add | logical_write_bytes | bytes | 1005481787 | 1005481787 | 1005481787 | 1 |
| schedule_add | physical_write_bytes | bytes | 1005977600 | 1005977600 | 1005977600 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 211.701 | 211.701 | 211.701 | 1 |
| schedule_delete | cpu_ms | ms | 2120 | 2120 | 2120 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 15.965 | 15.965 | 15.965 | 1 |
| schedule_delete | latency p50 | ms | 3.987 | 3.987 | 3.987 | 1 |
| schedule_delete | latency p95 | ms | 8.014 | 8.014 | 8.014 | 1 |
| schedule_delete | latency p99 | ms | 12.502 | 12.502 | 12.502 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1012007084 | 1012007084 | 1012007084 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1014104064 | 1014104064 | 1014104064 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 230.601 | 230.601 | 230.601 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.515 | 0.515 | 0.515 | 1 |
| schedules_list | latency p50 | ms | 0.354 | 0.354 | 0.354 | 1 |
| schedules_list | latency p95 | ms | 0.388 | 0.388 | 0.388 | 1 |
| schedules_list | latency p99 | ms | 0.404 | 0.404 | 0.404 | 1 |
| schedules_list | logical_write_bytes | bytes | 12426000 | 12426000 | 12426000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2645.974 | 2645.974 | 2645.974 | 1 |
| startup | data_ready max | ms | 946.047 | 946.047 | 946.047 | 1 |
| startup | data_ready p50 | ms | 666.101 | 666.101 | 666.101 | 1 |
| startup | http_ready max | ms | 148.565 | 148.565 | 148.565 | 1 |
| startup | http_ready p50 | ms | 61.272 | 61.272 | 61.272 | 1 |
| whole_run | cgroup_peak | bytes | 274108416 | 274108416 | 274108416 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 74880 | 74880 | 74880 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 215506944 | 215506944 | 215506944 | 1 |
