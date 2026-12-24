# A (x86_64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T21:27:04+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17766 | 17766 | 17766 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 172834816 | 172834816 | 172834816 | 1 |
| idle | pss | bytes | 117457920 | 117457920 | 117457920 | 1 |
| idle | rss | bytes | 119881728 | 119881728 | 119881728 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.308 | 0.308 | 0.308 | 1 |
| program_by_id | latency p50 | ms | 0.136 | 0.136 | 0.136 | 1 |
| program_by_id | latency p95 | ms | 0.158 | 0.158 | 0.158 | 1 |
| program_by_id | latency p99 | ms | 0.178 | 0.178 | 0.178 | 1 |
| program_by_id | logical_write_bytes | bytes | 1383568 | 1383568 | 1383568 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6691.609 | 6691.609 | 6691.609 | 1 |
| programs_all | cpu_ms | ms | 70780 | 70780 | 70780 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 93.251 | 93.251 | 93.251 | 1 |
| programs_all | latency p50 | ms | 65.029 | 65.029 | 65.029 | 1 |
| programs_all | latency p95 | ms | 84.414 | 84.414 | 84.414 | 1 |
| programs_all | latency p99 | ms | 86.897 | 86.897 | 86.897 | 1 |
| programs_all | logical_write_bytes | bytes | 20531862192 | 20531862192 | 20531862192 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 13.945 | 13.945 | 13.945 | 1 |
| programs_by_service | cpu_ms | ms | 840 | 840 | 840 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.545 | 1.545 | 1.545 | 1 |
| programs_by_service | latency p50 | ms | 1.004 | 1.004 | 1.004 | 1 |
| programs_by_service | latency p95 | ms | 1.17 | 1.17 | 1.17 | 1 |
| programs_by_service | latency p99 | ms | 1.216 | 1.216 | 1.216 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310808280 | 310808280 | 310808280 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 964.906 | 964.906 | 964.906 | 1 |
| record_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.414 | 0.414 | 0.414 | 1 |
| record_by_id | latency p50 | ms | 0.239 | 0.239 | 0.239 | 1 |
| record_by_id | latency p95 | ms | 0.304 | 0.304 | 0.304 | 1 |
| record_by_id | latency p99 | ms | 0.32 | 0.32 | 0.32 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483367 | 1483367 | 1483367 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3841.393 | 3841.393 | 3841.393 | 1 |
| records_list | cpu_ms | ms | 5050 | 5050 | 5050 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 7.683 | 7.683 | 7.683 | 1 |
| records_list | latency p50 | ms | 5.467 | 5.467 | 5.467 | 1 |
| records_list | latency p95 | ms | 6.181 | 6.181 | 6.181 | 1 |
| records_list | latency p99 | ms | 7.227 | 7.227 | 7.227 | 1 |
| records_list | logical_write_bytes | bytes | 129046832 | 129046832 | 129046832 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 187.174 | 187.174 | 187.174 | 1 |
| schedule_add | cpu_ms | ms | 1940 | 1940 | 1940 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 12.697 | 12.697 | 12.697 | 1 |
| schedule_add | latency p50 | ms | 3.441 | 3.441 | 3.441 | 1 |
| schedule_add | latency p95 | ms | 9.861 | 9.861 | 9.861 | 1 |
| schedule_add | latency p99 | ms | 9.996 | 9.996 | 9.996 | 1 |
| schedule_add | logical_write_bytes | bytes | 997003716 | 997003716 | 997003716 | 1 |
| schedule_add | physical_write_bytes | bytes | 997535744 | 997535744 | 997535744 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 235.631 | 235.631 | 235.631 | 1 |
| schedule_delete | cpu_ms | ms | 1890 | 1890 | 1890 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 11.925 | 11.925 | 11.925 | 1 |
| schedule_delete | latency p50 | ms | 3.081 | 3.081 | 3.081 | 1 |
| schedule_delete | latency p95 | ms | 9.776 | 9.776 | 9.776 | 1 |
| schedule_delete | latency p99 | ms | 9.985 | 9.985 | 9.985 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1003593908 | 1003593908 | 1003593908 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1005711360 | 1005711360 | 1005711360 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 252.741 | 252.741 | 252.741 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.545 | 0.545 | 0.545 | 1 |
| schedules_list | latency p50 | ms | 0.17 | 0.17 | 0.17 | 1 |
| schedules_list | latency p95 | ms | 0.2 | 0.2 | 0.2 | 1 |
| schedules_list | latency p99 | ms | 0.254 | 0.254 | 0.254 | 1 |
| schedules_list | logical_write_bytes | bytes | 15120000 | 15120000 | 15120000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 5369.573 | 5369.573 | 5369.573 | 1 |
| startup | data_ready max | ms | 593.004 | 593.004 | 593.004 | 1 |
| startup | data_ready p50 | ms | 581.109 | 581.109 | 581.109 | 1 |
| startup | http_ready max | ms | 74.435 | 74.435 | 74.435 | 1 |
| startup | http_ready p50 | ms | 70.546 | 70.546 | 70.546 | 1 |
| whole_run | cgroup_peak | bytes | 259223552 | 259223552 | 259223552 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 89260 | 89260 | 89260 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 201105408 | 201105408 | 201105408 | 1 |
