# A-prime (x86_64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T08:18:09+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17953 | 17953 | 17953 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 170721280 | 170721280 | 170721280 | 1 |
| idle | pss | bytes | 115232768 | 115232768 | 115232768 | 1 |
| idle | rss | bytes | 117657600 | 117657600 | 117657600 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.469 | 0.469 | 0.469 | 1 |
| program_by_id | latency p50 | ms | 0.141 | 0.141 | 0.141 | 1 |
| program_by_id | latency p95 | ms | 0.174 | 0.174 | 0.174 | 1 |
| program_by_id | latency p99 | ms | 0.212 | 0.212 | 0.212 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364495 | 1364495 | 1364495 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6351.574 | 6351.574 | 6351.574 | 1 |
| programs_all | cpu_ms | ms | 64140 | 64140 | 64140 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 85.315 | 85.315 | 85.315 | 1 |
| programs_all | latency p50 | ms | 60.076 | 60.076 | 60.076 | 1 |
| programs_all | latency p95 | ms | 76.209 | 76.209 | 76.209 | 1 |
| programs_all | latency p99 | ms | 79.488 | 79.488 | 79.488 | 1 |
| programs_all | logical_write_bytes | bytes | 20531858024 | 20531858024 | 20531858024 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.359 | 15.359 | 15.359 | 1 |
| programs_by_service | cpu_ms | ms | 750 | 750 | 750 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.165 | 1.165 | 1.165 | 1 |
| programs_by_service | latency p50 | ms | 0.871 | 0.871 | 0.871 | 1 |
| programs_by_service | latency p95 | ms | 1.016 | 1.016 | 1.016 | 1 |
| programs_by_service | latency p99 | ms | 1.084 | 1.084 | 1.084 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068411 | 311068411 | 311068411 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1104.151 | 1104.151 | 1104.151 | 1 |
| record_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.448 | 0.448 | 0.448 | 1 |
| record_by_id | latency p50 | ms | 0.214 | 0.214 | 0.214 | 1 |
| record_by_id | latency p95 | ms | 0.312 | 0.312 | 0.312 | 1 |
| record_by_id | latency p99 | ms | 0.348 | 0.348 | 0.348 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484048 | 1484048 | 1484048 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4137.623 | 4137.623 | 4137.623 | 1 |
| records_list | cpu_ms | ms | 1610 | 1610 | 1610 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 3.328 | 3.328 | 3.328 | 1 |
| records_list | latency p50 | ms | 1.758 | 1.758 | 1.758 | 1 |
| records_list | latency p95 | ms | 1.877 | 1.877 | 1.877 | 1 |
| records_list | latency p99 | ms | 1.906 | 1.906 | 1.906 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 562.534 | 562.534 | 562.534 | 1 |
| schedule_add | cpu_ms | ms | 2000 | 2000 | 2000 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 16.113 | 16.113 | 16.113 | 1 |
| schedule_add | latency p50 | ms | 6.061 | 6.061 | 6.061 | 1 |
| schedule_add | latency p95 | ms | 10.492 | 10.492 | 10.492 | 1 |
| schedule_add | latency p99 | ms | 11.302 | 11.302 | 11.302 | 1 |
| schedule_add | logical_write_bytes | bytes | 1003447369 | 1003447369 | 1003447369 | 1 |
| schedule_add | physical_write_bytes | bytes | 1003945984 | 1003945984 | 1003945984 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 161.806 | 161.806 | 161.806 | 1 |
| schedule_delete | cpu_ms | ms | 2030 | 2030 | 2030 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 17.844 | 17.844 | 17.844 | 1 |
| schedule_delete | latency p50 | ms | 5.228 | 5.228 | 5.228 | 1 |
| schedule_delete | latency p95 | ms | 10.34 | 10.34 | 10.34 | 1 |
| schedule_delete | latency p99 | ms | 11.258 | 11.258 | 11.258 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1010360321 | 1010360321 | 1010360321 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1012445184 | 1012445184 | 1012445184 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 174.348 | 174.348 | 174.348 | 1 |
| schedules_list | cpu_ms | ms | 120 | 120 | 120 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.444 | 0.444 | 0.444 | 1 |
| schedules_list | latency p50 | ms | 0.263 | 0.263 | 0.263 | 1 |
| schedules_list | latency p95 | ms | 0.306 | 0.306 | 0.306 | 1 |
| schedules_list | latency p99 | ms | 0.338 | 0.338 | 0.338 | 1 |
| schedules_list | logical_write_bytes | bytes | 15399000 | 15399000 | 15399000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3777.018 | 3777.018 | 3777.018 | 1 |
| startup | data_ready max | ms | 1556.94 | 1556.94 | 1556.94 | 1 |
| startup | data_ready p50 | ms | 1234.932 | 1234.932 | 1234.932 | 1 |
| startup | http_ready max | ms | 964.157 | 964.157 | 964.157 | 1 |
| startup | http_ready p50 | ms | 272.135 | 272.135 | 272.135 | 1 |
| whole_run | cgroup_peak | bytes | 255881216 | 255881216 | 255881216 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 78390 | 78390 | 78390 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 197697536 | 197697536 | 197697536 | 1 |
