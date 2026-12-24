# A-prime (aarch64-small-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:03:42+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 19240 | 19240 | 19240 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 165539840 | 165539840 | 165539840 | 1 |
| idle | pss | bytes | 110242816 | 110242816 | 110242816 | 1 |
| idle | rss | bytes | 111919104 | 111919104 | 111919104 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.548 | 0.548 | 0.548 | 1 |
| program_by_id | latency p50 | ms | 0.313 | 0.313 | 0.313 | 1 |
| program_by_id | latency p95 | ms | 0.346 | 0.346 | 0.346 | 1 |
| program_by_id | latency p99 | ms | 0.378 | 0.378 | 0.378 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387667 | 1387667 | 1387667 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2949.211 | 2949.211 | 2949.211 | 1 |
| programs_all | cpu_ms | ms | 56610 | 56610 | 56610 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 63.804 | 63.804 | 63.804 | 1 |
| programs_all | latency p50 | ms | 53.806 | 53.806 | 53.806 | 1 |
| programs_all | latency p95 | ms | 59.384 | 59.384 | 59.384 | 1 |
| programs_all | latency p99 | ms | 62.032 | 62.032 | 62.032 | 1 |
| programs_all | logical_write_bytes | bytes | 20531733760 | 20531733760 | 20531733760 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.5 | 18.5 | 18.5 | 1 |
| programs_by_service | cpu_ms | ms | 860 | 860 | 860 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.306 | 1.306 | 1.306 | 1 |
| programs_by_service | latency p50 | ms | 1.06 | 1.06 | 1.06 | 1 |
| programs_by_service | latency p95 | ms | 1.207 | 1.207 | 1.207 | 1 |
| programs_by_service | latency p99 | ms | 1.251 | 1.251 | 1.251 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311004065 | 311004065 | 311004065 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 905.125 | 905.125 | 905.125 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.534 | 0.534 | 0.534 | 1 |
| record_by_id | latency p50 | ms | 0.387 | 0.387 | 0.387 | 1 |
| record_by_id | latency p95 | ms | 0.45 | 0.45 | 0.45 | 1 |
| record_by_id | latency p99 | ms | 0.476 | 0.476 | 0.476 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477101 | 1477101 | 1477101 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2401.032 | 2401.032 | 2401.032 | 1 |
| records_list | cpu_ms | ms | 1720 | 1720 | 1720 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.2 | 2.2 | 2.2 | 1 |
| records_list | latency p50 | ms | 1.967 | 1.967 | 1.967 | 1 |
| records_list | latency p95 | ms | 2.043 | 2.043 | 2.043 | 1 |
| records_list | latency p99 | ms | 2.104 | 2.104 | 2.104 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 507.817 | 507.817 | 507.817 | 1 |
| schedule_add | cpu_ms | ms | 2320 | 2320 | 2320 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.309 | 9.309 | 9.309 | 1 |
| schedule_add | latency p50 | ms | 4.937 | 4.937 | 4.937 | 1 |
| schedule_add | latency p95 | ms | 8.04 | 8.04 | 8.04 | 1 |
| schedule_add | latency p99 | ms | 8.941 | 8.941 | 8.941 | 1 |
| schedule_add | logical_write_bytes | bytes | 1003152136 | 1003152136 | 1003152136 | 1 |
| schedule_add | physical_write_bytes | bytes | 1003663360 | 1003663360 | 1003663360 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 199.502 | 199.502 | 199.502 | 1 |
| schedule_delete | cpu_ms | ms | 2310 | 2310 | 2310 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 9.728 | 9.728 | 9.728 | 1 |
| schedule_delete | latency p50 | ms | 3.998 | 3.998 | 3.998 | 1 |
| schedule_delete | latency p95 | ms | 8.038 | 8.038 | 8.038 | 1 |
| schedule_delete | latency p99 | ms | 8.961 | 8.961 | 8.961 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1010274884 | 1010274884 | 1010274884 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1012391936 | 1012391936 | 1012391936 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 219.535 | 219.535 | 219.535 | 1 |
| schedules_list | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.457 | 0.457 | 0.457 | 1 |
| schedules_list | latency p50 | ms | 0.364 | 0.364 | 0.364 | 1 |
| schedules_list | latency p95 | ms | 0.394 | 0.394 | 0.394 | 1 |
| schedules_list | latency p99 | ms | 0.408 | 0.408 | 0.408 | 1 |
| schedules_list | logical_write_bytes | bytes | 16674000 | 16674000 | 16674000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2571.562 | 2571.562 | 2571.562 | 1 |
| startup | data_ready max | ms | 1384.922 | 1384.922 | 1384.922 | 1 |
| startup | data_ready p50 | ms | 680.623 | 680.623 | 680.623 | 1 |
| startup | http_ready max | ms | 563.388 | 563.388 | 563.388 | 1 |
| startup | http_ready p50 | ms | 82.238 | 82.238 | 82.238 | 1 |
| whole_run | cgroup_peak | bytes | 264859648 | 264859648 | 264859648 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 70940 | 70940 | 70940 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 206528512 | 206528512 | 206528512 | 1 |
