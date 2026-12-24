# A-prime (x86_64-small-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T13:42:29+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 18159 | 18159 | 18159 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 169922560 | 169922560 | 169922560 | 1 |
| idle | pss | bytes | 114451456 | 114451456 | 114451456 | 1 |
| idle | rss | bytes | 116957184 | 116957184 | 116957184 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.354 | 0.354 | 0.354 | 1 |
| program_by_id | latency p50 | ms | 0.107 | 0.107 | 0.107 | 1 |
| program_by_id | latency p95 | ms | 0.14 | 0.14 | 0.14 | 1 |
| program_by_id | latency p99 | ms | 0.16 | 0.16 | 0.16 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8157.926 | 8157.926 | 8157.926 | 1 |
| programs_all | cpu_ms | ms | 47230 | 47230 | 47230 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 59.197 | 59.197 | 59.197 | 1 |
| programs_all | latency p50 | ms | 48.249 | 48.249 | 48.249 | 1 |
| programs_all | latency p95 | ms | 51.125 | 51.125 | 51.125 | 1 |
| programs_all | latency p99 | ms | 54.118 | 54.118 | 54.118 | 1 |
| programs_all | logical_write_bytes | bytes | 20531870088 | 20531870088 | 20531870088 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 20.689 | 20.689 | 20.689 | 1 |
| programs_by_service | cpu_ms | ms | 570 | 570 | 570 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.09 | 1.09 | 1.09 | 1 |
| programs_by_service | latency p50 | ms | 0.717 | 0.717 | 0.717 | 1 |
| programs_by_service | latency p95 | ms | 0.798 | 0.798 | 0.798 | 1 |
| programs_by_service | latency p99 | ms | 0.849 | 0.849 | 0.849 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890579 | 310890579 | 310890579 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1358.234 | 1358.234 | 1358.234 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.417 | 0.417 | 0.417 | 1 |
| record_by_id | latency p50 | ms | 0.174 | 0.174 | 0.174 | 1 |
| record_by_id | latency p95 | ms | 0.216 | 0.216 | 0.216 | 1 |
| record_by_id | latency p99 | ms | 0.245 | 0.245 | 0.245 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5372.216 | 5372.216 | 5372.216 | 1 |
| records_list | cpu_ms | ms | 1230 | 1230 | 1230 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.052 | 2.052 | 2.052 | 1 |
| records_list | latency p50 | ms | 1.404 | 1.404 | 1.404 | 1 |
| records_list | latency p95 | ms | 1.466 | 1.466 | 1.466 | 1 |
| records_list | latency p99 | ms | 1.546 | 1.546 | 1.546 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 708.825 | 708.825 | 708.825 | 1 |
| schedule_add | cpu_ms | ms | 1510 | 1510 | 1510 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.111 | 9.111 | 9.111 | 1 |
| schedule_add | latency p50 | ms | 1.97 | 1.97 | 1.97 | 1 |
| schedule_add | latency p95 | ms | 8.178 | 8.178 | 8.178 | 1 |
| schedule_add | latency p99 | ms | 8.495 | 8.495 | 8.495 | 1 |
| schedule_add | logical_write_bytes | bytes | 1020235503 | 1020235503 | 1020235503 | 1 |
| schedule_add | physical_write_bytes | bytes | 1020764160 | 1020764160 | 1020764160 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 257.346 | 257.346 | 257.346 | 1 |
| schedule_delete | cpu_ms | ms | 1470 | 1470 | 1470 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 7.224 | 7.224 | 7.224 | 1 |
| schedule_delete | latency p50 | ms | 3.123 | 3.123 | 3.123 | 1 |
| schedule_delete | latency p95 | ms | 6.698 | 6.698 | 6.698 | 1 |
| schedule_delete | latency p99 | ms | 7.052 | 7.052 | 7.052 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1027214289 | 1027214289 | 1027214289 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1029357568 | 1029357568 | 1029357568 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 276.788 | 276.788 | 276.788 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.243 | 0.243 | 0.243 | 1 |
| schedules_list | latency p50 | ms | 0.133 | 0.133 | 0.133 | 1 |
| schedules_list | latency p95 | ms | 0.156 | 0.156 | 0.156 | 1 |
| schedules_list | latency p99 | ms | 0.167 | 0.167 | 0.167 | 1 |
| schedules_list | logical_write_bytes | bytes | 15654000 | 15654000 | 15654000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6955.853 | 6955.853 | 6955.853 | 1 |
| startup | data_ready max | ms | 443.347 | 443.347 | 443.347 | 1 |
| startup | data_ready p50 | ms | 429.372 | 429.372 | 429.372 | 1 |
| startup | http_ready max | ms | 65.674 | 65.674 | 65.674 | 1 |
| startup | http_ready p50 | ms | 58.195 | 58.195 | 58.195 | 1 |
| whole_run | cgroup_peak | bytes | 294289408 | 294289408 | 294289408 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 200 | 200 | 200 | 1 |
| whole_run | cpu_ms | ms | 57750 | 57750 | 57750 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 235999232 | 235999232 | 235999232 | 1 |
