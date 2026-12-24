# A (x86_64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:11:56+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16650 | 16650 | 16650 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 175616000 | 175616000 | 175616000 | 1 |
| idle | pss | bytes | 120157184 | 120157184 | 120157184 | 1 |
| idle | rss | bytes | 122544128 | 122544128 | 122544128 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.491 | 0.491 | 0.491 | 1 |
| program_by_id | latency p50 | ms | 0.257 | 0.257 | 0.257 | 1 |
| program_by_id | latency p95 | ms | 0.324 | 0.324 | 0.324 | 1 |
| program_by_id | latency p99 | ms | 0.335 | 0.335 | 0.335 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387667 | 1387667 | 1387667 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3469.969 | 3469.969 | 3469.969 | 1 |
| programs_all | cpu_ms | ms | 65450 | 65450 | 65450 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 87.648 | 87.648 | 87.648 | 1 |
| programs_all | latency p50 | ms | 61.84 | 61.84 | 61.84 | 1 |
| programs_all | latency p95 | ms | 78.205 | 78.205 | 78.205 | 1 |
| programs_all | latency p99 | ms | 80.732 | 80.732 | 80.732 | 1 |
| programs_all | logical_write_bytes | bytes | 20531841048 | 20531841048 | 20531841048 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.313 | 15.313 | 15.313 | 1 |
| programs_by_service | cpu_ms | ms | 840 | 840 | 840 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.657 | 1.657 | 1.657 | 1 |
| programs_by_service | latency p50 | ms | 1.031 | 1.031 | 1.031 | 1 |
| programs_by_service | latency p95 | ms | 1.161 | 1.161 | 1.161 | 1 |
| programs_by_service | latency p99 | ms | 1.253 | 1.253 | 1.253 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311004065 | 311004065 | 311004065 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 940.356 | 940.356 | 940.356 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.787 | 1.787 | 1.787 | 1 |
| record_by_id | latency p50 | ms | 0.354 | 0.354 | 0.354 | 1 |
| record_by_id | latency p95 | ms | 0.406 | 0.406 | 0.406 | 1 |
| record_by_id | latency p99 | ms | 0.436 | 0.436 | 0.436 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477101 | 1477101 | 1477101 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2624.764 | 2624.764 | 2624.764 | 1 |
| records_list | cpu_ms | ms | 6270 | 6270 | 6270 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 7.382 | 7.382 | 7.382 | 1 |
| records_list | latency p50 | ms | 6.339 | 6.339 | 6.339 | 1 |
| records_list | latency p95 | ms | 6.755 | 6.755 | 6.755 | 1 |
| records_list | latency p99 | ms | 7.117 | 7.117 | 7.117 | 1 |
| records_list | logical_write_bytes | bytes | 129047928 | 129047928 | 129047928 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 162.476 | 162.476 | 162.476 | 1 |
| schedule_add | cpu_ms | ms | 1900 | 1900 | 1900 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 7.249 | 7.249 | 7.249 | 1 |
| schedule_add | latency p50 | ms | 2.507 | 2.507 | 2.507 | 1 |
| schedule_add | latency p95 | ms | 4.007 | 4.007 | 4.007 | 1 |
| schedule_add | latency p99 | ms | 4.558 | 4.558 | 4.558 | 1 |
| schedule_add | logical_write_bytes | bytes | 1001837047 | 1001837047 | 1001837047 | 1 |
| schedule_add | physical_write_bytes | bytes | 1002332160 | 1002332160 | 1002332160 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 375.035 | 375.035 | 375.035 | 1 |
| schedule_delete | cpu_ms | ms | 1750 | 1750 | 1750 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.159 | 10.159 | 10.159 | 1 |
| schedule_delete | latency p50 | ms | 2.225 | 2.225 | 2.225 | 1 |
| schedule_delete | latency p95 | ms | 3.68 | 3.68 | 3.68 | 1 |
| schedule_delete | latency p99 | ms | 4.807 | 4.807 | 4.807 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1008507871 | 1008507871 | 1008507871 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1010593792 | 1010593792 | 1010593792 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 428.095 | 428.095 | 428.095 | 1 |
| schedules_list | cpu_ms | ms | 130 | 130 | 130 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.444 | 0.444 | 0.444 | 1 |
| schedules_list | latency p50 | ms | 0.298 | 0.298 | 0.298 | 1 |
| schedules_list | latency p95 | ms | 0.331 | 0.331 | 0.331 | 1 |
| schedules_list | latency p99 | ms | 0.36 | 0.36 | 0.36 | 1 |
| schedules_list | logical_write_bytes | bytes | 14034000 | 14034000 | 14034000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3122.584 | 3122.584 | 3122.584 | 1 |
| startup | data_ready max | ms | 713.496 | 713.496 | 713.496 | 1 |
| startup | data_ready p50 | ms | 690.216 | 690.216 | 690.216 | 1 |
| startup | http_ready max | ms | 59.421 | 59.421 | 59.421 | 1 |
| startup | http_ready p50 | ms | 55.874 | 55.874 | 55.874 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 85140 | 85140 | 85140 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 240750592 | 240750592 | 240750592 | 1 |
