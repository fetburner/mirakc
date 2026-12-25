# A-prime (x86_64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:37:47+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 13860 | 13860 | 13860 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 165240832 | 165240832 | 165240832 | 1 |
| idle | pss | bytes | 109580288 | 109580288 | 109580288 | 1 |
| idle | rss | bytes | 112128000 | 112128000 | 112128000 | 1 |
| program_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.235 | 0.235 | 0.235 | 1 |
| program_by_id | latency p50 | ms | 0.15 | 0.15 | 0.15 | 1 |
| program_by_id | latency p95 | ms | 0.172 | 0.172 | 0.172 | 1 |
| program_by_id | latency p99 | ms | 0.189 | 0.189 | 0.189 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373218 | 1373218 | 1373218 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6440.533 | 6440.533 | 6440.533 | 1 |
| programs_all | cpu_ms | ms | 43990 | 43990 | 43990 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 91.26 | 91.26 | 91.26 | 1 |
| programs_all | latency p50 | ms | 40.037 | 40.037 | 40.037 | 1 |
| programs_all | latency p95 | ms | 49.535 | 49.535 | 49.535 | 1 |
| programs_all | latency p99 | ms | 54.445 | 54.445 | 54.445 | 1 |
| programs_all | logical_write_bytes | bytes | 20531725384 | 20531725384 | 20531725384 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 23.416 | 23.416 | 23.416 | 1 |
| programs_by_service | cpu_ms | ms | 430 | 430 | 430 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.096 | 1.096 | 1.096 | 1 |
| programs_by_service | latency p50 | ms | 0.507 | 0.507 | 0.507 | 1 |
| programs_by_service | latency p95 | ms | 0.587 | 0.587 | 0.587 | 1 |
| programs_by_service | latency p99 | ms | 0.62 | 0.62 | 0.62 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310922568 | 310922568 | 310922568 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1923.774 | 1923.774 | 1923.774 | 1 |
| record_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.241 | 0.241 | 0.241 | 1 |
| record_by_id | latency p50 | ms | 0.16 | 0.16 | 0.16 | 1 |
| record_by_id | latency p95 | ms | 0.217 | 0.217 | 0.217 | 1 |
| record_by_id | latency p99 | ms | 0.229 | 0.229 | 0.229 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484578 | 1484578 | 1484578 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5675.183 | 5675.183 | 5675.183 | 1 |
| records_list | cpu_ms | ms | 1560 | 1560 | 1560 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.896 | 1.896 | 1.896 | 1 |
| records_list | latency p50 | ms | 1.675 | 1.675 | 1.675 | 1 |
| records_list | latency p95 | ms | 1.713 | 1.713 | 1.713 | 1 |
| records_list | latency p99 | ms | 1.75 | 1.75 | 1.75 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 594.364 | 594.364 | 594.364 | 1 |
| schedule_add | cpu_ms | ms | 1030 | 1030 | 1030 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 45.781 | 45.781 | 45.781 | 1 |
| schedule_add | latency p50 | ms | 3.819 | 3.819 | 3.819 | 1 |
| schedule_add | latency p95 | ms | 9.392 | 9.392 | 9.392 | 1 |
| schedule_add | latency p99 | ms | 9.906 | 9.906 | 9.906 | 1 |
| schedule_add | logical_write_bytes | bytes | 1002534413 | 1002534413 | 1002534413 | 1 |
| schedule_add | physical_write_bytes | bytes | 1003061248 | 1003061248 | 1003061248 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 247.112 | 247.112 | 247.112 | 1 |
| schedule_delete | cpu_ms | ms | 1000 | 1000 | 1000 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 15.935 | 15.935 | 15.935 | 1 |
| schedule_delete | latency p50 | ms | 2.727 | 2.727 | 2.727 | 1 |
| schedule_delete | latency p95 | ms | 9.086 | 9.086 | 9.086 | 1 |
| schedule_delete | latency p99 | ms | 9.905 | 9.905 | 9.905 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1009466759 | 1009466759 | 1009466759 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1011576832 | 1011576832 | 1011576832 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 275.388 | 275.388 | 275.388 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.256 | 0.256 | 0.256 | 1 |
| schedules_list | latency p50 | ms | 0.131 | 0.131 | 0.131 | 1 |
| schedules_list | latency p95 | ms | 0.194 | 0.194 | 0.194 | 1 |
| schedules_list | latency p99 | ms | 0.211 | 0.211 | 0.211 | 1 |
| schedules_list | logical_write_bytes | bytes | 11251000 | 11251000 | 11251000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6378.205 | 6378.205 | 6378.205 | 1 |
| startup | data_ready max | ms | 431.129 | 431.129 | 431.129 | 1 |
| startup | data_ready p50 | ms | 424.776 | 424.776 | 424.776 | 1 |
| startup | http_ready max | ms | 62.947 | 62.947 | 62.947 | 1 |
| startup | http_ready p50 | ms | 55.342 | 55.342 | 55.342 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 200 | 200 | 200 | 1 |
| whole_run | cpu_ms | ms | 53300 | 53300 | 53300 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 229957632 | 229957632 | 229957632 | 1 |
