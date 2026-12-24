# B-wal (x86_64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:26:42+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2949120 | 2949120 | 2949120 | 1 |
| idle | cgroup_current | bytes | 166535168 | 166535168 | 166535168 | 1 |
| idle | pss | bytes | 111177728 | 111177728 | 111177728 | 1 |
| idle | rss | bytes | 113680384 | 113680384 | 113680384 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.303 | 0.303 | 0.303 | 1 |
| program_by_id | latency p50 | ms | 0.109 | 0.109 | 0.109 | 1 |
| program_by_id | latency p95 | ms | 0.146 | 0.146 | 0.146 | 1 |
| program_by_id | latency p99 | ms | 0.162 | 0.162 | 0.162 | 1 |
| program_by_id | logical_write_bytes | bytes | 1374913 | 1374913 | 1374913 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8048.354 | 8048.354 | 8048.354 | 1 |
| programs_all | cpu_ms | ms | 45660 | 45660 | 45660 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 57.237 | 57.237 | 57.237 | 1 |
| programs_all | latency p50 | ms | 45.754 | 45.754 | 45.754 | 1 |
| programs_all | latency p95 | ms | 51.389 | 51.389 | 51.389 | 1 |
| programs_all | latency p99 | ms | 54.394 | 54.394 | 54.394 | 1 |
| programs_all | logical_write_bytes | bytes | 20531872328 | 20531872328 | 20531872328 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.503 | 21.503 | 21.503 | 1 |
| programs_by_service | cpu_ms | ms | 600 | 600 | 600 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.951 | 0.951 | 0.951 | 1 |
| programs_by_service | latency p50 | ms | 0.75 | 0.75 | 0.75 | 1 |
| programs_by_service | latency p95 | ms | 0.852 | 0.852 | 0.852 | 1 |
| programs_by_service | latency p99 | ms | 0.905 | 0.905 | 0.905 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068768 | 311068768 | 311068768 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1290.332 | 1290.332 | 1290.332 | 1 |
| record_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.398 | 0.398 | 0.398 | 1 |
| record_by_id | latency p50 | ms | 0.154 | 0.154 | 0.154 | 1 |
| record_by_id | latency p95 | ms | 0.225 | 0.225 | 0.225 | 1 |
| record_by_id | latency p99 | ms | 0.24 | 0.24 | 0.24 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483971 | 1483971 | 1483971 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5683.524 | 5683.524 | 5683.524 | 1 |
| records_list | cpu_ms | ms | 840 | 840 | 840 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.397 | 1.397 | 1.397 | 1 |
| records_list | latency p50 | ms | 0.963 | 0.963 | 0.963 | 1 |
| records_list | latency p95 | ms | 1.05 | 1.05 | 1.05 | 1 |
| records_list | latency p99 | ms | 1.084 | 1.084 | 1.084 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1017.853 | 1017.853 | 1017.853 | 1 |
| schedule_add | cpu_ms | ms | 340 | 340 | 340 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 1.896 | 1.896 | 1.896 | 1 |
| schedule_add | latency p50 | ms | 0.496 | 0.496 | 0.496 | 1 |
| schedule_add | latency p95 | ms | 0.611 | 0.611 | 0.611 | 1 |
| schedule_add | latency p99 | ms | 0.652 | 0.652 | 0.652 | 1 |
| schedule_add | logical_write_bytes | bytes | 46594836 | 46594836 | 46594836 | 1 |
| schedule_add | physical_write_bytes | bytes | 49283072 | 49283072 | 49283072 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1929.162 | 1929.162 | 1929.162 | 1 |
| schedule_delete | cpu_ms | ms | 290 | 290 | 290 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.751 | 1.751 | 1.751 | 1 |
| schedule_delete | latency p50 | ms | 0.413 | 0.413 | 0.413 | 1 |
| schedule_delete | latency p95 | ms | 0.536 | 0.536 | 0.536 | 1 |
| schedule_delete | latency p99 | ms | 0.617 | 0.617 | 0.617 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39781580 | 39781580 | 39781580 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44175360 | 44175360 | 44175360 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 2271.128 | 2271.128 | 2271.128 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.314 | 0.314 | 0.314 | 1 |
| schedules_list | latency p50 | ms | 0.146 | 0.146 | 0.146 | 1 |
| schedules_list | latency p95 | ms | 0.188 | 0.188 | 0.188 | 1 |
| schedules_list | latency p99 | ms | 0.209 | 0.209 | 0.209 | 1 |
| schedules_list | logical_write_bytes | bytes | 15923000 | 15923000 | 15923000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6219.877 | 6219.877 | 6219.877 | 1 |
| startup | data_ready max | ms | 418.229 | 418.229 | 418.229 | 1 |
| startup | data_ready p50 | ms | 412.213 | 412.213 | 412.213 | 1 |
| startup | http_ready max | ms | 65.057 | 65.057 | 65.057 | 1 |
| startup | http_ready p50 | ms | 61.81 | 61.81 | 61.81 | 1 |
| whole_run | cgroup_peak | bytes | 257585152 | 257585152 | 257585152 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 200 | 200 | 200 | 1 |
| whole_run | cpu_ms | ms | 53410 | 53410 | 53410 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 199479296 | 199479296 | 199479296 | 1 |
