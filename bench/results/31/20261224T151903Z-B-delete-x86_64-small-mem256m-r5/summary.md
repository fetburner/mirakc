# B-delete (x86_64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:19:03+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2916352 | 2916352 | 2916352 | 1 |
| idle | cgroup_current | bytes | 170266624 | 170266624 | 170266624 | 1 |
| idle | pss | bytes | 114819072 | 114819072 | 114819072 | 1 |
| idle | rss | bytes | 117252096 | 117252096 | 117252096 | 1 |
| program_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.374 | 0.374 | 0.374 | 1 |
| program_by_id | latency p50 | ms | 0.3 | 0.3 | 0.3 | 1 |
| program_by_id | latency p95 | ms | 0.332 | 0.332 | 0.332 | 1 |
| program_by_id | latency p99 | ms | 0.343 | 0.343 | 0.343 | 1 |
| program_by_id | logical_write_bytes | bytes | 1386901 | 1386901 | 1386901 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3192.71 | 3192.71 | 3192.71 | 1 |
| programs_all | cpu_ms | ms | 66590 | 66590 | 66590 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 81.731 | 81.731 | 81.731 | 1 |
| programs_all | latency p50 | ms | 63.255 | 63.255 | 63.255 | 1 |
| programs_all | latency p95 | ms | 76.266 | 76.266 | 76.266 | 1 |
| programs_all | latency p99 | ms | 79.648 | 79.648 | 79.648 | 1 |
| programs_all | logical_write_bytes | bytes | 20531842648 | 20531842648 | 20531842648 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.091 | 15.091 | 15.091 | 1 |
| programs_by_service | cpu_ms | ms | 860 | 860 | 860 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.613 | 1.613 | 1.613 | 1 |
| programs_by_service | latency p50 | ms | 1.058 | 1.058 | 1.058 | 1 |
| programs_by_service | latency p95 | ms | 1.191 | 1.191 | 1.191 | 1 |
| programs_by_service | latency p99 | ms | 1.271 | 1.271 | 1.271 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311184030 | 311184030 | 311184030 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 917.8 | 917.8 | 917.8 | 1 |
| record_by_id | cpu_ms | ms | 240 | 240 | 240 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 3.248 | 3.248 | 3.248 | 1 |
| record_by_id | latency p50 | ms | 0.377 | 0.377 | 0.377 | 1 |
| record_by_id | latency p95 | ms | 0.429 | 0.429 | 0.429 | 1 |
| record_by_id | latency p99 | ms | 0.448 | 0.448 | 0.448 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477595 | 1477595 | 1477595 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2474.379 | 2474.379 | 2474.379 | 1 |
| records_list | cpu_ms | ms | 1400 | 1400 | 1400 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.197 | 2.197 | 2.197 | 1 |
| records_list | latency p50 | ms | 1.557 | 1.557 | 1.557 | 1 |
| records_list | latency p95 | ms | 1.621 | 1.621 | 1.621 | 1 |
| records_list | latency p99 | ms | 1.683 | 1.683 | 1.683 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 630.348 | 630.348 | 630.348 | 1 |
| schedule_add | cpu_ms | ms | 770 | 770 | 770 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 6.986 | 6.986 | 6.986 | 1 |
| schedule_add | latency p50 | ms | 1.649 | 1.649 | 1.649 | 1 |
| schedule_add | latency p95 | ms | 2.004 | 2.004 | 2.004 | 1 |
| schedule_add | latency p99 | ms | 3.855 | 3.855 | 3.855 | 1 |
| schedule_add | logical_write_bytes | bytes | 76598205 | 76598205 | 76598205 | 1 |
| schedule_add | physical_write_bytes | bytes | 82665472 | 82665472 | 82665472 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 574.44 | 574.44 | 574.44 | 1 |
| schedule_delete | cpu_ms | ms | 710 | 710 | 710 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.098 | 5.098 | 5.098 | 1 |
| schedule_delete | latency p50 | ms | 1.505 | 1.505 | 1.505 | 1 |
| schedule_delete | latency p95 | ms | 1.922 | 1.922 | 1.922 | 1 |
| schedule_delete | latency p99 | ms | 3.792 | 3.792 | 3.792 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70933348 | 70933348 | 70933348 | 1 |
| schedule_delete | physical_write_bytes | bytes | 79118336 | 79118336 | 79118336 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 622.732 | 622.732 | 622.732 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.507 | 0.507 | 0.507 | 1 |
| schedules_list | latency p50 | ms | 0.337 | 0.337 | 0.337 | 1 |
| schedules_list | latency p95 | ms | 0.385 | 0.385 | 0.385 | 1 |
| schedules_list | latency p99 | ms | 0.405 | 0.405 | 0.405 | 1 |
| schedules_list | logical_write_bytes | bytes | 14034000 | 14034000 | 14034000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2835.267 | 2835.267 | 2835.267 | 1 |
| startup | data_ready max | ms | 661.81 | 661.81 | 661.81 | 1 |
| startup | data_ready p50 | ms | 647.113 | 647.113 | 647.113 | 1 |
| startup | http_ready max | ms | 76.29 | 76.29 | 76.29 | 1 |
| startup | http_ready p50 | ms | 68.171 | 68.171 | 68.171 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 78280 | 78280 | 78280 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 231923712 | 231923712 | 231923712 | 1 |
