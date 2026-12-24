# A-prime (x86_64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T21:39:42+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17633 | 17633 | 17633 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 171335680 | 171335680 | 171335680 | 1 |
| idle | pss | bytes | 115767296 | 115767296 | 115767296 | 1 |
| idle | rss | bytes | 118280192 | 118280192 | 118280192 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.249 | 0.249 | 0.249 | 1 |
| program_by_id | latency p50 | ms | 0.125 | 0.125 | 0.125 | 1 |
| program_by_id | latency p95 | ms | 0.185 | 0.185 | 0.185 | 1 |
| program_by_id | latency p99 | ms | 0.199 | 0.199 | 0.199 | 1 |
| program_by_id | logical_write_bytes | bytes | 1383568 | 1383568 | 1383568 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6813.122 | 6813.122 | 6813.122 | 1 |
| programs_all | cpu_ms | ms | 52030 | 52030 | 52030 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 74.453 | 74.453 | 74.453 | 1 |
| programs_all | latency p50 | ms | 47.384 | 47.384 | 47.384 | 1 |
| programs_all | latency p95 | ms | 64.518 | 64.518 | 64.518 | 1 |
| programs_all | latency p99 | ms | 68.021 | 68.021 | 68.021 | 1 |
| programs_all | logical_write_bytes | bytes | 20531700488 | 20531700488 | 20531700488 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.814 | 19.814 | 19.814 | 1 |
| programs_by_service | cpu_ms | ms | 550 | 550 | 550 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.047 | 1.047 | 1.047 | 1 |
| programs_by_service | latency p50 | ms | 0.665 | 0.665 | 0.665 | 1 |
| programs_by_service | latency p95 | ms | 0.771 | 0.771 | 0.771 | 1 |
| programs_by_service | latency p99 | ms | 0.823 | 0.823 | 0.823 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310808280 | 310808280 | 310808280 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1461.353 | 1461.353 | 1461.353 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.306 | 0.306 | 0.306 | 1 |
| record_by_id | latency p50 | ms | 0.196 | 0.196 | 0.196 | 1 |
| record_by_id | latency p95 | ms | 0.244 | 0.244 | 0.244 | 1 |
| record_by_id | latency p99 | ms | 0.261 | 0.261 | 0.261 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483367 | 1483367 | 1483367 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4769.64 | 4769.64 | 4769.64 | 1 |
| records_list | cpu_ms | ms | 1730 | 1730 | 1730 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.735 | 2.735 | 2.735 | 1 |
| records_list | latency p50 | ms | 1.814 | 1.814 | 1.814 | 1 |
| records_list | latency p95 | ms | 1.89 | 1.89 | 1.89 | 1 |
| records_list | latency p99 | ms | 1.958 | 1.958 | 1.958 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 545.301 | 545.301 | 545.301 | 1 |
| schedule_add | cpu_ms | ms | 1270 | 1270 | 1270 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 12.824 | 12.824 | 12.824 | 1 |
| schedule_add | latency p50 | ms | 5.29 | 5.29 | 5.29 | 1 |
| schedule_add | latency p95 | ms | 8.879 | 8.879 | 8.879 | 1 |
| schedule_add | latency p99 | ms | 9.736 | 9.736 | 9.736 | 1 |
| schedule_add | logical_write_bytes | bytes | 1016577629 | 1016577629 | 1016577629 | 1 |
| schedule_add | physical_write_bytes | bytes | 1017069568 | 1017069568 | 1017069568 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 187.833 | 187.833 | 187.833 | 1 |
| schedule_delete | cpu_ms | ms | 1240 | 1240 | 1240 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 14.05 | 14.05 | 14.05 | 1 |
| schedule_delete | latency p50 | ms | 4.732 | 4.732 | 4.732 | 1 |
| schedule_delete | latency p95 | ms | 8.664 | 8.664 | 8.664 | 1 |
| schedule_delete | latency p99 | ms | 11.361 | 11.361 | 11.361 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1023464665 | 1023464665 | 1023464665 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1025581056 | 1025581056 | 1025581056 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 206.723 | 206.723 | 206.723 | 1 |
| schedules_list | cpu_ms | ms | 90 | 90 | 90 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.305 | 0.305 | 0.305 | 1 |
| schedules_list | latency p50 | ms | 0.201 | 0.201 | 0.201 | 1 |
| schedules_list | latency p95 | ms | 0.227 | 0.227 | 0.227 | 1 |
| schedules_list | latency p99 | ms | 0.238 | 0.238 | 0.238 | 1 |
| schedules_list | logical_write_bytes | bytes | 15056000 | 15056000 | 15056000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4726.306 | 4726.306 | 4726.306 | 1 |
| startup | data_ready max | ms | 506.477 | 506.477 | 506.477 | 1 |
| startup | data_ready p50 | ms | 482.833 | 482.833 | 482.833 | 1 |
| startup | http_ready max | ms | 66.662 | 66.662 | 66.662 | 1 |
| startup | http_ready p50 | ms | 54.284 | 54.284 | 54.284 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 230 | 230 | 230 | 1 |
| whole_run | cpu_ms | ms | 62700 | 62700 | 62700 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 232894464 | 232894464 | 232894464 | 1 |
