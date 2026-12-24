# A (x86_64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:08:51+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16546 | 16546 | 16546 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 171270144 | 171270144 | 171270144 | 1 |
| idle | pss | bytes | 115595264 | 115595264 | 115595264 | 1 |
| idle | rss | bytes | 117972992 | 117972992 | 117972992 | 1 |
| program_by_id | cpu_ms | ms | 140 | 140 | 140 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.587 | 0.587 | 0.587 | 1 |
| program_by_id | latency p50 | ms | 0.305 | 0.305 | 0.305 | 1 |
| program_by_id | latency p95 | ms | 0.348 | 0.348 | 0.348 | 1 |
| program_by_id | latency p99 | ms | 0.492 | 0.492 | 0.492 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387667 | 1387667 | 1387667 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2981.996 | 2981.996 | 2981.996 | 1 |
| programs_all | cpu_ms | ms | 72040 | 72040 | 72040 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 92.822 | 92.822 | 92.822 | 1 |
| programs_all | latency p50 | ms | 68.22 | 68.22 | 68.22 | 1 |
| programs_all | latency p95 | ms | 84.205 | 84.205 | 84.205 | 1 |
| programs_all | latency p99 | ms | 88.289 | 88.289 | 88.289 | 1 |
| programs_all | logical_write_bytes | bytes | 20531850920 | 20531850920 | 20531850920 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 13.894 | 13.894 | 13.894 | 1 |
| programs_by_service | cpu_ms | ms | 900 | 900 | 900 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.759 | 3.759 | 3.759 | 1 |
| programs_by_service | latency p50 | ms | 1.072 | 1.072 | 1.072 | 1 |
| programs_by_service | latency p95 | ms | 1.223 | 1.223 | 1.223 | 1 |
| programs_by_service | latency p99 | ms | 1.348 | 1.348 | 1.348 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311004065 | 311004065 | 311004065 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 902.429 | 902.429 | 902.429 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.529 | 0.529 | 0.529 | 1 |
| record_by_id | latency p50 | ms | 0.361 | 0.361 | 0.361 | 1 |
| record_by_id | latency p95 | ms | 0.409 | 0.409 | 0.409 | 1 |
| record_by_id | latency p99 | ms | 0.45 | 0.45 | 0.45 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477101 | 1477101 | 1477101 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2605.478 | 2605.478 | 2605.478 | 1 |
| records_list | cpu_ms | ms | 6600 | 6600 | 6600 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 13.075 | 13.075 | 13.075 | 1 |
| records_list | latency p50 | ms | 6.607 | 6.607 | 6.607 | 1 |
| records_list | latency p95 | ms | 7.308 | 7.308 | 7.308 | 1 |
| records_list | latency p99 | ms | 7.862 | 7.862 | 7.862 | 1 |
| records_list | logical_write_bytes | bytes | 129047992 | 129047992 | 129047992 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 152.567 | 152.567 | 152.567 | 1 |
| schedule_add | cpu_ms | ms | 2220 | 2220 | 2220 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 7.373 | 7.373 | 7.373 | 1 |
| schedule_add | latency p50 | ms | 2.707 | 2.707 | 2.707 | 1 |
| schedule_add | latency p95 | ms | 5.362 | 5.362 | 5.362 | 1 |
| schedule_add | latency p99 | ms | 6.264 | 6.264 | 6.264 | 1 |
| schedule_add | logical_write_bytes | bytes | 996522163 | 996522163 | 996522163 | 1 |
| schedule_add | physical_write_bytes | bytes | 997036032 | 997036032 | 997036032 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 331.288 | 331.288 | 331.288 | 1 |
| schedule_delete | cpu_ms | ms | 2220 | 2220 | 2220 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 7.451 | 7.451 | 7.451 | 1 |
| schedule_delete | latency p50 | ms | 2.516 | 2.516 | 2.516 | 1 |
| schedule_delete | latency p95 | ms | 5.602 | 5.602 | 5.602 | 1 |
| schedule_delete | latency p99 | ms | 6.309 | 6.309 | 6.309 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1003219760 | 1003219760 | 1003219760 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1005309952 | 1005309952 | 1005309952 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 357.949 | 357.949 | 357.949 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.566 | 0.566 | 0.566 | 1 |
| schedules_list | latency p50 | ms | 0.303 | 0.303 | 0.303 | 1 |
| schedules_list | latency p95 | ms | 0.381 | 0.381 | 0.381 | 1 |
| schedules_list | latency p99 | ms | 0.434 | 0.434 | 0.434 | 1 |
| schedules_list | logical_write_bytes | bytes | 13955000 | 13955000 | 13955000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2978.298 | 2978.298 | 2978.298 | 1 |
| startup | data_ready max | ms | 780.181 | 780.181 | 780.181 | 1 |
| startup | data_ready p50 | ms | 735.275 | 735.275 | 735.275 | 1 |
| startup | http_ready max | ms | 65.108 | 65.108 | 65.108 | 1 |
| startup | http_ready p50 | ms | 63.565 | 63.565 | 63.565 | 1 |
| whole_run | cgroup_peak | bytes | 262410240 | 262410240 | 262410240 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 340 | 340 | 340 | 1 |
| whole_run | cpu_ms | ms | 93290 | 93290 | 93290 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 203874304 | 203874304 | 203874304 | 1 |
