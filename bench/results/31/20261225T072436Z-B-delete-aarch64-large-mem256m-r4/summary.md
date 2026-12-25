# B-delete (aarch64-large-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:24:37+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 27295744 | 27295744 | 27295744 | 1 |
| idle | cgroup_current | bytes | 226783232 | 226783232 | 226783232 | 1 |
| idle | pss | bytes | 118141952 | 118141952 | 118141952 | 1 |
| idle | rss | bytes | 119881728 | 119881728 | 119881728 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.484 | 0.484 | 0.484 | 1 |
| program_by_id | latency p50 | ms | 0.299 | 0.299 | 0.299 | 1 |
| program_by_id | latency p95 | ms | 0.331 | 0.331 | 0.331 | 1 |
| program_by_id | latency p99 | ms | 0.341 | 0.341 | 0.341 | 1 |
| program_by_id | logical_write_bytes | bytes | 1388506 | 1388506 | 1388506 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3090.976 | 3090.976 | 3090.976 | 1 |
| programs_all | cpu_ms | ms | 53410 | 53410 | 53410 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 64.254 | 64.254 | 64.254 | 1 |
| programs_all | latency p50 | ms | 50.925 | 50.925 | 50.925 | 1 |
| programs_all | latency p95 | ms | 56.493 | 56.493 | 56.493 | 1 |
| programs_all | latency p99 | ms | 58.852 | 58.852 | 58.852 | 1 |
| programs_all | logical_write_bytes | bytes | 20531729712 | 20531729712 | 20531729712 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.532 | 19.532 | 19.532 | 1 |
| programs_by_service | cpu_ms | ms | 950 | 950 | 950 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.449 | 1.449 | 1.449 | 1 |
| programs_by_service | latency p50 | ms | 1.175 | 1.175 | 1.175 | 1 |
| programs_by_service | latency p95 | ms | 1.372 | 1.372 | 1.372 | 1 |
| programs_by_service | latency p99 | ms | 1.414 | 1.414 | 1.414 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310910761 | 310910761 | 310910761 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 858.217 | 858.217 | 858.217 | 1 |
| record_by_id | cpu_ms | ms | 260 | 260 | 260 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.284 | 1.284 | 1.284 | 1 |
| record_by_id | latency p50 | ms | 0.475 | 0.475 | 0.475 | 1 |
| record_by_id | latency p95 | ms | 0.703 | 0.703 | 0.703 | 1 |
| record_by_id | latency p99 | ms | 0.801 | 0.801 | 0.801 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473860 | 1473860 | 1473860 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 1936.657 | 1936.657 | 1936.657 | 1 |
| records_list | cpu_ms | ms | 100530 | 100530 | 100530 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 128.93 | 128.93 | 128.93 | 1 |
| records_list | latency p50 | ms | 113.6 | 113.6 | 113.6 | 1 |
| records_list | latency p95 | ms | 117.548 | 117.548 | 117.548 | 1 |
| records_list | latency p99 | ms | 120.561 | 120.561 | 120.561 | 1 |
| records_list | logical_write_bytes | bytes | 12743643000 | 12743643000 | 12743643000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 8.826 | 8.826 | 8.826 | 1 |
| schedule_add | cpu_ms | ms | 800 | 800 | 800 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.841 | 2.841 | 2.841 | 1 |
| schedule_add | latency p50 | ms | 1.729 | 1.729 | 1.729 | 1 |
| schedule_add | latency p95 | ms | 2.08 | 2.08 | 2.08 | 1 |
| schedule_add | latency p99 | ms | 2.261 | 2.261 | 2.261 | 1 |
| schedule_add | logical_write_bytes | bytes | 79161583 | 79161583 | 79161583 | 1 |
| schedule_add | physical_write_bytes | bytes | 85733376 | 85733376 | 85733376 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 559.748 | 559.748 | 559.748 | 1 |
| schedule_delete | cpu_ms | ms | 750 | 750 | 750 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 7.074 | 7.074 | 7.074 | 1 |
| schedule_delete | latency p50 | ms | 1.538 | 1.538 | 1.538 | 1 |
| schedule_delete | latency p95 | ms | 1.842 | 1.842 | 1.842 | 1 |
| schedule_delete | latency p99 | ms | 2.084 | 2.084 | 2.084 | 1 |
| schedule_delete | logical_write_bytes | bytes | 69502916 | 69502916 | 69502916 | 1 |
| schedule_delete | physical_write_bytes | bytes | 78077952 | 78077952 | 78077952 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 626.19 | 626.19 | 626.19 | 1 |
| schedules_list | cpu_ms | ms | 4460 | 4460 | 4460 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 5.901 | 5.901 | 5.901 | 1 |
| schedules_list | latency p50 | ms | 4.841 | 4.841 | 4.841 | 1 |
| schedules_list | latency p95 | ms | 4.968 | 4.968 | 4.968 | 1 |
| schedules_list | latency p99 | ms | 5.035 | 5.035 | 5.035 | 1 |
| schedules_list | logical_write_bytes | bytes | 1274913000 | 1274913000 | 1274913000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 204.94 | 204.94 | 204.94 | 1 |
| startup | data_ready max | ms | 682.286 | 682.286 | 682.286 | 1 |
| startup | data_ready p50 | ms | 664.432 | 664.432 | 664.432 | 1 |
| startup | http_ready max | ms | 59.268 | 59.268 | 59.268 | 1 |
| startup | http_ready p50 | ms | 58.209 | 58.209 | 58.209 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 178280 | 178280 | 178280 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 266276864 | 266276864 | 266276864 | 1 |
