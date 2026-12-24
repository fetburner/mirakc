# A (aarch64-small-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:19:35+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17767 | 17767 | 17767 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 161525760 | 161525760 | 161525760 | 1 |
| idle | pss | bytes | 106470400 | 106470400 | 106470400 | 1 |
| idle | rss | bytes | 108142592 | 108142592 | 108142592 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.2 | 0.2 | 0.2 | 1 |
| program_by_id | latency p50 | ms | 0.079 | 0.079 | 0.079 | 1 |
| program_by_id | latency p95 | ms | 0.086 | 0.086 | 0.086 | 1 |
| program_by_id | latency p99 | ms | 0.103 | 0.103 | 0.103 | 1 |
| program_by_id | logical_write_bytes | bytes | 1391074 | 1391074 | 1391074 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11778.417 | 11778.417 | 11778.417 | 1 |
| programs_all | cpu_ms | ms | 47430 | 47430 | 47430 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 77.907 | 77.907 | 77.907 | 1 |
| programs_all | latency p50 | ms | 42.214 | 42.214 | 42.214 | 1 |
| programs_all | latency p95 | ms | 57.42 | 57.42 | 57.42 | 1 |
| programs_all | latency p99 | ms | 58.512 | 58.512 | 58.512 | 1 |
| programs_all | logical_write_bytes | bytes | 20531720000 | 20531720000 | 20531720000 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.439 | 21.439 | 21.439 | 1 |
| programs_by_service | cpu_ms | ms | 520 | 520 | 520 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.978 | 0.978 | 0.978 | 1 |
| programs_by_service | latency p50 | ms | 0.57 | 0.57 | 0.57 | 1 |
| programs_by_service | latency p95 | ms | 0.659 | 0.659 | 0.659 | 1 |
| programs_by_service | latency p99 | ms | 0.734 | 0.734 | 0.734 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310885200 | 310885200 | 310885200 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1717.464 | 1717.464 | 1717.464 | 1 |
| record_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.267 | 0.267 | 0.267 | 1 |
| record_by_id | latency p50 | ms | 0.115 | 0.115 | 0.115 | 1 |
| record_by_id | latency p95 | ms | 0.125 | 0.125 | 0.125 | 1 |
| record_by_id | latency p99 | ms | 0.139 | 0.139 | 0.139 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480271 | 1480271 | 1480271 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 8225.514 | 8225.514 | 8225.514 | 1 |
| records_list | cpu_ms | ms | 2980 | 2980 | 2980 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 4.402 | 4.402 | 4.402 | 1 |
| records_list | latency p50 | ms | 3.139 | 3.139 | 3.139 | 1 |
| records_list | latency p95 | ms | 3.35 | 3.35 | 3.35 | 1 |
| records_list | latency p99 | ms | 3.532 | 3.532 | 3.532 | 1 |
| records_list | logical_write_bytes | bytes | 129047904 | 129047904 | 129047904 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 315.588 | 315.588 | 315.588 | 1 |
| schedule_add | cpu_ms | ms | 1230 | 1230 | 1230 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.804 | 9.804 | 9.804 | 1 |
| schedule_add | latency p50 | ms | 2.144 | 2.144 | 2.144 | 1 |
| schedule_add | latency p95 | ms | 7.349 | 7.349 | 7.349 | 1 |
| schedule_add | latency p99 | ms | 7.759 | 7.759 | 7.759 | 1 |
| schedule_add | logical_write_bytes | bytes | 1003538155 | 1003538155 | 1003538155 | 1 |
| schedule_add | physical_write_bytes | bytes | 1004077056 | 1004077056 | 1004077056 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 347.827 | 347.827 | 347.827 | 1 |
| schedule_delete | cpu_ms | ms | 1220 | 1220 | 1220 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.638 | 10.638 | 10.638 | 1 |
| schedule_delete | latency p50 | ms | 1.991 | 1.991 | 1.991 | 1 |
| schedule_delete | latency p95 | ms | 7.358 | 7.358 | 7.358 | 1 |
| schedule_delete | latency p99 | ms | 7.846 | 7.846 | 7.846 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1010692386 | 1010692386 | 1010692386 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1012801536 | 1012801536 | 1012801536 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 374.83 | 374.83 | 374.83 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.208 | 0.208 | 0.208 | 1 |
| schedules_list | latency p50 | ms | 0.101 | 0.101 | 0.101 | 1 |
| schedules_list | latency p95 | ms | 0.108 | 0.108 | 0.108 | 1 |
| schedules_list | latency p99 | ms | 0.12 | 0.12 | 0.12 | 1 |
| schedules_list | logical_write_bytes | bytes | 15172000 | 15172000 | 15172000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9326.845 | 9326.845 | 9326.845 | 1 |
| startup | data_ready max | ms | 385.479 | 385.479 | 385.479 | 1 |
| startup | data_ready p50 | ms | 380.443 | 380.443 | 380.443 | 1 |
| startup | http_ready max | ms | 45.983 | 45.983 | 45.983 | 1 |
| startup | http_ready p50 | ms | 36.81 | 36.81 | 36.81 | 1 |
| whole_run | cgroup_peak | bytes | 258629632 | 258629632 | 258629632 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 140 | 140 | 140 | 1 |
| whole_run | cpu_ms | ms | 59190 | 59190 | 59190 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 199872512 | 199872512 | 199872512 | 1 |
