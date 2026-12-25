# A-prime (x86_64-small-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T06:55:47+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15317 | 15317 | 15317 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 163721216 | 163721216 | 163721216 | 1 |
| idle | pss | bytes | 108368896 | 108368896 | 108368896 | 1 |
| idle | rss | bytes | 110878720 | 110878720 | 110878720 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.224 | 0.224 | 0.224 | 1 |
| program_by_id | latency p50 | ms | 0.108 | 0.108 | 0.108 | 1 |
| program_by_id | latency p95 | ms | 0.135 | 0.135 | 0.135 | 1 |
| program_by_id | latency p99 | ms | 0.154 | 0.154 | 0.154 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377323 | 1377323 | 1377323 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8346.352 | 8346.352 | 8346.352 | 1 |
| programs_all | cpu_ms | ms | 39110 | 39110 | 39110 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 52.763 | 52.763 | 52.763 | 1 |
| programs_all | latency p50 | ms | 39.125 | 39.125 | 39.125 | 1 |
| programs_all | latency p95 | ms | 43.601 | 43.601 | 43.601 | 1 |
| programs_all | latency p99 | ms | 48.412 | 48.412 | 48.412 | 1 |
| programs_all | logical_write_bytes | bytes | 20531870152 | 20531870152 | 20531870152 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 25.145 | 25.145 | 25.145 | 1 |
| programs_by_service | cpu_ms | ms | 520 | 520 | 520 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.577 | 1.577 | 1.577 | 1 |
| programs_by_service | latency p50 | ms | 0.676 | 0.676 | 0.676 | 1 |
| programs_by_service | latency p95 | ms | 0.755 | 0.755 | 0.755 | 1 |
| programs_by_service | latency p99 | ms | 0.796 | 0.796 | 0.796 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310745848 | 310745848 | 310745848 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1429.918 | 1429.918 | 1429.918 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.358 | 0.358 | 0.358 | 1 |
| record_by_id | latency p50 | ms | 0.169 | 0.169 | 0.169 | 1 |
| record_by_id | latency p95 | ms | 0.212 | 0.212 | 0.212 | 1 |
| record_by_id | latency p99 | ms | 0.228 | 0.228 | 0.228 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485275 | 1485275 | 1485275 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5500.662 | 5500.662 | 5500.662 | 1 |
| records_list | cpu_ms | ms | 1210 | 1210 | 1210 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 6.054 | 6.054 | 6.054 | 1 |
| records_list | latency p50 | ms | 1.376 | 1.376 | 1.376 | 1 |
| records_list | latency p95 | ms | 1.418 | 1.418 | 1.418 | 1 |
| records_list | latency p99 | ms | 1.466 | 1.466 | 1.466 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 726.354 | 726.354 | 726.354 | 1 |
| schedule_add | cpu_ms | ms | 1460 | 1460 | 1460 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.664 | 8.664 | 8.664 | 1 |
| schedule_add | latency p50 | ms | 1.896 | 1.896 | 1.896 | 1 |
| schedule_add | latency p95 | ms | 8.147 | 8.147 | 8.147 | 1 |
| schedule_add | latency p99 | ms | 8.447 | 8.447 | 8.447 | 1 |
| schedule_add | logical_write_bytes | bytes | 1005003572 | 1005003572 | 1005003572 | 1 |
| schedule_add | physical_write_bytes | bytes | 1005453312 | 1005453312 | 1005453312 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 262.135 | 262.135 | 262.135 | 1 |
| schedule_delete | cpu_ms | ms | 1440 | 1440 | 1440 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 7.24 | 7.24 | 7.24 | 1 |
| schedule_delete | latency p50 | ms | 2.99 | 2.99 | 2.99 | 1 |
| schedule_delete | latency p95 | ms | 6.634 | 6.634 | 6.634 | 1 |
| schedule_delete | latency p99 | ms | 6.966 | 6.966 | 6.966 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1011450107 | 1011450107 | 1011450107 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1013518336 | 1013518336 | 1013518336 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 281.941 | 281.941 | 281.941 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.264 | 0.264 | 0.264 | 1 |
| schedules_list | latency p50 | ms | 0.131 | 0.131 | 0.131 | 1 |
| schedules_list | latency p95 | ms | 0.158 | 0.158 | 0.158 | 1 |
| schedules_list | latency p99 | ms | 0.188 | 0.188 | 0.188 | 1 |
| schedules_list | logical_write_bytes | bytes | 12659000 | 12659000 | 12659000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 7014.599 | 7014.599 | 7014.599 | 1 |
| startup | data_ready max | ms | 411.185 | 411.185 | 411.185 | 1 |
| startup | data_ready p50 | ms | 402.655 | 402.655 | 402.655 | 1 |
| startup | http_ready max | ms | 55.277 | 55.277 | 55.277 | 1 |
| startup | http_ready p50 | ms | 49.861 | 49.861 | 49.861 | 1 |
| whole_run | cgroup_peak | bytes | 282726400 | 282726400 | 282726400 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 180 | 180 | 180 | 1 |
| whole_run | cpu_ms | ms | 48460 | 48460 | 48460 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 224403456 | 224403456 | 224403456 | 1 |
