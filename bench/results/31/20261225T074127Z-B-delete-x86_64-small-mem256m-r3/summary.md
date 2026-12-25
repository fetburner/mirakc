# B-delete (x86_64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:41:27+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2899968 | 2899968 | 2899968 | 1 |
| idle | cgroup_current | bytes | 167428096 | 167428096 | 167428096 | 1 |
| idle | pss | bytes | 112055296 | 112055296 | 112055296 | 1 |
| idle | rss | bytes | 114548736 | 114548736 | 114548736 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.145 | 0.145 | 0.145 | 1 |
| program_by_id | latency p50 | ms | 0.106 | 0.106 | 0.106 | 1 |
| program_by_id | latency p95 | ms | 0.125 | 0.125 | 0.125 | 1 |
| program_by_id | latency p99 | ms | 0.14 | 0.14 | 0.14 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373218 | 1373218 | 1373218 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8728.595 | 8728.595 | 8728.595 | 1 |
| programs_all | cpu_ms | ms | 42110 | 42110 | 42110 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 54.073 | 54.073 | 54.073 | 1 |
| programs_all | latency p50 | ms | 38.828 | 38.828 | 38.828 | 1 |
| programs_all | latency p95 | ms | 50.114 | 50.114 | 50.114 | 1 |
| programs_all | latency p99 | ms | 50.813 | 50.813 | 50.813 | 1 |
| programs_all | logical_write_bytes | bytes | 20531689672 | 20531689672 | 20531689672 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 24.536 | 24.536 | 24.536 | 1 |
| programs_by_service | cpu_ms | ms | 450 | 450 | 450 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.816 | 0.816 | 0.816 | 1 |
| programs_by_service | latency p50 | ms | 0.551 | 0.551 | 0.551 | 1 |
| programs_by_service | latency p95 | ms | 0.635 | 0.635 | 0.635 | 1 |
| programs_by_service | latency p99 | ms | 0.69 | 0.69 | 0.69 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310922568 | 310922568 | 310922568 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1774.505 | 1774.505 | 1774.505 | 1 |
| record_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.288 | 0.288 | 0.288 | 1 |
| record_by_id | latency p50 | ms | 0.176 | 0.176 | 0.176 | 1 |
| record_by_id | latency p95 | ms | 0.22 | 0.22 | 0.22 | 1 |
| record_by_id | latency p99 | ms | 0.235 | 0.235 | 0.235 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484578 | 1484578 | 1484578 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5209.758 | 5209.758 | 5209.758 | 1 |
| records_list | cpu_ms | ms | 900 | 900 | 900 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.146 | 1.146 | 1.146 | 1 |
| records_list | latency p50 | ms | 0.986 | 0.986 | 0.986 | 1 |
| records_list | latency p95 | ms | 1.051 | 1.051 | 1.051 | 1 |
| records_list | latency p99 | ms | 1.078 | 1.078 | 1.078 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 993.365 | 993.365 | 993.365 | 1 |
| schedule_add | cpu_ms | ms | 460 | 460 | 460 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 7.608 | 7.608 | 7.608 | 1 |
| schedule_add | latency p50 | ms | 1.222 | 1.222 | 1.222 | 1 |
| schedule_add | latency p95 | ms | 1.355 | 1.355 | 1.355 | 1 |
| schedule_add | latency p99 | ms | 1.941 | 1.941 | 1.941 | 1 |
| schedule_add | logical_write_bytes | bytes | 76887988 | 76887988 | 76887988 | 1 |
| schedule_add | physical_write_bytes | bytes | 82939904 | 82939904 | 82939904 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 781.827 | 781.827 | 781.827 | 1 |
| schedule_delete | cpu_ms | ms | 430 | 430 | 430 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.725 | 5.725 | 5.725 | 1 |
| schedule_delete | latency p50 | ms | 1.132 | 1.132 | 1.132 | 1 |
| schedule_delete | latency p95 | ms | 1.259 | 1.259 | 1.259 | 1 |
| schedule_delete | latency p99 | ms | 1.698 | 1.698 | 1.698 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70592860 | 70592860 | 70592860 | 1 |
| schedule_delete | physical_write_bytes | bytes | 78778368 | 78778368 | 78778368 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 846.443 | 846.443 | 846.443 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.23 | 0.23 | 0.23 | 1 |
| schedules_list | latency p50 | ms | 0.172 | 0.172 | 0.172 | 1 |
| schedules_list | latency p95 | ms | 0.195 | 0.195 | 0.195 | 1 |
| schedules_list | latency p99 | ms | 0.205 | 0.205 | 0.205 | 1 |
| schedules_list | logical_write_bytes | bytes | 11251000 | 11251000 | 11251000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 5931.596 | 5931.596 | 5931.596 | 1 |
| startup | data_ready max | ms | 481.672 | 481.672 | 481.672 | 1 |
| startup | data_ready p50 | ms | 399.491 | 399.491 | 399.491 | 1 |
| startup | http_ready max | ms | 68.662 | 68.662 | 68.662 | 1 |
| startup | http_ready p50 | ms | 62.302 | 62.302 | 62.302 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 210 | 210 | 210 | 1 |
| whole_run | cpu_ms | ms | 49440 | 49440 | 49440 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 231272448 | 231272448 | 231272448 | 1 |
