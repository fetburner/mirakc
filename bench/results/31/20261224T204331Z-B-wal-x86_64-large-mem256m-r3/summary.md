# B-wal (x86_64-large-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:43:31+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 27332608 | 27332608 | 27332608 | 1 |
| idle | cgroup_current | bytes | 242741248 | 242741248 | 242741248 | 1 |
| idle | pss | bytes | 157076480 | 157076480 | 157076480 | 1 |
| idle | rss | bytes | 159571968 | 159571968 | 159571968 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.217 | 0.217 | 0.217 | 1 |
| program_by_id | latency p50 | ms | 0.107 | 0.107 | 0.107 | 1 |
| program_by_id | latency p95 | ms | 0.134 | 0.134 | 0.134 | 1 |
| program_by_id | latency p99 | ms | 0.15 | 0.15 | 0.15 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364069 | 1364069 | 1364069 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8413.759 | 8413.759 | 8413.759 | 1 |
| programs_all | cpu_ms | ms | 47100 | 47100 | 47100 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 63.41 | 63.41 | 63.41 | 1 |
| programs_all | latency p50 | ms | 47.583 | 47.583 | 47.583 | 1 |
| programs_all | latency p95 | ms | 57.45 | 57.45 | 57.45 | 1 |
| programs_all | latency p99 | ms | 60.609 | 60.609 | 60.609 | 1 |
| programs_all | logical_write_bytes | bytes | 20531871064 | 20531871064 | 20531871064 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 20.428 | 20.428 | 20.428 | 1 |
| programs_by_service | cpu_ms | ms | 610 | 610 | 610 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 10.987 | 10.987 | 10.987 | 1 |
| programs_by_service | latency p50 | ms | 0.728 | 0.728 | 0.728 | 1 |
| programs_by_service | latency p95 | ms | 0.832 | 0.832 | 0.832 | 1 |
| programs_by_service | latency p99 | ms | 0.911 | 0.911 | 0.911 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311031053 | 311031053 | 311031053 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1316.505 | 1316.505 | 1316.505 | 1 |
| record_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.261 | 1.261 | 1.261 | 1 |
| record_by_id | latency p50 | ms | 0.207 | 0.207 | 0.207 | 1 |
| record_by_id | latency p95 | ms | 0.38 | 0.38 | 0.38 | 1 |
| record_by_id | latency p99 | ms | 0.437 | 0.437 | 0.437 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474113 | 1474113 | 1474113 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4021.866 | 4021.866 | 4021.866 | 1 |
| records_list | cpu_ms | ms | 79040 | 79040 | 79040 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 119.635 | 119.635 | 119.635 | 1 |
| records_list | latency p50 | ms | 94.924 | 94.924 | 94.924 | 1 |
| records_list | latency p95 | ms | 104.507 | 104.507 | 104.507 | 1 |
| records_list | latency p99 | ms | 108.28 | 108.28 | 108.28 | 1 |
| records_list | logical_write_bytes | bytes | 12743643000 | 12743643000 | 12743643000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 10.473 | 10.473 | 10.473 | 1 |
| schedule_add | cpu_ms | ms | 390 | 390 | 390 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 3.437 | 3.437 | 3.437 | 1 |
| schedule_add | latency p50 | ms | 0.616 | 0.616 | 0.616 | 1 |
| schedule_add | latency p95 | ms | 0.808 | 0.808 | 0.808 | 1 |
| schedule_add | latency p99 | ms | 1.381 | 1.381 | 1.381 | 1 |
| schedule_add | logical_write_bytes | bytes | 52293188 | 52293188 | 52293188 | 1 |
| schedule_add | physical_write_bytes | bytes | 60133376 | 60133376 | 60133376 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1516.198 | 1516.198 | 1516.198 | 1 |
| schedule_delete | cpu_ms | ms | 330 | 330 | 330 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 3.568 | 3.568 | 3.568 | 1 |
| schedule_delete | latency p50 | ms | 0.497 | 0.497 | 0.497 | 1 |
| schedule_delete | latency p95 | ms | 0.618 | 0.618 | 0.618 | 1 |
| schedule_delete | latency p99 | ms | 0.741 | 0.741 | 0.741 | 1 |
| schedule_delete | logical_write_bytes | bytes | 40687844 | 40687844 | 40687844 | 1 |
| schedule_delete | physical_write_bytes | bytes | 51253248 | 51253248 | 51253248 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1895.066 | 1895.066 | 1895.066 | 1 |
| schedules_list | cpu_ms | ms | 3290 | 3290 | 3290 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.502 | 4.502 | 4.502 | 1 |
| schedules_list | latency p50 | ms | 3.686 | 3.686 | 3.686 | 1 |
| schedules_list | latency p95 | ms | 3.764 | 3.764 | 3.764 | 1 |
| schedules_list | latency p99 | ms | 3.814 | 3.814 | 3.814 | 1 |
| schedules_list | logical_write_bytes | bytes | 1287996000 | 1287996000 | 1287996000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 269.65 | 269.65 | 269.65 | 1 |
| startup | data_ready max | ms | 637.637 | 637.637 | 637.637 | 1 |
| startup | data_ready p50 | ms | 610.628 | 610.628 | 610.628 | 1 |
| startup | http_ready max | ms | 72.931 | 72.931 | 72.931 | 1 |
| startup | http_ready p50 | ms | 59.372 | 59.372 | 59.372 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 144750 | 144750 | 144750 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 247361536 | 247361536 | 247361536 | 1 |
