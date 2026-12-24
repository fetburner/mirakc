# A-prime (x86_64-small-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:30:46+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15100 | 15100 | 15100 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 175046656 | 175046656 | 175046656 | 1 |
| idle | pss | bytes | 119739392 | 119739392 | 119739392 | 1 |
| idle | rss | bytes | 122028032 | 122028032 | 122028032 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.406 | 0.406 | 0.406 | 1 |
| program_by_id | latency p50 | ms | 0.274 | 0.274 | 0.274 | 1 |
| program_by_id | latency p95 | ms | 0.327 | 0.327 | 0.327 | 1 |
| program_by_id | latency p99 | ms | 0.341 | 0.341 | 0.341 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393408 | 1393408 | 1393408 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3360.95 | 3360.95 | 3360.95 | 1 |
| programs_all | cpu_ms | ms | 62840 | 62840 | 62840 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 78.917 | 78.917 | 78.917 | 1 |
| programs_all | latency p50 | ms | 60.861 | 60.861 | 60.861 | 1 |
| programs_all | latency p95 | ms | 72.379 | 72.379 | 72.379 | 1 |
| programs_all | latency p99 | ms | 75.408 | 75.408 | 75.408 | 1 |
| programs_all | logical_write_bytes | bytes | 20531827120 | 20531827120 | 20531827120 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.967 | 15.967 | 15.967 | 1 |
| programs_by_service | cpu_ms | ms | 810 | 810 | 810 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.339 | 1.339 | 1.339 | 1 |
| programs_by_service | latency p50 | ms | 1.016 | 1.016 | 1.016 | 1 |
| programs_by_service | latency p95 | ms | 1.136 | 1.136 | 1.136 | 1 |
| programs_by_service | latency p99 | ms | 1.197 | 1.197 | 1.197 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310853652 | 310853652 | 310853652 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 956.842 | 956.842 | 956.842 | 1 |
| record_by_id | cpu_ms | ms | 200 | 200 | 200 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.452 | 0.452 | 0.452 | 1 |
| record_by_id | latency p50 | ms | 0.361 | 0.361 | 0.361 | 1 |
| record_by_id | latency p95 | ms | 0.404 | 0.404 | 0.404 | 1 |
| record_by_id | latency p99 | ms | 0.412 | 0.412 | 0.412 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480466 | 1480466 | 1480466 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2624.03 | 2624.03 | 2624.03 | 1 |
| records_list | cpu_ms | ms | 2380 | 2380 | 2380 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 3.298 | 3.298 | 3.298 | 1 |
| records_list | latency p50 | ms | 2.548 | 2.548 | 2.548 | 1 |
| records_list | latency p95 | ms | 2.615 | 2.615 | 2.615 | 1 |
| records_list | latency p99 | ms | 2.716 | 2.716 | 2.716 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 388.336 | 388.336 | 388.336 | 1 |
| schedule_add | cpu_ms | ms | 1850 | 1850 | 1850 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 7.956 | 7.956 | 7.956 | 1 |
| schedule_add | latency p50 | ms | 2.667 | 2.667 | 2.667 | 1 |
| schedule_add | latency p95 | ms | 4.302 | 4.302 | 4.302 | 1 |
| schedule_add | latency p99 | ms | 5.408 | 5.408 | 5.408 | 1 |
| schedule_add | logical_write_bytes | bytes | 996723939 | 996723939 | 996723939 | 1 |
| schedule_add | physical_write_bytes | bytes | 997265408 | 997265408 | 997265408 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 355.516 | 355.516 | 355.516 | 1 |
| schedule_delete | cpu_ms | ms | 1930 | 1930 | 1930 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 9.52 | 9.52 | 9.52 | 1 |
| schedule_delete | latency p50 | ms | 2.605 | 2.605 | 2.605 | 1 |
| schedule_delete | latency p95 | ms | 4.113 | 4.113 | 4.113 | 1 |
| schedule_delete | latency p99 | ms | 5.962 | 5.962 | 5.962 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1003170891 | 1003170891 | 1003170891 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1005305856 | 1005305856 | 1005305856 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 373.229 | 373.229 | 373.229 | 1 |
| schedules_list | cpu_ms | ms | 110 | 110 | 110 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.387 | 0.387 | 0.387 | 1 |
| schedules_list | latency p50 | ms | 0.285 | 0.285 | 0.285 | 1 |
| schedules_list | latency p95 | ms | 0.334 | 0.334 | 0.334 | 1 |
| schedules_list | latency p99 | ms | 0.362 | 0.362 | 0.362 | 1 |
| schedules_list | logical_write_bytes | bytes | 12426000 | 12426000 | 12426000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3209.634 | 3209.634 | 3209.634 | 1 |
| startup | data_ready max | ms | 706.435 | 706.435 | 706.435 | 1 |
| startup | data_ready p50 | ms | 692.706 | 692.706 | 692.706 | 1 |
| startup | http_ready max | ms | 89.85 | 89.85 | 89.85 | 1 |
| startup | http_ready p50 | ms | 77.86 | 77.86 | 77.86 | 1 |
| whole_run | cgroup_peak | bytes | 287997952 | 287997952 | 287997952 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 77470 | 77470 | 77470 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 229527552 | 229527552 | 229527552 | 1 |
