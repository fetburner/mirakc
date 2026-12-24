# A (x86_64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:08:59+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16546 | 16546 | 16546 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 167493632 | 167493632 | 167493632 | 1 |
| idle | pss | bytes | 111662080 | 111662080 | 111662080 | 1 |
| idle | rss | bytes | 114114560 | 114114560 | 114114560 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.381 | 0.381 | 0.381 | 1 |
| program_by_id | latency p50 | ms | 0.234 | 0.234 | 0.234 | 1 |
| program_by_id | latency p95 | ms | 0.268 | 0.268 | 0.268 | 1 |
| program_by_id | latency p99 | ms | 0.284 | 0.284 | 0.284 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387667 | 1387667 | 1387667 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 4104.004 | 4104.004 | 4104.004 | 1 |
| programs_all | cpu_ms | ms | 67400 | 67400 | 67400 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 86.429 | 86.429 | 86.429 | 1 |
| programs_all | latency p50 | ms | 65.232 | 65.232 | 65.232 | 1 |
| programs_all | latency p95 | ms | 78.167 | 78.167 | 78.167 | 1 |
| programs_all | latency p99 | ms | 80.526 | 80.526 | 80.526 | 1 |
| programs_all | logical_write_bytes | bytes | 20531870192 | 20531870192 | 20531870192 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.525 | 14.525 | 14.525 | 1 |
| programs_by_service | cpu_ms | ms | 910 | 910 | 910 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.977 | 1.977 | 1.977 | 1 |
| programs_by_service | latency p50 | ms | 1.041 | 1.041 | 1.041 | 1 |
| programs_by_service | latency p95 | ms | 1.168 | 1.168 | 1.168 | 1 |
| programs_by_service | latency p99 | ms | 1.223 | 1.223 | 1.223 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311004065 | 311004065 | 311004065 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 936.287 | 936.287 | 936.287 | 1 |
| record_by_id | cpu_ms | ms | 170 | 170 | 170 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.406 | 0.406 | 0.406 | 1 |
| record_by_id | latency p50 | ms | 0.305 | 0.305 | 0.305 | 1 |
| record_by_id | latency p95 | ms | 0.351 | 0.351 | 0.351 | 1 |
| record_by_id | latency p99 | ms | 0.373 | 0.373 | 0.373 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477093 | 1477093 | 1477093 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3101.765 | 3101.765 | 3101.765 | 1 |
| records_list | cpu_ms | ms | 5330 | 5330 | 5330 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 7.466 | 7.466 | 7.466 | 1 |
| records_list | latency p50 | ms | 5.814 | 5.814 | 5.814 | 1 |
| records_list | latency p95 | ms | 6.504 | 6.504 | 6.504 | 1 |
| records_list | latency p99 | ms | 6.656 | 6.656 | 6.656 | 1 |
| records_list | logical_write_bytes | bytes | 129047944 | 129047944 | 129047944 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 170.889 | 170.889 | 170.889 | 1 |
| schedule_add | cpu_ms | ms | 2100 | 2100 | 2100 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.349 | 5.349 | 5.349 | 1 |
| schedule_add | latency p50 | ms | 2.809 | 2.809 | 2.809 | 1 |
| schedule_add | latency p95 | ms | 4.688 | 4.688 | 4.688 | 1 |
| schedule_add | latency p99 | ms | 5.048 | 5.048 | 5.048 | 1 |
| schedule_add | logical_write_bytes | bytes | 996522067 | 996522067 | 996522067 | 1 |
| schedule_add | physical_write_bytes | bytes | 997036032 | 997036032 | 997036032 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 350.238 | 350.238 | 350.238 | 1 |
| schedule_delete | cpu_ms | ms | 2530 | 2530 | 2530 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 6.682 | 6.682 | 6.682 | 1 |
| schedule_delete | latency p50 | ms | 3.141 | 3.141 | 3.141 | 1 |
| schedule_delete | latency p95 | ms | 5.215 | 5.215 | 5.215 | 1 |
| schedule_delete | latency p99 | ms | 5.53 | 5.53 | 5.53 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1003221368 | 1003221368 | 1003221368 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1005309952 | 1005309952 | 1005309952 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 321.206 | 321.206 | 321.206 | 1 |
| schedules_list | cpu_ms | ms | 90 | 90 | 90 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.596 | 0.596 | 0.596 | 1 |
| schedules_list | latency p50 | ms | 0.217 | 0.217 | 0.217 | 1 |
| schedules_list | latency p95 | ms | 0.297 | 0.297 | 0.297 | 1 |
| schedules_list | latency p99 | ms | 0.337 | 0.337 | 0.337 | 1 |
| schedules_list | logical_write_bytes | bytes | 13955000 | 13955000 | 13955000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4116.703 | 4116.703 | 4116.703 | 1 |
| startup | data_ready max | ms | 598.605 | 598.605 | 598.605 | 1 |
| startup | data_ready p50 | ms | 580.334 | 580.334 | 580.334 | 1 |
| startup | http_ready max | ms | 61.305 | 61.305 | 61.305 | 1 |
| startup | http_ready p50 | ms | 59.902 | 59.902 | 59.902 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 280 | 280 | 280 | 1 |
| whole_run | cpu_ms | ms | 86800 | 86800 | 86800 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 210661376 | 210661376 | 210661376 | 1 |
