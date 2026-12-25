# B-wal (x86_64-large-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:27:20+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 27299840 | 27299840 | 27299840 | 1 |
| idle | cgroup_current | bytes | 232448000 | 232448000 | 232448000 | 1 |
| idle | pss | bytes | 122456064 | 122456064 | 122456064 | 1 |
| idle | rss | bytes | 125030400 | 125030400 | 125030400 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.292 | 0.292 | 0.292 | 1 |
| program_by_id | latency p50 | ms | 0.119 | 0.119 | 0.119 | 1 |
| program_by_id | latency p95 | ms | 0.186 | 0.186 | 0.186 | 1 |
| program_by_id | latency p99 | ms | 0.221 | 0.221 | 0.221 | 1 |
| program_by_id | logical_write_bytes | bytes | 1388506 | 1388506 | 1388506 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 7019.682 | 7019.682 | 7019.682 | 1 |
| programs_all | cpu_ms | ms | 48140 | 48140 | 48140 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 65.811 | 65.811 | 65.811 | 1 |
| programs_all | latency p50 | ms | 47.754 | 47.754 | 47.754 | 1 |
| programs_all | latency p95 | ms | 57.678 | 57.678 | 57.678 | 1 |
| programs_all | latency p99 | ms | 62.075 | 62.075 | 62.075 | 1 |
| programs_all | logical_write_bytes | bytes | 20531866200 | 20531866200 | 20531866200 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 20.354 | 20.354 | 20.354 | 1 |
| programs_by_service | cpu_ms | ms | 650 | 650 | 650 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 5.225 | 5.225 | 5.225 | 1 |
| programs_by_service | latency p50 | ms | 0.805 | 0.805 | 0.805 | 1 |
| programs_by_service | latency p95 | ms | 0.921 | 0.921 | 0.921 | 1 |
| programs_by_service | latency p99 | ms | 0.963 | 0.963 | 0.963 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310910761 | 310910761 | 310910761 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1198.668 | 1198.668 | 1198.668 | 1 |
| record_by_id | cpu_ms | ms | 140 | 140 | 140 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.417 | 0.417 | 0.417 | 1 |
| record_by_id | latency p50 | ms | 0.248 | 0.248 | 0.248 | 1 |
| record_by_id | latency p95 | ms | 0.296 | 0.296 | 0.296 | 1 |
| record_by_id | latency p99 | ms | 0.32 | 0.32 | 0.32 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473860 | 1473860 | 1473860 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3829.445 | 3829.445 | 3829.445 | 1 |
| records_list | cpu_ms | ms | 77920 | 77920 | 77920 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 203.78 | 203.78 | 203.78 | 1 |
| records_list | latency p50 | ms | 93.402 | 93.402 | 93.402 | 1 |
| records_list | latency p95 | ms | 97.335 | 97.335 | 97.335 | 1 |
| records_list | latency p99 | ms | 102.001 | 102.001 | 102.001 | 1 |
| records_list | logical_write_bytes | bytes | 12743643000 | 12743643000 | 12743643000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 11.065 | 11.065 | 11.065 | 1 |
| schedule_add | cpu_ms | ms | 400 | 400 | 400 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 7.062 | 7.062 | 7.062 | 1 |
| schedule_add | latency p50 | ms | 0.814 | 0.814 | 0.814 | 1 |
| schedule_add | latency p95 | ms | 1.066 | 1.066 | 1.066 | 1 |
| schedule_add | latency p99 | ms | 1.815 | 1.815 | 1.815 | 1 |
| schedule_add | logical_write_bytes | bytes | 51952071 | 51952071 | 51952071 | 1 |
| schedule_add | physical_write_bytes | bytes | 59875328 | 59875328 | 59875328 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1119.788 | 1119.788 | 1119.788 | 1 |
| schedule_delete | cpu_ms | ms | 360 | 360 | 360 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.213 | 5.213 | 5.213 | 1 |
| schedule_delete | latency p50 | ms | 0.711 | 0.711 | 0.711 | 1 |
| schedule_delete | latency p95 | ms | 0.858 | 0.858 | 0.858 | 1 |
| schedule_delete | latency p99 | ms | 1.134 | 1.134 | 1.134 | 1 |
| schedule_delete | logical_write_bytes | bytes | 40560140 | 40560140 | 40560140 | 1 |
| schedule_delete | physical_write_bytes | bytes | 50966528 | 50966528 | 50966528 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1337.021 | 1337.021 | 1337.021 | 1 |
| schedules_list | cpu_ms | ms | 3290 | 3290 | 3290 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.42 | 4.42 | 4.42 | 1 |
| schedules_list | latency p50 | ms | 3.7 | 3.7 | 3.7 | 1 |
| schedules_list | latency p95 | ms | 3.764 | 3.764 | 3.764 | 1 |
| schedules_list | latency p99 | ms | 3.816 | 3.816 | 3.816 | 1 |
| schedules_list | logical_write_bytes | bytes | 1274913000 | 1274913000 | 1274913000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 273.06 | 273.06 | 273.06 | 1 |
| startup | data_ready max | ms | 2028.439 | 2028.439 | 2028.439 | 1 |
| startup | data_ready p50 | ms | 1458.42 | 1458.42 | 1458.42 | 1 |
| startup | http_ready max | ms | 765.727 | 765.727 | 765.727 | 1 |
| startup | http_ready p50 | ms | 73.062 | 73.062 | 73.062 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 210 | 210 | 210 | 1 |
| whole_run | cpu_ms | ms | 144960 | 144960 | 144960 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 236265472 | 236265472 | 236265472 | 1 |
