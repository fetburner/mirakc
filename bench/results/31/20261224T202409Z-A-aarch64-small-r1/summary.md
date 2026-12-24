# A (aarch64-small-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:24:09+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 18348 | 18348 | 18348 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 160231424 | 160231424 | 160231424 | 1 |
| idle | pss | bytes | 105065472 | 105065472 | 105065472 | 1 |
| idle | rss | bytes | 106741760 | 106741760 | 106741760 | 1 |
| program_by_id | cpu_ms | ms | 80 | 80 | 80 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.378 | 0.378 | 0.378 | 1 |
| program_by_id | latency p50 | ms | 0.272 | 0.272 | 0.272 | 1 |
| program_by_id | latency p95 | ms | 0.311 | 0.311 | 0.311 | 1 |
| program_by_id | latency p99 | ms | 0.329 | 0.329 | 0.329 | 1 |
| program_by_id | logical_write_bytes | bytes | 1391074 | 1391074 | 1391074 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3401.542 | 3401.542 | 3401.542 | 1 |
| programs_all | cpu_ms | ms | 53540 | 53540 | 53540 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 63.081 | 63.081 | 63.081 | 1 |
| programs_all | latency p50 | ms | 51.61 | 51.61 | 51.61 | 1 |
| programs_all | latency p95 | ms | 56.677 | 56.677 | 56.677 | 1 |
| programs_all | latency p99 | ms | 58.965 | 58.965 | 58.965 | 1 |
| programs_all | logical_write_bytes | bytes | 20531743960 | 20531743960 | 20531743960 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.326 | 19.326 | 19.326 | 1 |
| programs_by_service | cpu_ms | ms | 850 | 850 | 850 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.321 | 1.321 | 1.321 | 1 |
| programs_by_service | latency p50 | ms | 1.05 | 1.05 | 1.05 | 1 |
| programs_by_service | latency p95 | ms | 1.184 | 1.184 | 1.184 | 1 |
| programs_by_service | latency p99 | ms | 1.254 | 1.254 | 1.254 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310885200 | 310885200 | 310885200 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 929.381 | 929.381 | 929.381 | 1 |
| record_by_id | cpu_ms | ms | 200 | 200 | 200 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.511 | 0.511 | 0.511 | 1 |
| record_by_id | latency p50 | ms | 0.361 | 0.361 | 0.361 | 1 |
| record_by_id | latency p95 | ms | 0.402 | 0.402 | 0.402 | 1 |
| record_by_id | latency p99 | ms | 0.458 | 0.458 | 0.458 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480263 | 1480263 | 1480263 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2583.798 | 2583.798 | 2583.798 | 1 |
| records_list | cpu_ms | ms | 4340 | 4340 | 4340 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.14 | 5.14 | 5.14 | 1 |
| records_list | latency p50 | ms | 4.599 | 4.599 | 4.599 | 1 |
| records_list | latency p95 | ms | 4.851 | 4.851 | 4.851 | 1 |
| records_list | latency p99 | ms | 4.927 | 4.927 | 4.927 | 1 |
| records_list | logical_write_bytes | bytes | 129047912 | 129047912 | 129047912 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 215.504 | 215.504 | 215.504 | 1 |
| schedule_add | cpu_ms | ms | 1880 | 1880 | 1880 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.26 | 8.26 | 8.26 | 1 |
| schedule_add | latency p50 | ms | 4.058 | 4.058 | 4.058 | 1 |
| schedule_add | latency p95 | ms | 7.078 | 7.078 | 7.078 | 1 |
| schedule_add | latency p99 | ms | 8.008 | 8.008 | 8.008 | 1 |
| schedule_add | logical_write_bytes | bytes | 1009427777 | 1009427777 | 1009427777 | 1 |
| schedule_add | physical_write_bytes | bytes | 1009917952 | 1009917952 | 1009917952 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 232.167 | 232.167 | 232.167 | 1 |
| schedule_delete | cpu_ms | ms | 1880 | 1880 | 1880 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 8.698 | 8.698 | 8.698 | 1 |
| schedule_delete | latency p50 | ms | 3.983 | 3.983 | 3.983 | 1 |
| schedule_delete | latency p95 | ms | 7.052 | 7.052 | 7.052 | 1 |
| schedule_delete | latency p99 | ms | 7.989 | 7.989 | 7.989 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1016567813 | 1016567813 | 1016567813 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1018658816 | 1018658816 | 1018658816 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 247.292 | 247.292 | 247.292 | 1 |
| schedules_list | cpu_ms | ms | 130 | 130 | 130 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.434 | 0.434 | 0.434 | 1 |
| schedules_list | latency p50 | ms | 0.315 | 0.315 | 0.315 | 1 |
| schedules_list | latency p95 | ms | 0.359 | 0.359 | 0.359 | 1 |
| schedules_list | latency p99 | ms | 0.377 | 0.377 | 0.377 | 1 |
| schedules_list | logical_write_bytes | bytes | 15745000 | 15745000 | 15745000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2956.156 | 2956.156 | 2956.156 | 1 |
| startup | data_ready max | ms | 978.103 | 978.103 | 978.103 | 1 |
| startup | data_ready p50 | ms | 759.961 | 759.961 | 759.961 | 1 |
| startup | http_ready max | ms | 153.99 | 153.99 | 153.99 | 1 |
| startup | http_ready p50 | ms | 62.226 | 62.226 | 62.226 | 1 |
| whole_run | cgroup_peak | bytes | 278024192 | 278024192 | 278024192 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 69470 | 69470 | 69470 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 219414528 | 219414528 | 219414528 | 1 |
