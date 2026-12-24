# A (x86_64-small-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:28:20+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15100 | 15100 | 15100 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 169107456 | 169107456 | 169107456 | 1 |
| idle | pss | bytes | 113396736 | 113396736 | 113396736 | 1 |
| idle | rss | bytes | 115720192 | 115720192 | 115720192 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.398 | 0.398 | 0.398 | 1 |
| program_by_id | latency p50 | ms | 0.293 | 0.293 | 0.293 | 1 |
| program_by_id | latency p95 | ms | 0.336 | 0.336 | 0.336 | 1 |
| program_by_id | latency p99 | ms | 0.354 | 0.354 | 0.354 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393184 | 1393184 | 1393184 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3263.652 | 3263.652 | 3263.652 | 1 |
| programs_all | cpu_ms | ms | 67510 | 67510 | 67510 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 86.211 | 86.211 | 86.211 | 1 |
| programs_all | latency p50 | ms | 63.672 | 63.672 | 63.672 | 1 |
| programs_all | latency p95 | ms | 77.469 | 77.469 | 77.469 | 1 |
| programs_all | latency p99 | ms | 80.969 | 80.969 | 80.969 | 1 |
| programs_all | logical_write_bytes | bytes | 20531841184 | 20531841184 | 20531841184 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.869 | 14.869 | 14.869 | 1 |
| programs_by_service | cpu_ms | ms | 920 | 920 | 920 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.918 | 1.918 | 1.918 | 1 |
| programs_by_service | latency p50 | ms | 1.109 | 1.109 | 1.109 | 1 |
| programs_by_service | latency p95 | ms | 1.254 | 1.254 | 1.254 | 1 |
| programs_by_service | latency p99 | ms | 1.314 | 1.314 | 1.314 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310827684 | 310827684 | 310827684 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 879.587 | 879.587 | 879.587 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.284 | 1.284 | 1.284 | 1 |
| record_by_id | latency p50 | ms | 0.372 | 0.372 | 0.372 | 1 |
| record_by_id | latency p95 | ms | 0.412 | 0.412 | 0.412 | 1 |
| record_by_id | latency p99 | ms | 0.443 | 0.443 | 0.443 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480298 | 1480298 | 1480298 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2550.099 | 2550.099 | 2550.099 | 1 |
| records_list | cpu_ms | ms | 6600 | 6600 | 6600 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 9.737 | 9.737 | 9.737 | 1 |
| records_list | latency p50 | ms | 6.563 | 6.563 | 6.563 | 1 |
| records_list | latency p95 | ms | 7.284 | 7.284 | 7.284 | 1 |
| records_list | latency p99 | ms | 7.662 | 7.662 | 7.662 | 1 |
| records_list | logical_write_bytes | bytes | 129047368 | 129047368 | 129047368 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 153.596 | 153.596 | 153.596 | 1 |
| schedule_add | cpu_ms | ms | 2200 | 2200 | 2200 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.179 | 8.179 | 8.179 | 1 |
| schedule_add | latency p50 | ms | 3.022 | 3.022 | 3.022 | 1 |
| schedule_add | latency p95 | ms | 4.652 | 4.652 | 4.652 | 1 |
| schedule_add | latency p99 | ms | 5.63 | 5.63 | 5.63 | 1 |
| schedule_add | logical_write_bytes | bytes | 1005483899 | 1005483899 | 1005483899 | 1 |
| schedule_add | physical_write_bytes | bytes | 1005977600 | 1005977600 | 1005977600 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 325.896 | 325.896 | 325.896 | 1 |
| schedule_delete | cpu_ms | ms | 1980 | 1980 | 1980 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 8.497 | 8.497 | 8.497 | 1 |
| schedule_delete | latency p50 | ms | 2.52 | 2.52 | 2.52 | 1 |
| schedule_delete | latency p95 | ms | 4.567 | 4.567 | 4.567 | 1 |
| schedule_delete | latency p99 | ms | 6.274 | 6.274 | 6.274 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1012006908 | 1012006908 | 1012006908 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1014104064 | 1014104064 | 1014104064 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 378.696 | 378.696 | 378.696 | 1 |
| schedules_list | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.431 | 0.431 | 0.431 | 1 |
| schedules_list | latency p50 | ms | 0.344 | 0.344 | 0.344 | 1 |
| schedules_list | latency p95 | ms | 0.377 | 0.377 | 0.377 | 1 |
| schedules_list | latency p99 | ms | 0.393 | 0.393 | 0.393 | 1 |
| schedules_list | logical_write_bytes | bytes | 12426000 | 12426000 | 12426000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2771.043 | 2771.043 | 2771.043 | 1 |
| startup | data_ready max | ms | 710.652 | 710.652 | 710.652 | 1 |
| startup | data_ready p50 | ms | 704.82 | 704.82 | 704.82 | 1 |
| startup | http_ready max | ms | 83.92 | 83.92 | 83.92 | 1 |
| startup | http_ready p50 | ms | 73.589 | 73.589 | 73.589 | 1 |
| whole_run | cgroup_peak | bytes | 287735808 | 287735808 | 287735808 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 88110 | 88110 | 88110 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 228978688 | 228978688 | 228978688 | 1 |
