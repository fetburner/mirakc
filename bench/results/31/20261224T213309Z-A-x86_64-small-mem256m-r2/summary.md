# A (x86_64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T21:33:09+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16204 | 16204 | 16204 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 165154816 | 165154816 | 165154816 | 1 |
| idle | pss | bytes | 109550592 | 109550592 | 109550592 | 1 |
| idle | rss | bytes | 111853568 | 111853568 | 111853568 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.44 | 0.44 | 0.44 | 1 |
| program_by_id | latency p50 | ms | 0.295 | 0.295 | 0.295 | 1 |
| program_by_id | latency p95 | ms | 0.33 | 0.33 | 0.33 | 1 |
| program_by_id | latency p99 | ms | 0.349 | 0.349 | 0.349 | 1 |
| program_by_id | logical_write_bytes | bytes | 1383568 | 1383568 | 1383568 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3299.337 | 3299.337 | 3299.337 | 1 |
| programs_all | cpu_ms | ms | 65980 | 65980 | 65980 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 90.74 | 90.74 | 90.74 | 1 |
| programs_all | latency p50 | ms | 64.296 | 64.296 | 64.296 | 1 |
| programs_all | latency p95 | ms | 72.263 | 72.263 | 72.263 | 1 |
| programs_all | latency p99 | ms | 75.403 | 75.403 | 75.403 | 1 |
| programs_all | logical_write_bytes | bytes | 20531847928 | 20531847928 | 20531847928 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.219 | 15.219 | 15.219 | 1 |
| programs_by_service | cpu_ms | ms | 870 | 870 | 870 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.507 | 2.507 | 2.507 | 1 |
| programs_by_service | latency p50 | ms | 1.038 | 1.038 | 1.038 | 1 |
| programs_by_service | latency p95 | ms | 1.174 | 1.174 | 1.174 | 1 |
| programs_by_service | latency p99 | ms | 1.855 | 1.855 | 1.855 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310808280 | 310808280 | 310808280 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 924.888 | 924.888 | 924.888 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.965 | 0.965 | 0.965 | 1 |
| record_by_id | latency p50 | ms | 0.373 | 0.373 | 0.373 | 1 |
| record_by_id | latency p95 | ms | 0.407 | 0.407 | 0.407 | 1 |
| record_by_id | latency p99 | ms | 0.425 | 0.425 | 0.425 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483367 | 1483367 | 1483367 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2566.435 | 2566.435 | 2566.435 | 1 |
| records_list | cpu_ms | ms | 6340 | 6340 | 6340 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 9.326 | 9.326 | 9.326 | 1 |
| records_list | latency p50 | ms | 6.347 | 6.347 | 6.347 | 1 |
| records_list | latency p95 | ms | 6.897 | 6.897 | 6.897 | 1 |
| records_list | latency p99 | ms | 7.256 | 7.256 | 7.256 | 1 |
| records_list | logical_write_bytes | bytes | 129047856 | 129047856 | 129047856 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 160.738 | 160.738 | 160.738 | 1 |
| schedule_add | cpu_ms | ms | 1880 | 1880 | 1880 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 7.137 | 7.137 | 7.137 | 1 |
| schedule_add | latency p50 | ms | 2.61 | 2.61 | 2.61 | 1 |
| schedule_add | latency p95 | ms | 4.176 | 4.176 | 4.176 | 1 |
| schedule_add | latency p99 | ms | 4.912 | 4.912 | 4.912 | 1 |
| schedule_add | logical_write_bytes | bytes | 999997216 | 999997216 | 999997216 | 1 |
| schedule_add | physical_write_bytes | bytes | 1000493056 | 1000493056 | 1000493056 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 372.882 | 372.882 | 372.882 | 1 |
| schedule_delete | cpu_ms | ms | 1840 | 1840 | 1840 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 7.17 | 7.17 | 7.17 | 1 |
| schedule_delete | latency p50 | ms | 2.343 | 2.343 | 2.343 | 1 |
| schedule_delete | latency p95 | ms | 3.945 | 3.945 | 3.945 | 1 |
| schedule_delete | latency p99 | ms | 5.389 | 5.389 | 5.389 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1006640372 | 1006640372 | 1006640372 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1008742400 | 1008742400 | 1008742400 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 409.306 | 409.306 | 409.306 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.426 | 0.426 | 0.426 | 1 |
| schedules_list | latency p50 | ms | 0.319 | 0.319 | 0.319 | 1 |
| schedules_list | latency p95 | ms | 0.37 | 0.37 | 0.37 | 1 |
| schedules_list | latency p99 | ms | 0.388 | 0.388 | 0.388 | 1 |
| schedules_list | logical_write_bytes | bytes | 13598000 | 13598000 | 13598000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2934.541 | 2934.541 | 2934.541 | 1 |
| startup | data_ready max | ms | 727.935 | 727.935 | 727.935 | 1 |
| startup | data_ready p50 | ms | 709.783 | 709.783 | 709.783 | 1 |
| startup | http_ready max | ms | 81.549 | 81.549 | 81.549 | 1 |
| startup | http_ready p50 | ms | 74.388 | 74.388 | 74.388 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 85600 | 85600 | 85600 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 230850560 | 230850560 | 230850560 | 1 |
