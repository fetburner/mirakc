# A-prime (aarch64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:40:43+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 14904 | 14904 | 14904 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 175968256 | 175968256 | 175968256 | 1 |
| idle | pss | bytes | 121072640 | 121072640 | 121072640 | 1 |
| idle | rss | bytes | 122744832 | 122744832 | 122744832 | 1 |
| program_by_id | cpu_ms | ms | 20 | 20 | 20 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.23 | 0.23 | 0.23 | 1 |
| program_by_id | latency p50 | ms | 0.079 | 0.079 | 0.079 | 1 |
| program_by_id | latency p95 | ms | 0.085 | 0.085 | 0.085 | 1 |
| program_by_id | latency p99 | ms | 0.099 | 0.099 | 0.099 | 1 |
| program_by_id | logical_write_bytes | bytes | 1388304 | 1388304 | 1388304 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11834.408 | 11834.408 | 11834.408 | 1 |
| programs_all | cpu_ms | ms | 46530 | 46530 | 46530 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 123.689 | 123.689 | 123.689 | 1 |
| programs_all | latency p50 | ms | 41.743 | 41.743 | 41.743 | 1 |
| programs_all | latency p95 | ms | 59.998 | 59.998 | 59.998 | 1 |
| programs_all | latency p99 | ms | 60.902 | 60.902 | 60.902 | 1 |
| programs_all | logical_write_bytes | bytes | 20531693664 | 20531693664 | 20531693664 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.812 | 21.812 | 21.812 | 1 |
| programs_by_service | cpu_ms | ms | 500 | 500 | 500 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.887 | 0.887 | 0.887 | 1 |
| programs_by_service | latency p50 | ms | 0.565 | 0.565 | 0.565 | 1 |
| programs_by_service | latency p95 | ms | 0.617 | 0.617 | 0.617 | 1 |
| programs_by_service | latency p99 | ms | 0.668 | 0.668 | 0.668 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310910924 | 310910924 | 310910924 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1744.357 | 1744.357 | 1744.357 | 1 |
| record_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.275 | 0.275 | 0.275 | 1 |
| record_by_id | latency p50 | ms | 0.116 | 0.116 | 0.116 | 1 |
| record_by_id | latency p95 | ms | 0.124 | 0.124 | 0.124 | 1 |
| record_by_id | latency p99 | ms | 0.139 | 0.139 | 0.139 | 1 |
| record_by_id | logical_write_bytes | bytes | 1481960 | 1481960 | 1481960 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 8155.825 | 8155.825 | 8155.825 | 1 |
| records_list | cpu_ms | ms | 1180 | 1180 | 1180 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.669 | 1.669 | 1.669 | 1 |
| records_list | latency p50 | ms | 1.265 | 1.265 | 1.265 | 1 |
| records_list | latency p95 | ms | 1.306 | 1.306 | 1.306 | 1 |
| records_list | latency p99 | ms | 1.411 | 1.411 | 1.411 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 786.161 | 786.161 | 786.161 | 1 |
| schedule_add | cpu_ms | ms | 1390 | 1390 | 1390 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 10.695 | 10.695 | 10.695 | 1 |
| schedule_add | latency p50 | ms | 2.542 | 2.542 | 2.542 | 1 |
| schedule_add | latency p95 | ms | 6.83 | 6.83 | 6.83 | 1 |
| schedule_add | latency p99 | ms | 7.417 | 7.417 | 7.417 | 1 |
| schedule_add | logical_write_bytes | bytes | 1006280928 | 1006280928 | 1006280928 | 1 |
| schedule_add | physical_write_bytes | bytes | 1006817280 | 1006817280 | 1006817280 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 336.346 | 336.346 | 336.346 | 1 |
| schedule_delete | cpu_ms | ms | 1360 | 1360 | 1360 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 11.973 | 11.973 | 11.973 | 1 |
| schedule_delete | latency p50 | ms | 2.114 | 2.114 | 2.114 | 1 |
| schedule_delete | latency p95 | ms | 6.756 | 6.756 | 6.756 | 1 |
| schedule_delete | latency p99 | ms | 7.287 | 7.287 | 7.287 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1013067389 | 1013067389 | 1013067389 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1015218176 | 1015218176 | 1015218176 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 364.736 | 364.736 | 364.736 | 1 |
| schedules_list | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.253 | 0.253 | 0.253 | 1 |
| schedules_list | latency p50 | ms | 0.097 | 0.097 | 0.097 | 1 |
| schedules_list | latency p95 | ms | 0.103 | 0.103 | 0.103 | 1 |
| schedules_list | latency p99 | ms | 0.115 | 0.115 | 0.115 | 1 |
| schedules_list | logical_write_bytes | bytes | 12291000 | 12291000 | 12291000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9741.198 | 9741.198 | 9741.198 | 1 |
| startup | data_ready max | ms | 405.602 | 405.602 | 405.602 | 1 |
| startup | data_ready p50 | ms | 376.445 | 376.445 | 376.445 | 1 |
| startup | http_ready max | ms | 47.47 | 47.47 | 47.47 | 1 |
| startup | http_ready p50 | ms | 40.163 | 40.163 | 40.163 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 150 | 150 | 150 | 1 |
| whole_run | cpu_ms | ms | 56590 | 56590 | 56590 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 241496064 | 241496064 | 241496064 | 1 |
