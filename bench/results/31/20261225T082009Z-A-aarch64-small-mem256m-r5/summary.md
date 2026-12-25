# A (aarch64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T08:20:09+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16851 | 16851 | 16851 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 170332160 | 170332160 | 170332160 | 1 |
| idle | pss | bytes | 115137536 | 115137536 | 115137536 | 1 |
| idle | rss | bytes | 116813824 | 116813824 | 116813824 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.496 | 0.496 | 0.496 | 1 |
| program_by_id | latency p50 | ms | 0.299 | 0.299 | 0.299 | 1 |
| program_by_id | latency p95 | ms | 0.344 | 0.344 | 0.344 | 1 |
| program_by_id | latency p99 | ms | 0.394 | 0.394 | 0.394 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364495 | 1364495 | 1364495 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3074.047 | 3074.047 | 3074.047 | 1 |
| programs_all | cpu_ms | ms | 61530 | 61530 | 61530 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 75.959 | 75.959 | 75.959 | 1 |
| programs_all | latency p50 | ms | 58.996 | 58.996 | 58.996 | 1 |
| programs_all | latency p95 | ms | 66.692 | 66.692 | 66.692 | 1 |
| programs_all | latency p99 | ms | 69.62 | 69.62 | 69.62 | 1 |
| programs_all | logical_write_bytes | bytes | 20531746992 | 20531746992 | 20531746992 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 16.876 | 16.876 | 16.876 | 1 |
| programs_by_service | cpu_ms | ms | 890 | 890 | 890 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.407 | 1.407 | 1.407 | 1 |
| programs_by_service | latency p50 | ms | 1.093 | 1.093 | 1.093 | 1 |
| programs_by_service | latency p95 | ms | 1.267 | 1.267 | 1.267 | 1 |
| programs_by_service | latency p99 | ms | 1.351 | 1.351 | 1.351 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068411 | 311068411 | 311068411 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 882.76 | 882.76 | 882.76 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.635 | 0.635 | 0.635 | 1 |
| record_by_id | latency p50 | ms | 0.442 | 0.442 | 0.442 | 1 |
| record_by_id | latency p95 | ms | 0.521 | 0.521 | 0.521 | 1 |
| record_by_id | latency p99 | ms | 0.546 | 0.546 | 0.546 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484040 | 1484040 | 1484040 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2091.29 | 2091.29 | 2091.29 | 1 |
| records_list | cpu_ms | ms | 4970 | 4970 | 4970 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 6.282 | 6.282 | 6.282 | 1 |
| records_list | latency p50 | ms | 5.393 | 5.393 | 5.393 | 1 |
| records_list | latency p95 | ms | 5.656 | 5.656 | 5.656 | 1 |
| records_list | latency p99 | ms | 5.754 | 5.754 | 5.754 | 1 |
| records_list | logical_write_bytes | bytes | 129047912 | 129047912 | 129047912 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 183.523 | 183.523 | 183.523 | 1 |
| schedule_add | cpu_ms | ms | 2630 | 2630 | 2630 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.919 | 9.919 | 9.919 | 1 |
| schedule_add | latency p50 | ms | 3.832 | 3.832 | 3.832 | 1 |
| schedule_add | latency p95 | ms | 5.872 | 5.872 | 5.872 | 1 |
| schedule_add | latency p99 | ms | 8.132 | 8.132 | 8.132 | 1 |
| schedule_add | logical_write_bytes | bytes | 1012707834 | 1012707834 | 1012707834 | 1 |
| schedule_add | physical_write_bytes | bytes | 1013166080 | 1013166080 | 1013166080 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 247.058 | 247.058 | 247.058 | 1 |
| schedule_delete | cpu_ms | ms | 2710 | 2710 | 2710 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.754 | 10.754 | 10.754 | 1 |
| schedule_delete | latency p50 | ms | 3.747 | 3.747 | 3.747 | 1 |
| schedule_delete | latency p95 | ms | 5.807 | 5.807 | 5.807 | 1 |
| schedule_delete | latency p99 | ms | 8.369 | 8.369 | 8.369 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1019565661 | 1019565661 | 1019565661 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1021640704 | 1021640704 | 1021640704 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 258.02 | 258.02 | 258.02 | 1 |
| schedules_list | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.603 | 0.603 | 0.603 | 1 |
| schedules_list | latency p50 | ms | 0.367 | 0.367 | 0.367 | 1 |
| schedules_list | latency p95 | ms | 0.41 | 0.41 | 0.41 | 1 |
| schedules_list | latency p99 | ms | 0.455 | 0.455 | 0.455 | 1 |
| schedules_list | logical_write_bytes | bytes | 14324000 | 14324000 | 14324000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2552.149 | 2552.149 | 2552.149 | 1 |
| startup | data_ready max | ms | 579.054 | 579.054 | 579.054 | 1 |
| startup | data_ready p50 | ms | 574.291 | 574.291 | 574.291 | 1 |
| startup | http_ready max | ms | 76.476 | 76.476 | 76.476 | 1 |
| startup | http_ready p50 | ms | 70.409 | 70.409 | 70.409 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 80610 | 80610 | 80610 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 234012672 | 234012672 | 234012672 | 1 |
