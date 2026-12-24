# A-prime (aarch64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:41:17+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 14904 | 14904 | 14904 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 165781504 | 165781504 | 165781504 | 1 |
| idle | pss | bytes | 110820352 | 110820352 | 110820352 | 1 |
| idle | rss | bytes | 112496640 | 112496640 | 112496640 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.225 | 0.225 | 0.225 | 1 |
| program_by_id | latency p50 | ms | 0.078 | 0.078 | 0.078 | 1 |
| program_by_id | latency p95 | ms | 0.084 | 0.084 | 0.084 | 1 |
| program_by_id | latency p99 | ms | 0.096 | 0.096 | 0.096 | 1 |
| program_by_id | logical_write_bytes | bytes | 1388304 | 1388304 | 1388304 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11902.265 | 11902.265 | 11902.265 | 1 |
| programs_all | cpu_ms | ms | 47330 | 47330 | 47330 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 76.719 | 76.719 | 76.719 | 1 |
| programs_all | latency p50 | ms | 41.75 | 41.75 | 41.75 | 1 |
| programs_all | latency p95 | ms | 58.567 | 58.567 | 58.567 | 1 |
| programs_all | latency p99 | ms | 59.914 | 59.914 | 59.914 | 1 |
| programs_all | logical_write_bytes | bytes | 20531718648 | 20531718648 | 20531718648 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.461 | 21.461 | 21.461 | 1 |
| programs_by_service | cpu_ms | ms | 500 | 500 | 500 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.112 | 1.112 | 1.112 | 1 |
| programs_by_service | latency p50 | ms | 0.557 | 0.557 | 0.557 | 1 |
| programs_by_service | latency p95 | ms | 0.65 | 0.65 | 0.65 | 1 |
| programs_by_service | latency p99 | ms | 0.728 | 0.728 | 0.728 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310910924 | 310910924 | 310910924 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1757.362 | 1757.362 | 1757.362 | 1 |
| record_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.233 | 0.233 | 0.233 | 1 |
| record_by_id | latency p50 | ms | 0.113 | 0.113 | 0.113 | 1 |
| record_by_id | latency p95 | ms | 0.124 | 0.124 | 0.124 | 1 |
| record_by_id | latency p99 | ms | 0.133 | 0.133 | 0.133 | 1 |
| record_by_id | logical_write_bytes | bytes | 1481960 | 1481960 | 1481960 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 8375.794 | 8375.794 | 8375.794 | 1 |
| records_list | cpu_ms | ms | 1160 | 1160 | 1160 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.671 | 1.671 | 1.671 | 1 |
| records_list | latency p50 | ms | 1.248 | 1.248 | 1.248 | 1 |
| records_list | latency p95 | ms | 1.277 | 1.277 | 1.277 | 1 |
| records_list | latency p99 | ms | 1.416 | 1.416 | 1.416 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 799.766 | 799.766 | 799.766 | 1 |
| schedule_add | cpu_ms | ms | 1240 | 1240 | 1240 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 11.656 | 11.656 | 11.656 | 1 |
| schedule_add | latency p50 | ms | 2.222 | 2.222 | 2.222 | 1 |
| schedule_add | latency p95 | ms | 7.103 | 7.103 | 7.103 | 1 |
| schedule_add | latency p99 | ms | 7.872 | 7.872 | 7.872 | 1 |
| schedule_add | logical_write_bytes | bytes | 1006281440 | 1006281440 | 1006281440 | 1 |
| schedule_add | physical_write_bytes | bytes | 1006817280 | 1006817280 | 1006817280 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 334.828 | 334.828 | 334.828 | 1 |
| schedule_delete | cpu_ms | ms | 1230 | 1230 | 1230 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 11.125 | 11.125 | 11.125 | 1 |
| schedule_delete | latency p50 | ms | 2.174 | 2.174 | 2.174 | 1 |
| schedule_delete | latency p95 | ms | 7.288 | 7.288 | 7.288 | 1 |
| schedule_delete | latency p99 | ms | 7.758 | 7.758 | 7.758 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1013067381 | 1013067381 | 1013067381 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1015218176 | 1015218176 | 1015218176 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 358.178 | 358.178 | 358.178 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.314 | 0.314 | 0.314 | 1 |
| schedules_list | latency p50 | ms | 0.097 | 0.097 | 0.097 | 1 |
| schedules_list | latency p95 | ms | 0.103 | 0.103 | 0.103 | 1 |
| schedules_list | latency p99 | ms | 0.115 | 0.115 | 0.115 | 1 |
| schedules_list | logical_write_bytes | bytes | 12291000 | 12291000 | 12291000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9706.929 | 9706.929 | 9706.929 | 1 |
| startup | data_ready max | ms | 574.771 | 574.771 | 574.771 | 1 |
| startup | data_ready p50 | ms | 376.347 | 376.347 | 376.347 | 1 |
| startup | http_ready max | ms | 46.665 | 46.665 | 46.665 | 1 |
| startup | http_ready p50 | ms | 39.001 | 39.001 | 39.001 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 160 | 160 | 160 | 1 |
| whole_run | cpu_ms | ms | 56520 | 56520 | 56520 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 233484288 | 233484288 | 233484288 | 1 |
