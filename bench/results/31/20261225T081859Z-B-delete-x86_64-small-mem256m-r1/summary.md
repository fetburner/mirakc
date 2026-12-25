# B-delete (x86_64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:18:59+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2961408 | 2961408 | 2961408 | 1 |
| idle | cgroup_current | bytes | 166912000 | 166912000 | 166912000 | 1 |
| idle | pss | bytes | 111708160 | 111708160 | 111708160 | 1 |
| idle | rss | bytes | 114221056 | 114221056 | 114221056 | 1 |
| program_by_id | cpu_ms | ms | 80 | 80 | 80 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.263 | 0.263 | 0.263 | 1 |
| program_by_id | latency p50 | ms | 0.191 | 0.191 | 0.191 | 1 |
| program_by_id | latency p95 | ms | 0.244 | 0.244 | 0.244 | 1 |
| program_by_id | latency p99 | ms | 0.254 | 0.254 | 0.254 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364495 | 1364495 | 1364495 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 4683.032 | 4683.032 | 4683.032 | 1 |
| programs_all | cpu_ms | ms | 56560 | 56560 | 56560 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 74.642 | 74.642 | 74.642 | 1 |
| programs_all | latency p50 | ms | 53.481 | 53.481 | 53.481 | 1 |
| programs_all | latency p95 | ms | 65.129 | 65.129 | 65.129 | 1 |
| programs_all | latency p99 | ms | 67.798 | 67.798 | 67.798 | 1 |
| programs_all | logical_write_bytes | bytes | 20531819040 | 20531819040 | 20531819040 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.823 | 17.823 | 17.823 | 1 |
| programs_by_service | cpu_ms | ms | 670 | 670 | 670 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.042 | 1.042 | 1.042 | 1 |
| programs_by_service | latency p50 | ms | 0.809 | 0.809 | 0.809 | 1 |
| programs_by_service | latency p95 | ms | 0.918 | 0.918 | 0.918 | 1 |
| programs_by_service | latency p99 | ms | 0.962 | 0.962 | 0.962 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068411 | 311068411 | 311068411 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1206.679 | 1206.679 | 1206.679 | 1 |
| record_by_id | cpu_ms | ms | 170 | 170 | 170 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.362 | 0.362 | 0.362 | 1 |
| record_by_id | latency p50 | ms | 0.288 | 0.288 | 0.288 | 1 |
| record_by_id | latency p95 | ms | 0.333 | 0.333 | 0.333 | 1 |
| record_by_id | latency p99 | ms | 0.34 | 0.34 | 0.34 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484048 | 1484048 | 1484048 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3237.864 | 3237.864 | 3237.864 | 1 |
| records_list | cpu_ms | ms | 1150 | 1150 | 1150 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.641 | 1.641 | 1.641 | 1 |
| records_list | latency p50 | ms | 1.267 | 1.267 | 1.267 | 1 |
| records_list | latency p95 | ms | 1.32 | 1.32 | 1.32 | 1 |
| records_list | latency p99 | ms | 1.337 | 1.337 | 1.337 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 775.092 | 775.092 | 775.092 | 1 |
| schedule_add | cpu_ms | ms | 570 | 570 | 570 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 14.613 | 14.613 | 14.613 | 1 |
| schedule_add | latency p50 | ms | 1.343 | 1.343 | 1.343 | 1 |
| schedule_add | latency p95 | ms | 1.536 | 1.536 | 1.536 | 1 |
| schedule_add | latency p99 | ms | 3.548 | 3.548 | 3.548 | 1 |
| schedule_add | logical_write_bytes | bytes | 76492836 | 76492836 | 76492836 | 1 |
| schedule_add | physical_write_bytes | bytes | 82542592 | 82542592 | 82542592 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 695.036 | 695.036 | 695.036 | 1 |
| schedule_delete | cpu_ms | ms | 540 | 540 | 540 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 93.133 | 93.133 | 93.133 | 1 |
| schedule_delete | latency p50 | ms | 1.197 | 1.197 | 1.197 | 1 |
| schedule_delete | latency p95 | ms | 1.366 | 1.366 | 1.366 | 1 |
| schedule_delete | latency p99 | ms | 2.33 | 2.33 | 2.33 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70465796 | 70465796 | 70465796 | 1 |
| schedule_delete | physical_write_bytes | bytes | 78651392 | 78651392 | 78651392 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 725.725 | 725.725 | 725.725 | 1 |
| schedules_list | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.277 | 0.277 | 0.277 | 1 |
| schedules_list | latency p50 | ms | 0.204 | 0.204 | 0.204 | 1 |
| schedules_list | latency p95 | ms | 0.23 | 0.23 | 0.23 | 1 |
| schedules_list | latency p99 | ms | 0.243 | 0.243 | 0.243 | 1 |
| schedules_list | logical_write_bytes | bytes | 15399000 | 15399000 | 15399000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4527.777 | 4527.777 | 4527.777 | 1 |
| startup | data_ready max | ms | 730.159 | 730.159 | 730.159 | 1 |
| startup | data_ready p50 | ms | 535.171 | 535.171 | 535.171 | 1 |
| startup | http_ready max | ms | 76.244 | 76.244 | 76.244 | 1 |
| startup | http_ready p50 | ms | 67.855 | 67.855 | 67.855 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 65760 | 65760 | 65760 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 232284160 | 232284160 | 232284160 | 1 |
