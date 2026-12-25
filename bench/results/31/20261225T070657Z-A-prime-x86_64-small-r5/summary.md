# A-prime (x86_64-small-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:06:57+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15744 | 15744 | 15744 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 160419840 | 160419840 | 160419840 | 1 |
| idle | pss | bytes | 104727552 | 104727552 | 104727552 | 1 |
| idle | rss | bytes | 107151360 | 107151360 | 107151360 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.382 | 0.382 | 0.382 | 1 |
| program_by_id | latency p50 | ms | 0.144 | 0.144 | 0.144 | 1 |
| program_by_id | latency p95 | ms | 0.219 | 0.219 | 0.219 | 1 |
| program_by_id | latency p99 | ms | 0.255 | 0.255 | 0.255 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377323 | 1377323 | 1377323 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6027.942 | 6027.942 | 6027.942 | 1 |
| programs_all | cpu_ms | ms | 63660 | 63660 | 63660 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 81.384 | 81.384 | 81.384 | 1 |
| programs_all | latency p50 | ms | 60.853 | 60.853 | 60.853 | 1 |
| programs_all | latency p95 | ms | 73.534 | 73.534 | 73.534 | 1 |
| programs_all | latency p99 | ms | 77.441 | 77.441 | 77.441 | 1 |
| programs_all | logical_write_bytes | bytes | 20531859344 | 20531859344 | 20531859344 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.486 | 15.486 | 15.486 | 1 |
| programs_by_service | cpu_ms | ms | 760 | 760 | 760 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.855 | 2.855 | 2.855 | 1 |
| programs_by_service | latency p50 | ms | 0.919 | 0.919 | 0.919 | 1 |
| programs_by_service | latency p95 | ms | 1.044 | 1.044 | 1.044 | 1 |
| programs_by_service | latency p99 | ms | 1.09 | 1.09 | 1.09 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310745848 | 310745848 | 310745848 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1065.389 | 1065.389 | 1065.389 | 1 |
| record_by_id | cpu_ms | ms | 150 | 150 | 150 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.454 | 0.454 | 0.454 | 1 |
| record_by_id | latency p50 | ms | 0.288 | 0.288 | 0.288 | 1 |
| record_by_id | latency p95 | ms | 0.342 | 0.342 | 0.342 | 1 |
| record_by_id | latency p99 | ms | 0.402 | 0.402 | 0.402 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485275 | 1485275 | 1485275 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3307.739 | 3307.739 | 3307.739 | 1 |
| records_list | cpu_ms | ms | 1630 | 1630 | 1630 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 3.266 | 3.266 | 3.266 | 1 |
| records_list | latency p50 | ms | 1.832 | 1.832 | 1.832 | 1 |
| records_list | latency p95 | ms | 1.904 | 1.904 | 1.904 | 1 |
| records_list | latency p99 | ms | 1.959 | 1.959 | 1.959 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 543.179 | 543.179 | 543.179 | 1 |
| schedule_add | cpu_ms | ms | 2050 | 2050 | 2050 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 13.822 | 13.822 | 13.822 | 1 |
| schedule_add | latency p50 | ms | 5.97 | 5.97 | 5.97 | 1 |
| schedule_add | latency p95 | ms | 10.673 | 10.673 | 10.673 | 1 |
| schedule_add | latency p99 | ms | 11.293 | 11.293 | 11.293 | 1 |
| schedule_add | logical_write_bytes | bytes | 1016583798 | 1016583798 | 1016583798 | 1 |
| schedule_add | physical_write_bytes | bytes | 1017053184 | 1017053184 | 1017053184 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 162.231 | 162.231 | 162.231 | 1 |
| schedule_delete | cpu_ms | ms | 2090 | 2090 | 2090 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 13.267 | 13.267 | 13.267 | 1 |
| schedule_delete | latency p50 | ms | 5.244 | 5.244 | 5.244 | 1 |
| schedule_delete | latency p95 | ms | 10.81 | 10.81 | 10.81 | 1 |
| schedule_delete | latency p99 | ms | 11.757 | 11.757 | 11.757 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1023448818 | 1023448818 | 1023448818 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1025523712 | 1025523712 | 1025523712 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 171.73 | 171.73 | 171.73 | 1 |
| schedules_list | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.38 | 0.38 | 0.38 | 1 |
| schedules_list | latency p50 | ms | 0.168 | 0.168 | 0.168 | 1 |
| schedules_list | latency p95 | ms | 0.199 | 0.199 | 0.199 | 1 |
| schedules_list | latency p99 | ms | 0.274 | 0.274 | 0.274 | 1 |
| schedules_list | logical_write_bytes | bytes | 13139000 | 13139000 | 13139000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 5434.512 | 5434.512 | 5434.512 | 1 |
| startup | data_ready max | ms | 1463.879 | 1463.879 | 1463.879 | 1 |
| startup | data_ready p50 | ms | 1205.648 | 1205.648 | 1205.648 | 1 |
| startup | http_ready max | ms | 395.353 | 395.353 | 395.353 | 1 |
| startup | http_ready p50 | ms | 193.723 | 193.723 | 193.723 | 1 |
| whole_run | cgroup_peak | bytes | 256331776 | 256331776 | 256331776 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 77710 | 77710 | 77710 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 197730304 | 197730304 | 197730304 | 1 |
