# A-prime (x86_64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:11:22+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16546 | 16546 | 16546 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 172445696 | 172445696 | 172445696 | 1 |
| idle | pss | bytes | 116769792 | 116769792 | 116769792 | 1 |
| idle | rss | bytes | 119185408 | 119185408 | 119185408 | 1 |
| program_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.633 | 0.633 | 0.633 | 1 |
| program_by_id | latency p50 | ms | 0.188 | 0.188 | 0.188 | 1 |
| program_by_id | latency p95 | ms | 0.272 | 0.272 | 0.272 | 1 |
| program_by_id | latency p99 | ms | 0.289 | 0.289 | 0.289 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387667 | 1387667 | 1387667 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 4495.083 | 4495.083 | 4495.083 | 1 |
| programs_all | cpu_ms | ms | 59740 | 59740 | 59740 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 75.23 | 75.23 | 75.23 | 1 |
| programs_all | latency p50 | ms | 60.329 | 60.329 | 60.329 | 1 |
| programs_all | latency p95 | ms | 66.558 | 66.558 | 66.558 | 1 |
| programs_all | latency p99 | ms | 69.883 | 69.883 | 69.883 | 1 |
| programs_all | logical_write_bytes | bytes | 20531865856 | 20531865856 | 20531865856 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 16.439 | 16.439 | 16.439 | 1 |
| programs_by_service | cpu_ms | ms | 820 | 820 | 820 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.339 | 1.339 | 1.339 | 1 |
| programs_by_service | latency p50 | ms | 0.989 | 0.989 | 0.989 | 1 |
| programs_by_service | latency p95 | ms | 1.103 | 1.103 | 1.103 | 1 |
| programs_by_service | latency p99 | ms | 1.174 | 1.174 | 1.174 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311004065 | 311004065 | 311004065 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 986.841 | 986.841 | 986.841 | 1 |
| record_by_id | cpu_ms | ms | 150 | 150 | 150 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.429 | 0.429 | 0.429 | 1 |
| record_by_id | latency p50 | ms | 0.287 | 0.287 | 0.287 | 1 |
| record_by_id | latency p95 | ms | 0.343 | 0.343 | 0.343 | 1 |
| record_by_id | latency p99 | ms | 0.367 | 0.367 | 0.367 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477101 | 1477101 | 1477101 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3221.904 | 3221.904 | 3221.904 | 1 |
| records_list | cpu_ms | ms | 1650 | 1650 | 1650 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 3.025 | 3.025 | 3.025 | 1 |
| records_list | latency p50 | ms | 1.822 | 1.822 | 1.822 | 1 |
| records_list | latency p95 | ms | 1.951 | 1.951 | 1.951 | 1 |
| records_list | latency p99 | ms | 2.056 | 2.056 | 2.056 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 538.407 | 538.407 | 538.407 | 1 |
| schedule_add | cpu_ms | ms | 2510 | 2510 | 2510 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 6.278 | 6.278 | 6.278 | 1 |
| schedule_add | latency p50 | ms | 3.422 | 3.422 | 3.422 | 1 |
| schedule_add | latency p95 | ms | 5.581 | 5.581 | 5.581 | 1 |
| schedule_add | latency p99 | ms | 5.989 | 5.989 | 5.989 | 1 |
| schedule_add | logical_write_bytes | bytes | 1005518044 | 1005518044 | 1005518044 | 1 |
| schedule_add | physical_write_bytes | bytes | 1006006272 | 1006006272 | 1006006272 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 288.624 | 288.624 | 288.624 | 1 |
| schedule_delete | cpu_ms | ms | 2350 | 2350 | 2350 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 6.912 | 6.912 | 6.912 | 1 |
| schedule_delete | latency p50 | ms | 2.655 | 2.655 | 2.655 | 1 |
| schedule_delete | latency p95 | ms | 5.215 | 5.215 | 5.215 | 1 |
| schedule_delete | latency p99 | ms | 5.719 | 5.719 | 5.719 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1012038662 | 1012038662 | 1012038662 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1014132736 | 1014132736 | 1014132736 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 334.195 | 334.195 | 334.195 | 1 |
| schedules_list | cpu_ms | ms | 110 | 110 | 110 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.449 | 0.449 | 0.449 | 1 |
| schedules_list | latency p50 | ms | 0.274 | 0.274 | 0.274 | 1 |
| schedules_list | latency p95 | ms | 0.316 | 0.316 | 0.316 | 1 |
| schedules_list | latency p99 | ms | 0.335 | 0.335 | 0.335 | 1 |
| schedules_list | logical_write_bytes | bytes | 13955000 | 13955000 | 13955000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3582.677 | 3582.677 | 3582.677 | 1 |
| startup | data_ready max | ms | 603.915 | 603.915 | 603.915 | 1 |
| startup | data_ready p50 | ms | 585.92 | 585.92 | 585.92 | 1 |
| startup | http_ready max | ms | 67.324 | 67.324 | 67.324 | 1 |
| startup | http_ready p50 | ms | 63.028 | 63.028 | 63.028 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 74410 | 74410 | 74410 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 235364352 | 235364352 | 235364352 | 1 |
