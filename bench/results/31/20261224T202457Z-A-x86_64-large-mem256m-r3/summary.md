# A (x86_64-large-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:24:57+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1607938 | 1607938 | 1607938 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 239419392 | 239419392 | 239419392 | 1 |
| idle | pss | bytes | 131753984 | 131753984 | 131753984 | 1 |
| idle | rss | bytes | 134201344 | 134201344 | 134201344 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.801 | 0.801 | 0.801 | 1 |
| program_by_id | latency p50 | ms | 0.106 | 0.106 | 0.106 | 1 |
| program_by_id | latency p95 | ms | 0.13 | 0.13 | 0.13 | 1 |
| program_by_id | latency p99 | ms | 0.145 | 0.145 | 0.145 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364495 | 1364495 | 1364495 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8493.736 | 8493.736 | 8493.736 | 1 |
| programs_all | cpu_ms | ms | 50900 | 50900 | 50900 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 72.67 | 72.67 | 72.67 | 1 |
| programs_all | latency p50 | ms | 50.221 | 50.221 | 50.221 | 1 |
| programs_all | latency p95 | ms | 64.385 | 64.385 | 64.385 | 1 |
| programs_all | latency p99 | ms | 67.587 | 67.587 | 67.587 | 1 |
| programs_all | logical_write_bytes | bytes | 20531871896 | 20531871896 | 20531871896 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.9 | 18.9 | 18.9 | 1 |
| programs_by_service | cpu_ms | ms | 620 | 620 | 620 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 7.127 | 7.127 | 7.127 | 1 |
| programs_by_service | latency p50 | ms | 0.741 | 0.741 | 0.741 | 1 |
| programs_by_service | latency p95 | ms | 0.851 | 0.851 | 0.851 | 1 |
| programs_by_service | latency p99 | ms | 0.89 | 0.89 | 0.89 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068427 | 311068427 | 311068427 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1297.254 | 1297.254 | 1297.254 | 1 |
| record_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.458 | 0.458 | 0.458 | 1 |
| record_by_id | latency p50 | ms | 0.173 | 0.173 | 0.173 | 1 |
| record_by_id | latency p95 | ms | 0.28 | 0.28 | 0.28 | 1 |
| record_by_id | latency p99 | ms | 0.319 | 0.319 | 0.319 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474304 | 1474304 | 1474304 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5195.571 | 5195.571 | 5195.571 | 1 |
| records_list | cpu_ms | ms | 465480 | 465480 | 465480 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2414.125 | 2414.125 | 2414.125 | 1 |
| records_list | latency p50 | ms | 754.891 | 754.891 | 754.891 | 1 |
| records_list | latency p95 | ms | 1452.897 | 1452.897 | 1452.897 | 1 |
| records_list | latency p99 | ms | 1838.762 | 1838.762 | 1838.762 | 1 |
| records_list | logical_write_bytes | bytes | 12853653336 | 12853653336 | 12853653336 | 1 |
| records_list | physical_write_bytes | bytes | 30969856 | 30969856 | 30969856 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1.214 | 1.214 | 1.214 | 1 |
| schedule_add | cpu_ms | ms | 3370 | 3370 | 3370 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 15.782 | 15.782 | 15.782 | 1 |
| schedule_add | latency p50 | ms | 11.876 | 11.876 | 11.876 | 1 |
| schedule_add | latency p95 | ms | 15.113 | 15.113 | 15.113 | 1 |
| schedule_add | latency p99 | ms | 15.585 | 15.585 | 15.585 | 1 |
| schedule_add | logical_write_bytes | bytes | 2620623701 | 2620623701 | 2620623701 | 1 |
| schedule_add | physical_write_bytes | bytes | 2621038592 | 2621038592 | 2621038592 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 90.054 | 90.054 | 90.054 | 1 |
| schedule_delete | cpu_ms | ms | 3480 | 3480 | 3480 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 15.147 | 15.147 | 15.147 | 1 |
| schedule_delete | latency p50 | ms | 10.65 | 10.65 | 10.65 | 1 |
| schedule_delete | latency p95 | ms | 14.345 | 14.345 | 14.345 | 1 |
| schedule_delete | latency p99 | ms | 14.91 | 14.91 | 14.91 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2786730959 | 2786730959 | 2786730959 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2788765696 | 2788765696 | 2788765696 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 94.74 | 94.74 | 94.74 | 1 |
| schedules_list | cpu_ms | ms | 3540 | 3540 | 3540 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 7.848 | 7.848 | 7.848 | 1 |
| schedules_list | latency p50 | ms | 3.873 | 3.873 | 3.873 | 1 |
| schedules_list | latency p95 | ms | 4.15 | 4.15 | 4.15 | 1 |
| schedules_list | latency p99 | ms | 4.21 | 4.21 | 4.21 | 1 |
| schedules_list | logical_write_bytes | bytes | 1288287000 | 1288287000 | 1288287000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 255.015 | 255.015 | 255.015 | 1 |
| startup | data_ready max | ms | 2450.614 | 2450.614 | 2450.614 | 1 |
| startup | data_ready p50 | ms | 2101.89 | 2101.89 | 2101.89 | 1 |
| startup | http_ready max | ms | 75.264 | 75.264 | 75.264 | 1 |
| startup | http_ready p50 | ms | 63.26 | 63.26 | 63.26 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 578120 | 578120 | 578120 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 251457536 | 251457536 | 251457536 | 1 |
