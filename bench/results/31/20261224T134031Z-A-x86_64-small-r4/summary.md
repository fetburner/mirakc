# A (x86_64-small-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T13:40:31+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 18162 | 18162 | 18162 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 172859392 | 172859392 | 172859392 | 1 |
| idle | pss | bytes | 117494784 | 117494784 | 117494784 | 1 |
| idle | rss | bytes | 119984128 | 119984128 | 119984128 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.196 | 0.196 | 0.196 | 1 |
| program_by_id | latency p50 | ms | 0.108 | 0.108 | 0.108 | 1 |
| program_by_id | latency p95 | ms | 0.131 | 0.131 | 0.131 | 1 |
| program_by_id | latency p99 | ms | 0.146 | 0.146 | 0.146 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8417.918 | 8417.918 | 8417.918 | 1 |
| programs_all | cpu_ms | ms | 50640 | 50640 | 50640 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 61.701 | 61.701 | 61.701 | 1 |
| programs_all | latency p50 | ms | 51.194 | 51.194 | 51.194 | 1 |
| programs_all | latency p95 | ms | 54.309 | 54.309 | 54.309 | 1 |
| programs_all | latency p99 | ms | 57.596 | 57.596 | 57.596 | 1 |
| programs_all | logical_write_bytes | bytes | 20531871688 | 20531871688 | 20531871688 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.407 | 19.407 | 19.407 | 1 |
| programs_by_service | cpu_ms | ms | 630 | 630 | 630 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.189 | 2.189 | 2.189 | 1 |
| programs_by_service | latency p50 | ms | 0.767 | 0.767 | 0.767 | 1 |
| programs_by_service | latency p95 | ms | 0.875 | 0.875 | 0.875 | 1 |
| programs_by_service | latency p99 | ms | 0.919 | 0.919 | 0.919 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890579 | 310890579 | 310890579 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1258.168 | 1258.168 | 1258.168 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.361 | 0.361 | 0.361 | 1 |
| record_by_id | latency p50 | ms | 0.181 | 0.181 | 0.181 | 1 |
| record_by_id | latency p95 | ms | 0.218 | 0.218 | 0.218 | 1 |
| record_by_id | latency p99 | ms | 0.235 | 0.235 | 0.235 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5221.131 | 5221.131 | 5221.131 | 1 |
| records_list | cpu_ms | ms | 4510 | 4510 | 4510 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.101 | 5.101 | 5.101 | 1 |
| records_list | latency p50 | ms | 4.033 | 4.033 | 4.033 | 1 |
| records_list | latency p95 | ms | 4.588 | 4.588 | 4.588 | 1 |
| records_list | latency p99 | ms | 4.651 | 4.651 | 4.651 | 1 |
| records_list | logical_write_bytes | bytes | 129046352 | 129046352 | 129046352 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 245.199 | 245.199 | 245.199 | 1 |
| schedule_add | cpu_ms | ms | 1510 | 1510 | 1510 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.99 | 8.99 | 8.99 | 1 |
| schedule_add | latency p50 | ms | 1.965 | 1.965 | 1.965 | 1 |
| schedule_add | latency p95 | ms | 8.041 | 8.041 | 8.041 | 1 |
| schedule_add | latency p99 | ms | 8.315 | 8.315 | 8.315 | 1 |
| schedule_add | logical_write_bytes | bytes | 1020237967 | 1020237967 | 1020237967 | 1 |
| schedule_add | physical_write_bytes | bytes | 1020768256 | 1020768256 | 1020768256 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 289.398 | 289.398 | 289.398 | 1 |
| schedule_delete | cpu_ms | ms | 1460 | 1460 | 1460 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 7.261 | 7.261 | 7.261 | 1 |
| schedule_delete | latency p50 | ms | 2.952 | 2.952 | 2.952 | 1 |
| schedule_delete | latency p95 | ms | 6.528 | 6.528 | 6.528 | 1 |
| schedule_delete | latency p99 | ms | 6.866 | 6.866 | 6.866 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1027217189 | 1027217189 | 1027217189 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1029361664 | 1029361664 | 1029361664 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 288.822 | 288.822 | 288.822 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.45 | 0.45 | 0.45 | 1 |
| schedules_list | latency p50 | ms | 0.137 | 0.137 | 0.137 | 1 |
| schedules_list | latency p95 | ms | 0.168 | 0.168 | 0.168 | 1 |
| schedules_list | latency p99 | ms | 0.192 | 0.192 | 0.192 | 1 |
| schedules_list | logical_write_bytes | bytes | 15657000 | 15657000 | 15657000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6682.574 | 6682.574 | 6682.574 | 1 |
| startup | data_ready max | ms | 442.208 | 442.208 | 442.208 | 1 |
| startup | data_ready p50 | ms | 433.38 | 433.38 | 433.38 | 1 |
| startup | http_ready max | ms | 67.583 | 67.583 | 67.583 | 1 |
| startup | http_ready p50 | ms | 58.675 | 58.675 | 58.675 | 1 |
| whole_run | cgroup_peak | bytes | 280678400 | 280678400 | 280678400 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 65090 | 65090 | 65090 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 222261248 | 222261248 | 222261248 | 1 |
