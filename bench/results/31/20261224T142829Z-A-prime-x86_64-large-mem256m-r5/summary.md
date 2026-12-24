# A-prime (x86_64-large-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T14:28:29+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1598484 | 1598484 | 1598484 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 243441664 | 243441664 | 243441664 | 1 |
| idle | pss | bytes | 155122688 | 155122688 | 155122688 | 1 |
| idle | rss | bytes | 157417472 | 157417472 | 157417472 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 4.646 | 4.646 | 4.646 | 1 |
| program_by_id | latency p50 | ms | 0.256 | 0.256 | 0.256 | 1 |
| program_by_id | latency p95 | ms | 0.315 | 0.315 | 0.315 | 1 |
| program_by_id | latency p99 | ms | 0.344 | 0.344 | 0.344 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393993 | 1393993 | 1393993 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3458.4 | 3458.4 | 3458.4 | 1 |
| programs_all | cpu_ms | ms | 64900 | 64900 | 64900 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 85.851 | 85.851 | 85.851 | 1 |
| programs_all | latency p50 | ms | 61.672 | 61.672 | 61.672 | 1 |
| programs_all | latency p95 | ms | 75.067 | 75.067 | 75.067 | 1 |
| programs_all | latency p99 | ms | 78.768 | 78.768 | 78.768 | 1 |
| programs_all | logical_write_bytes | bytes | 20531844824 | 20531844824 | 20531844824 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.377 | 15.377 | 15.377 | 1 |
| programs_by_service | cpu_ms | ms | 830 | 830 | 830 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.932 | 3.932 | 3.932 | 1 |
| programs_by_service | latency p50 | ms | 1.012 | 1.012 | 1.012 | 1 |
| programs_by_service | latency p95 | ms | 1.148 | 1.148 | 1.148 | 1 |
| programs_by_service | latency p99 | ms | 1.241 | 1.241 | 1.241 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311213670 | 311213670 | 311213670 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 955.266 | 955.266 | 955.266 | 1 |
| record_by_id | cpu_ms | ms | 250 | 250 | 250 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 2.259 | 2.259 | 2.259 | 1 |
| record_by_id | latency p50 | ms | 0.535 | 0.535 | 0.535 | 1 |
| record_by_id | latency p95 | ms | 0.613 | 0.613 | 0.613 | 1 |
| record_by_id | latency p99 | ms | 0.771 | 0.771 | 0.771 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474885 | 1474885 | 1474885 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 1780.575 | 1780.575 | 1780.575 | 1 |
| records_list | cpu_ms | ms | 604740 | 604740 | 604740 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2115.582 | 2115.582 | 2115.582 | 1 |
| records_list | latency p50 | ms | 1943.98 | 1943.98 | 1943.98 | 1 |
| records_list | latency p95 | ms | 2030.615 | 2030.615 | 2030.615 | 1 |
| records_list | latency p99 | ms | 2075.996 | 2075.996 | 2075.996 | 1 |
| records_list | logical_write_bytes | bytes | 12773830288 | 12773830288 | 12773830288 | 1 |
| records_list | physical_write_bytes | bytes | 32841728 | 32841728 | 32841728 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 0.524 | 0.524 | 0.524 | 1 |
| schedule_add | cpu_ms | ms | 4470 | 4470 | 4470 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 28.892 | 28.892 | 28.892 | 1 |
| schedule_add | latency p50 | ms | 5.63 | 5.63 | 5.63 | 1 |
| schedule_add | latency p95 | ms | 9.617 | 9.617 | 9.617 | 1 |
| schedule_add | latency p99 | ms | 22.298 | 22.298 | 22.298 | 1 |
| schedule_add | logical_write_bytes | bytes | 2591473659 | 2591473659 | 2591473659 | 1 |
| schedule_add | physical_write_bytes | bytes | 2591977472 | 2591977472 | 2591977472 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 159.523 | 159.523 | 159.523 | 1 |
| schedule_delete | cpu_ms | ms | 4670 | 4670 | 4670 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 30.573 | 30.573 | 30.573 | 1 |
| schedule_delete | latency p50 | ms | 5.626 | 5.626 | 5.626 | 1 |
| schedule_delete | latency p95 | ms | 9.252 | 9.252 | 9.252 | 1 |
| schedule_delete | latency p99 | ms | 18.2 | 18.2 | 18.2 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2756199105 | 2756199105 | 2756199105 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2758316032 | 2758316032 | 2758316032 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 165.38 | 165.38 | 165.38 | 1 |
| schedules_list | cpu_ms | ms | 3220 | 3220 | 3220 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.692 | 4.692 | 4.692 | 1 |
| schedules_list | latency p50 | ms | 3.562 | 3.562 | 3.562 | 1 |
| schedules_list | latency p95 | ms | 3.83 | 3.83 | 3.83 | 1 |
| schedules_list | latency p99 | ms | 4.047 | 4.047 | 4.047 | 1 |
| schedules_list | logical_write_bytes | bytes | 1278729000 | 1278729000 | 1278729000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 276.204 | 276.204 | 276.204 | 1 |
| startup | data_ready max | ms | 4412.71 | 4412.71 | 4412.71 | 1 |
| startup | data_ready p50 | ms | 4379.581 | 4379.581 | 4379.581 | 1 |
| startup | http_ready max | ms | 65.776 | 65.776 | 65.776 | 1 |
| startup | http_ready p50 | ms | 63.256 | 63.256 | 63.256 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 740330 | 740330 | 740330 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 247472128 | 247472128 | 247472128 | 1 |
