# A-prime (x86_64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T14:24:53+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 18571 | 18571 | 18571 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 171606016 | 171606016 | 171606016 | 1 |
| idle | pss | bytes | 115679232 | 115679232 | 115679232 | 1 |
| idle | rss | bytes | 118116352 | 118116352 | 118116352 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.289 | 0.289 | 0.289 | 1 |
| program_by_id | latency p50 | ms | 0.109 | 0.109 | 0.109 | 1 |
| program_by_id | latency p95 | ms | 0.138 | 0.138 | 0.138 | 1 |
| program_by_id | latency p99 | ms | 0.163 | 0.163 | 0.163 | 1 |
| program_by_id | logical_write_bytes | bytes | 1374913 | 1374913 | 1374913 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8220.369 | 8220.369 | 8220.369 | 1 |
| programs_all | cpu_ms | ms | 45950 | 45950 | 45950 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 61.169 | 61.169 | 61.169 | 1 |
| programs_all | latency p50 | ms | 45.683 | 45.683 | 45.683 | 1 |
| programs_all | latency p95 | ms | 53.853 | 53.853 | 53.853 | 1 |
| programs_all | latency p99 | ms | 57.381 | 57.381 | 57.381 | 1 |
| programs_all | logical_write_bytes | bytes | 20531871400 | 20531871400 | 20531871400 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.305 | 21.305 | 21.305 | 1 |
| programs_by_service | cpu_ms | ms | 560 | 560 | 560 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 6.65 | 6.65 | 6.65 | 1 |
| programs_by_service | latency p50 | ms | 0.709 | 0.709 | 0.709 | 1 |
| programs_by_service | latency p95 | ms | 0.806 | 0.806 | 0.806 | 1 |
| programs_by_service | latency p99 | ms | 0.845 | 0.845 | 0.845 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068776 | 311068776 | 311068776 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1362.253 | 1362.253 | 1362.253 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.329 | 0.329 | 0.329 | 1 |
| record_by_id | latency p50 | ms | 0.166 | 0.166 | 0.166 | 1 |
| record_by_id | latency p95 | ms | 0.205 | 0.205 | 0.205 | 1 |
| record_by_id | latency p99 | ms | 0.226 | 0.226 | 0.226 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483971 | 1483971 | 1483971 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5556.178 | 5556.178 | 5556.178 | 1 |
| records_list | cpu_ms | ms | 1210 | 1210 | 1210 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.709 | 1.709 | 1.709 | 1 |
| records_list | latency p50 | ms | 1.378 | 1.378 | 1.378 | 1 |
| records_list | latency p95 | ms | 1.415 | 1.415 | 1.415 | 1 |
| records_list | latency p99 | ms | 1.469 | 1.469 | 1.469 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 726.838 | 726.838 | 726.838 | 1 |
| schedule_add | cpu_ms | ms | 1450 | 1450 | 1450 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 10.636 | 10.636 | 10.636 | 1 |
| schedule_add | latency p50 | ms | 1.831 | 1.831 | 1.831 | 1 |
| schedule_add | latency p95 | ms | 8.039 | 8.039 | 8.039 | 1 |
| schedule_add | latency p99 | ms | 8.513 | 8.513 | 8.513 | 1 |
| schedule_add | logical_write_bytes | bytes | 998584972 | 998584972 | 998584972 | 1 |
| schedule_add | physical_write_bytes | bytes | 999088128 | 999088128 | 999088128 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 263.51 | 263.51 | 263.51 | 1 |
| schedule_delete | cpu_ms | ms | 1410 | 1410 | 1410 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 9.254 | 9.254 | 9.254 | 1 |
| schedule_delete | latency p50 | ms | 3.028 | 3.028 | 3.028 | 1 |
| schedule_delete | latency p95 | ms | 6.551 | 6.551 | 6.551 | 1 |
| schedule_delete | latency p99 | ms | 6.916 | 6.916 | 6.916 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1005160680 | 1005160680 | 1005160680 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1007255552 | 1007255552 | 1007255552 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 283.833 | 283.833 | 283.833 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.381 | 0.381 | 0.381 | 1 |
| schedules_list | latency p50 | ms | 0.148 | 0.148 | 0.148 | 1 |
| schedules_list | latency p95 | ms | 0.189 | 0.189 | 0.189 | 1 |
| schedules_list | latency p99 | ms | 0.21 | 0.21 | 0.21 | 1 |
| schedules_list | logical_write_bytes | bytes | 15923000 | 15923000 | 15923000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6204.287 | 6204.287 | 6204.287 | 1 |
| startup | data_ready max | ms | 441.461 | 441.461 | 441.461 | 1 |
| startup | data_ready p50 | ms | 435.773 | 435.773 | 435.773 | 1 |
| startup | http_ready max | ms | 65.303 | 65.303 | 65.303 | 1 |
| startup | http_ready p50 | ms | 60.251 | 60.251 | 60.251 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 56540 | 56540 | 56540 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 213008384 | 213008384 | 213008384 | 1 |
