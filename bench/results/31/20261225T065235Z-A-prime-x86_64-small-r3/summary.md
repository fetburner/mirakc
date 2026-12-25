# A-prime (x86_64-small-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T06:52:35+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15379 | 15379 | 15379 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 171507712 | 171507712 | 171507712 | 1 |
| idle | pss | bytes | 115985408 | 115985408 | 115985408 | 1 |
| idle | rss | bytes | 118419456 | 118419456 | 118419456 | 1 |
| program_by_id | cpu_ms | ms | 80 | 80 | 80 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.225 | 0.225 | 0.225 | 1 |
| program_by_id | latency p50 | ms | 0.152 | 0.152 | 0.152 | 1 |
| program_by_id | latency p95 | ms | 0.175 | 0.175 | 0.175 | 1 |
| program_by_id | latency p99 | ms | 0.186 | 0.186 | 0.186 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377243 | 1377243 | 1377243 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6069.015 | 6069.015 | 6069.015 | 1 |
| programs_all | cpu_ms | ms | 43900 | 43900 | 43900 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 83.233 | 83.233 | 83.233 | 1 |
| programs_all | latency p50 | ms | 38.707 | 38.707 | 38.707 | 1 |
| programs_all | latency p95 | ms | 52.331 | 52.331 | 52.331 | 1 |
| programs_all | latency p99 | ms | 53.835 | 53.835 | 53.835 | 1 |
| programs_all | logical_write_bytes | bytes | 20531722632 | 20531722632 | 20531722632 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 23.455 | 23.455 | 23.455 | 1 |
| programs_by_service | cpu_ms | ms | 420 | 420 | 420 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.686 | 0.686 | 0.686 | 1 |
| programs_by_service | latency p50 | ms | 0.511 | 0.511 | 0.511 | 1 |
| programs_by_service | latency p95 | ms | 0.594 | 0.594 | 0.594 | 1 |
| programs_by_service | latency p99 | ms | 0.629 | 0.629 | 0.629 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310734442 | 310734442 | 310734442 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1905.422 | 1905.422 | 1905.422 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.271 | 0.271 | 0.271 | 1 |
| record_by_id | latency p50 | ms | 0.197 | 0.197 | 0.197 | 1 |
| record_by_id | latency p95 | ms | 0.23 | 0.23 | 0.23 | 1 |
| record_by_id | latency p99 | ms | 0.25 | 0.25 | 0.25 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485198 | 1485198 | 1485198 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4924.25 | 4924.25 | 4924.25 | 1 |
| records_list | cpu_ms | ms | 1560 | 1560 | 1560 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 3.741 | 3.741 | 3.741 | 1 |
| records_list | latency p50 | ms | 1.664 | 1.664 | 1.664 | 1 |
| records_list | latency p95 | ms | 1.721 | 1.721 | 1.721 | 1 |
| records_list | latency p99 | ms | 1.791 | 1.791 | 1.791 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 593.609 | 593.609 | 593.609 | 1 |
| schedule_add | cpu_ms | ms | 1040 | 1040 | 1040 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 13.203 | 13.203 | 13.203 | 1 |
| schedule_add | latency p50 | ms | 3.834 | 3.834 | 3.834 | 1 |
| schedule_add | latency p95 | ms | 9.736 | 9.736 | 9.736 | 1 |
| schedule_add | latency p99 | ms | 9.912 | 9.912 | 9.912 | 1 |
| schedule_add | logical_write_bytes | bytes | 1015909061 | 1015909061 | 1015909061 | 1 |
| schedule_add | physical_write_bytes | bytes | 1016377344 | 1016377344 | 1016377344 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 254.156 | 254.156 | 254.156 | 1 |
| schedule_delete | cpu_ms | ms | 1000 | 1000 | 1000 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 15.247 | 15.247 | 15.247 | 1 |
| schedule_delete | latency p50 | ms | 2.105 | 2.105 | 2.105 | 1 |
| schedule_delete | latency p95 | ms | 9.664 | 9.664 | 9.664 | 1 |
| schedule_delete | latency p99 | ms | 12.1 | 12.1 | 12.1 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1022436110 | 1022436110 | 1022436110 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1024528384 | 1024528384 | 1024528384 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 271.873 | 271.873 | 271.873 | 1 |
| schedules_list | cpu_ms | ms | 90 | 90 | 90 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.22 | 0.22 | 0.22 | 1 |
| schedules_list | latency p50 | ms | 0.177 | 0.177 | 0.177 | 1 |
| schedules_list | latency p95 | ms | 0.199 | 0.199 | 0.199 | 1 |
| schedules_list | latency p99 | ms | 0.207 | 0.207 | 0.207 | 1 |
| schedules_list | logical_write_bytes | bytes | 12809000 | 12809000 | 12809000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 5260.29 | 5260.29 | 5260.29 | 1 |
| startup | data_ready max | ms | 486.967 | 486.967 | 486.967 | 1 |
| startup | data_ready p50 | ms | 421.519 | 421.519 | 421.519 | 1 |
| startup | http_ready max | ms | 61.854 | 61.854 | 61.854 | 1 |
| startup | http_ready p50 | ms | 55.899 | 55.899 | 55.899 | 1 |
| whole_run | cgroup_peak | bytes | 290549760 | 290549760 | 290549760 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 210 | 210 | 210 | 1 |
| whole_run | cpu_ms | ms | 53310 | 53310 | 53310 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 232157184 | 232157184 | 232157184 | 1 |
