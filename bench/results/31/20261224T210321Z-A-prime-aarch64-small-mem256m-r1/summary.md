# A-prime (aarch64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T21:03:21+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17174 | 17174 | 17174 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 164036608 | 164036608 | 164036608 | 1 |
| idle | pss | bytes | 109353984 | 109353984 | 109353984 | 1 |
| idle | rss | bytes | 111030272 | 111030272 | 111030272 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.461 | 0.461 | 0.461 | 1 |
| program_by_id | latency p50 | ms | 0.291 | 0.291 | 0.291 | 1 |
| program_by_id | latency p95 | ms | 0.324 | 0.324 | 0.324 | 1 |
| program_by_id | latency p99 | ms | 0.341 | 0.341 | 0.341 | 1 |
| program_by_id | logical_write_bytes | bytes | 1384457 | 1384457 | 1384457 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3188.561 | 3188.561 | 3188.561 | 1 |
| programs_all | cpu_ms | ms | 53990 | 53990 | 53990 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 59.765 | 59.765 | 59.765 | 1 |
| programs_all | latency p50 | ms | 52.094 | 52.094 | 52.094 | 1 |
| programs_all | latency p95 | ms | 56.071 | 56.071 | 56.071 | 1 |
| programs_all | latency p99 | ms | 57.59 | 57.59 | 57.59 | 1 |
| programs_all | logical_write_bytes | bytes | 20531735864 | 20531735864 | 20531735864 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.173 | 19.173 | 19.173 | 1 |
| programs_by_service | cpu_ms | ms | 810 | 810 | 810 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.182 | 1.182 | 1.182 | 1 |
| programs_by_service | latency p50 | ms | 1.003 | 1.003 | 1.003 | 1 |
| programs_by_service | latency p95 | ms | 1.118 | 1.118 | 1.118 | 1 |
| programs_by_service | latency p99 | ms | 1.156 | 1.156 | 1.156 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310998809 | 310998809 | 310998809 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 969.686 | 969.686 | 969.686 | 1 |
| record_by_id | cpu_ms | ms | 180 | 180 | 180 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.493 | 0.493 | 0.493 | 1 |
| record_by_id | latency p50 | ms | 0.354 | 0.354 | 0.354 | 1 |
| record_by_id | latency p95 | ms | 0.418 | 0.418 | 0.418 | 1 |
| record_by_id | latency p99 | ms | 0.446 | 0.446 | 0.446 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482923 | 1482923 | 1482923 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2622.861 | 2622.861 | 2622.861 | 1 |
| records_list | cpu_ms | ms | 1610 | 1610 | 1610 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.177 | 2.177 | 2.177 | 1 |
| records_list | latency p50 | ms | 1.772 | 1.772 | 1.772 | 1 |
| records_list | latency p95 | ms | 1.863 | 1.863 | 1.863 | 1 |
| records_list | latency p99 | ms | 1.963 | 1.963 | 1.963 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 553.262 | 553.262 | 553.262 | 1 |
| schedule_add | cpu_ms | ms | 1880 | 1880 | 1880 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.346 | 8.346 | 8.346 | 1 |
| schedule_add | latency p50 | ms | 4.121 | 4.121 | 4.121 | 1 |
| schedule_add | latency p95 | ms | 7.546 | 7.546 | 7.546 | 1 |
| schedule_add | latency p99 | ms | 8.056 | 8.056 | 8.056 | 1 |
| schedule_add | logical_write_bytes | bytes | 1009497885 | 1009497885 | 1009497885 | 1 |
| schedule_add | physical_write_bytes | bytes | 1009987584 | 1009987584 | 1009987584 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 223.34 | 223.34 | 223.34 | 1 |
| schedule_delete | cpu_ms | ms | 1920 | 1920 | 1920 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 23.311 | 23.311 | 23.311 | 1 |
| schedule_delete | latency p50 | ms | 3.983 | 3.983 | 3.983 | 1 |
| schedule_delete | latency p95 | ms | 7.202 | 7.202 | 7.202 | 1 |
| schedule_delete | latency p99 | ms | 8.001 | 8.001 | 8.001 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1016530860 | 1016530860 | 1016530860 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1018638336 | 1018638336 | 1018638336 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 240.908 | 240.908 | 240.908 | 1 |
| schedules_list | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.442 | 0.442 | 0.442 | 1 |
| schedules_list | latency p50 | ms | 0.346 | 0.346 | 0.346 | 1 |
| schedules_list | latency p95 | ms | 0.379 | 0.379 | 0.379 | 1 |
| schedules_list | latency p99 | ms | 0.392 | 0.392 | 0.392 | 1 |
| schedules_list | logical_write_bytes | bytes | 14551000 | 14551000 | 14551000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2712.848 | 2712.848 | 2712.848 | 1 |
| startup | data_ready max | ms | 1042.952 | 1042.952 | 1042.952 | 1 |
| startup | data_ready p50 | ms | 564.377 | 564.377 | 564.377 | 1 |
| startup | http_ready max | ms | 189.936 | 189.936 | 189.936 | 1 |
| startup | http_ready p50 | ms | 105.48 | 105.48 | 105.48 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 67140 | 67140 | 67140 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 217870336 | 217870336 | 217870336 | 1 |
