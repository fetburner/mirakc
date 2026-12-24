# B-delete (x86_64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:40:13+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2945024 | 2945024 | 2945024 | 1 |
| idle | cgroup_current | bytes | 176492544 | 176492544 | 176492544 | 1 |
| idle | pss | bytes | 121217024 | 121217024 | 121217024 | 1 |
| idle | rss | bytes | 123654144 | 123654144 | 123654144 | 1 |
| program_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.429 | 0.429 | 0.429 | 1 |
| program_by_id | latency p50 | ms | 0.303 | 0.303 | 0.303 | 1 |
| program_by_id | latency p95 | ms | 0.338 | 0.338 | 0.338 | 1 |
| program_by_id | latency p99 | ms | 0.363 | 0.363 | 0.363 | 1 |
| program_by_id | logical_write_bytes | bytes | 1383568 | 1383568 | 1383568 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3043.357 | 3043.357 | 3043.357 | 1 |
| programs_all | cpu_ms | ms | 66370 | 66370 | 66370 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 89.644 | 89.644 | 89.644 | 1 |
| programs_all | latency p50 | ms | 62.449 | 62.449 | 62.449 | 1 |
| programs_all | latency p95 | ms | 76.177 | 76.177 | 76.177 | 1 |
| programs_all | latency p99 | ms | 80.105 | 80.105 | 80.105 | 1 |
| programs_all | logical_write_bytes | bytes | 20531837592 | 20531837592 | 20531837592 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.106 | 15.106 | 15.106 | 1 |
| programs_by_service | cpu_ms | ms | 850 | 850 | 850 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.511 | 1.511 | 1.511 | 1 |
| programs_by_service | latency p50 | ms | 1.058 | 1.058 | 1.058 | 1 |
| programs_by_service | latency p95 | ms | 1.181 | 1.181 | 1.181 | 1 |
| programs_by_service | latency p99 | ms | 1.258 | 1.258 | 1.258 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310808280 | 310808280 | 310808280 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 921.509 | 921.509 | 921.509 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.535 | 0.535 | 0.535 | 1 |
| record_by_id | latency p50 | ms | 0.39 | 0.39 | 0.39 | 1 |
| record_by_id | latency p95 | ms | 0.433 | 0.433 | 0.433 | 1 |
| record_by_id | latency p99 | ms | 0.484 | 0.484 | 0.484 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483367 | 1483367 | 1483367 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2435.492 | 2435.492 | 2435.492 | 1 |
| records_list | cpu_ms | ms | 1450 | 1450 | 1450 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.135 | 2.135 | 2.135 | 1 |
| records_list | latency p50 | ms | 1.624 | 1.624 | 1.624 | 1 |
| records_list | latency p95 | ms | 1.69 | 1.69 | 1.69 | 1 |
| records_list | latency p99 | ms | 1.799 | 1.799 | 1.799 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 605.183 | 605.183 | 605.183 | 1 |
| schedule_add | cpu_ms | ms | 740 | 740 | 740 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 7.699 | 7.699 | 7.699 | 1 |
| schedule_add | latency p50 | ms | 1.678 | 1.678 | 1.678 | 1 |
| schedule_add | latency p95 | ms | 2.123 | 2.123 | 2.123 | 1 |
| schedule_add | latency p99 | ms | 4.639 | 4.639 | 4.639 | 1 |
| schedule_add | logical_write_bytes | bytes | 76956399 | 76956399 | 76956399 | 1 |
| schedule_add | physical_write_bytes | bytes | 82993152 | 82993152 | 82993152 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 559.276 | 559.276 | 559.276 | 1 |
| schedule_delete | cpu_ms | ms | 730 | 730 | 730 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 7.826 | 7.826 | 7.826 | 1 |
| schedule_delete | latency p50 | ms | 1.49 | 1.49 | 1.49 | 1 |
| schedule_delete | latency p95 | ms | 2.037 | 2.037 | 2.037 | 1 |
| schedule_delete | latency p99 | ms | 4.566 | 4.566 | 4.566 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70703540 | 70703540 | 70703540 | 1 |
| schedule_delete | physical_write_bytes | bytes | 78888960 | 78888960 | 78888960 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 617.308 | 617.308 | 617.308 | 1 |
| schedules_list | cpu_ms | ms | 170 | 170 | 170 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.418 | 0.418 | 0.418 | 1 |
| schedules_list | latency p50 | ms | 0.344 | 0.344 | 0.344 | 1 |
| schedules_list | latency p95 | ms | 0.38 | 0.38 | 0.38 | 1 |
| schedules_list | latency p99 | ms | 0.395 | 0.395 | 0.395 | 1 |
| schedules_list | logical_write_bytes | bytes | 13598000 | 13598000 | 13598000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2801.361 | 2801.361 | 2801.361 | 1 |
| startup | data_ready max | ms | 683.796 | 683.796 | 683.796 | 1 |
| startup | data_ready p50 | ms | 674.229 | 674.229 | 674.229 | 1 |
| startup | http_ready max | ms | 90.9 | 90.9 | 90.9 | 1 |
| startup | http_ready p50 | ms | 83.556 | 83.556 | 83.556 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 78510 | 78510 | 78510 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 242606080 | 242606080 | 242606080 | 1 |
