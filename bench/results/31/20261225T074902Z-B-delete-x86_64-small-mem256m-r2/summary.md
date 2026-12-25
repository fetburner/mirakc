# B-delete (x86_64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:49:02+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2981888 | 2981888 | 2981888 | 1 |
| idle | cgroup_current | bytes | 168288256 | 168288256 | 168288256 | 1 |
| idle | pss | bytes | 112921600 | 112921600 | 112921600 | 1 |
| idle | rss | bytes | 115449856 | 115449856 | 115449856 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.258 | 0.258 | 0.258 | 1 |
| program_by_id | latency p50 | ms | 0.108 | 0.108 | 0.108 | 1 |
| program_by_id | latency p95 | ms | 0.137 | 0.137 | 0.137 | 1 |
| program_by_id | latency p99 | ms | 0.156 | 0.156 | 0.156 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373914 | 1373914 | 1373914 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8267.359 | 8267.359 | 8267.359 | 1 |
| programs_all | cpu_ms | ms | 40180 | 40180 | 40180 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 52.318 | 52.318 | 52.318 | 1 |
| programs_all | latency p50 | ms | 40.193 | 40.193 | 40.193 | 1 |
| programs_all | latency p95 | ms | 45.301 | 45.301 | 45.301 | 1 |
| programs_all | latency p99 | ms | 47.465 | 47.465 | 47.465 | 1 |
| programs_all | logical_write_bytes | bytes | 20531869712 | 20531869712 | 20531869712 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 24.394 | 24.394 | 24.394 | 1 |
| programs_by_service | cpu_ms | ms | 550 | 550 | 550 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.096 | 1.096 | 1.096 | 1 |
| programs_by_service | latency p50 | ms | 0.692 | 0.692 | 0.692 | 1 |
| programs_by_service | latency p95 | ms | 0.751 | 0.751 | 0.751 | 1 |
| programs_by_service | latency p99 | ms | 0.787 | 0.787 | 0.787 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310915463 | 310915463 | 310915463 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1405.246 | 1405.246 | 1405.246 | 1 |
| record_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.39 | 0.39 | 0.39 | 1 |
| record_by_id | latency p50 | ms | 0.18 | 0.18 | 0.18 | 1 |
| record_by_id | latency p95 | ms | 0.216 | 0.216 | 0.216 | 1 |
| record_by_id | latency p99 | ms | 0.23 | 0.23 | 0.23 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484577 | 1484577 | 1484577 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5236.853 | 5236.853 | 5236.853 | 1 |
| records_list | cpu_ms | ms | 840 | 840 | 840 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.394 | 2.394 | 2.394 | 1 |
| records_list | latency p50 | ms | 0.983 | 0.983 | 0.983 | 1 |
| records_list | latency p95 | ms | 1.025 | 1.025 | 1.025 | 1 |
| records_list | latency p99 | ms | 1.074 | 1.074 | 1.074 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1000.635 | 1000.635 | 1000.635 | 1 |
| schedule_add | cpu_ms | ms | 520 | 520 | 520 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 1.273 | 1.273 | 1.273 | 1 |
| schedule_add | latency p50 | ms | 0.941 | 0.941 | 0.941 | 1 |
| schedule_add | latency p95 | ms | 1.057 | 1.057 | 1.057 | 1 |
| schedule_add | latency p99 | ms | 1.098 | 1.098 | 1.098 | 1 |
| schedule_add | logical_write_bytes | bytes | 76460773 | 76460773 | 76460773 | 1 |
| schedule_add | physical_write_bytes | bytes | 82472960 | 82472960 | 82472960 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1041.772 | 1041.772 | 1041.772 | 1 |
| schedule_delete | cpu_ms | ms | 460 | 460 | 460 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.919 | 1.919 | 1.919 | 1 |
| schedule_delete | latency p50 | ms | 0.822 | 0.822 | 0.822 | 1 |
| schedule_delete | latency p95 | ms | 0.912 | 0.912 | 0.912 | 1 |
| schedule_delete | latency p99 | ms | 0.955 | 0.955 | 0.955 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70789196 | 70789196 | 70789196 | 1 |
| schedule_delete | physical_write_bytes | bytes | 78970880 | 78970880 | 78970880 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1187.117 | 1187.117 | 1187.117 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.389 | 0.389 | 0.389 | 1 |
| schedules_list | latency p50 | ms | 0.135 | 0.135 | 0.135 | 1 |
| schedules_list | latency p95 | ms | 0.172 | 0.172 | 0.172 | 1 |
| schedules_list | latency p99 | ms | 0.203 | 0.203 | 0.203 | 1 |
| schedules_list | logical_write_bytes | bytes | 11131000 | 11131000 | 11131000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6760.674 | 6760.674 | 6760.674 | 1 |
| startup | data_ready max | ms | 413.667 | 413.667 | 413.667 | 1 |
| startup | data_ready p50 | ms | 400.993 | 400.993 | 400.993 | 1 |
| startup | http_ready max | ms | 64.266 | 64.266 | 64.266 | 1 |
| startup | http_ready p50 | ms | 55.228 | 55.228 | 55.228 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 47430 | 47430 | 47430 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 229171200 | 229171200 | 229171200 | 1 |
