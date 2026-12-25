# A-prime (aarch64-small-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T06:48:39+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15379 | 15379 | 15379 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 165896192 | 165896192 | 165896192 | 1 |
| idle | pss | bytes | 111123456 | 111123456 | 111123456 | 1 |
| idle | rss | bytes | 112799744 | 112799744 | 112799744 | 1 |
| program_by_id | cpu_ms | ms | 20 | 20 | 20 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.217 | 0.217 | 0.217 | 1 |
| program_by_id | latency p50 | ms | 0.079 | 0.079 | 0.079 | 1 |
| program_by_id | latency p95 | ms | 0.087 | 0.087 | 0.087 | 1 |
| program_by_id | latency p99 | ms | 0.106 | 0.106 | 0.106 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377243 | 1377243 | 1377243 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11722.657 | 11722.657 | 11722.657 | 1 |
| programs_all | cpu_ms | ms | 42070 | 42070 | 42070 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 52.392 | 52.392 | 52.392 | 1 |
| programs_all | latency p50 | ms | 37.75 | 37.75 | 37.75 | 1 |
| programs_all | latency p95 | ms | 49.742 | 49.742 | 49.742 | 1 |
| programs_all | latency p99 | ms | 50.446 | 50.446 | 50.446 | 1 |
| programs_all | logical_write_bytes | bytes | 20531716368 | 20531716368 | 20531716368 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 24.213 | 24.213 | 24.213 | 1 |
| programs_by_service | cpu_ms | ms | 470 | 470 | 470 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.906 | 0.906 | 0.906 | 1 |
| programs_by_service | latency p50 | ms | 0.534 | 0.534 | 0.534 | 1 |
| programs_by_service | latency p95 | ms | 0.6 | 0.6 | 0.6 | 1 |
| programs_by_service | latency p99 | ms | 0.638 | 0.638 | 0.638 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310734442 | 310734442 | 310734442 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1842.501 | 1842.501 | 1842.501 | 1 |
| record_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.227 | 0.227 | 0.227 | 1 |
| record_by_id | latency p50 | ms | 0.117 | 0.117 | 0.117 | 1 |
| record_by_id | latency p95 | ms | 0.124 | 0.124 | 0.124 | 1 |
| record_by_id | latency p99 | ms | 0.129 | 0.129 | 0.129 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485198 | 1485198 | 1485198 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 8080.939 | 8080.939 | 8080.939 | 1 |
| records_list | cpu_ms | ms | 1160 | 1160 | 1160 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.592 | 1.592 | 1.592 | 1 |
| records_list | latency p50 | ms | 1.229 | 1.229 | 1.229 | 1 |
| records_list | latency p95 | ms | 1.257 | 1.257 | 1.257 | 1 |
| records_list | latency p99 | ms | 1.311 | 1.311 | 1.311 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 808.507 | 808.507 | 808.507 | 1 |
| schedule_add | cpu_ms | ms | 1200 | 1200 | 1200 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 11.193 | 11.193 | 11.193 | 1 |
| schedule_add | latency p50 | ms | 2.416 | 2.416 | 2.416 | 1 |
| schedule_add | latency p95 | ms | 6.321 | 6.321 | 6.321 | 1 |
| schedule_add | latency p99 | ms | 7.026 | 7.026 | 7.026 | 1 |
| schedule_add | logical_write_bytes | bytes | 992726543 | 992726543 | 992726543 | 1 |
| schedule_add | physical_write_bytes | bytes | 993230848 | 993230848 | 993230848 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 337.393 | 337.393 | 337.393 | 1 |
| schedule_delete | cpu_ms | ms | 1180 | 1180 | 1180 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 11.365 | 11.365 | 11.365 | 1 |
| schedule_delete | latency p50 | ms | 2.159 | 2.159 | 2.159 | 1 |
| schedule_delete | latency p95 | ms | 7.341 | 7.341 | 7.341 | 1 |
| schedule_delete | latency p99 | ms | 7.869 | 7.869 | 7.869 | 1 |
| schedule_delete | logical_write_bytes | bytes | 999034502 | 999034502 | 999034502 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1001123840 | 1001123840 | 1001123840 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 361.214 | 361.214 | 361.214 | 1 |
| schedules_list | cpu_ms | ms | 30 | 30 | 30 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.234 | 0.234 | 0.234 | 1 |
| schedules_list | latency p50 | ms | 0.098 | 0.098 | 0.098 | 1 |
| schedules_list | latency p95 | ms | 0.105 | 0.105 | 0.105 | 1 |
| schedules_list | latency p99 | ms | 0.115 | 0.115 | 0.115 | 1 |
| schedules_list | logical_write_bytes | bytes | 12809000 | 12809000 | 12809000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9592.087 | 9592.087 | 9592.087 | 1 |
| startup | data_ready max | ms | 376.689 | 376.689 | 376.689 | 1 |
| startup | data_ready p50 | ms | 364.585 | 364.585 | 364.585 | 1 |
| startup | http_ready max | ms | 43.183 | 43.183 | 43.183 | 1 |
| startup | http_ready p50 | ms | 37.269 | 37.269 | 37.269 | 1 |
| whole_run | cgroup_peak | bytes | 259342336 | 259342336 | 259342336 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 130 | 130 | 130 | 1 |
| whole_run | cpu_ms | ms | 51080 | 51080 | 51080 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 201138176 | 201138176 | 201138176 | 1 |
