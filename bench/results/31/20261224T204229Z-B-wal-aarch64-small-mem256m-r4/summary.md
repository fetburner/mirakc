# B-wal (aarch64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:42:29+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2920448 | 2920448 | 2920448 | 1 |
| idle | cgroup_current | bytes | 168517632 | 168517632 | 168517632 | 1 |
| idle | pss | bytes | 113415168 | 113415168 | 113415168 | 1 |
| idle | rss | bytes | 115154944 | 115154944 | 115154944 | 1 |
| program_by_id | cpu_ms | ms | 20 | 20 | 20 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.241 | 0.241 | 0.241 | 1 |
| program_by_id | latency p50 | ms | 0.079 | 0.079 | 0.079 | 1 |
| program_by_id | latency p95 | ms | 0.093 | 0.093 | 0.093 | 1 |
| program_by_id | latency p99 | ms | 0.134 | 0.134 | 0.134 | 1 |
| program_by_id | logical_write_bytes | bytes | 1388304 | 1388304 | 1388304 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11578.343 | 11578.343 | 11578.343 | 1 |
| programs_all | cpu_ms | ms | 46170 | 46170 | 46170 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 101.175 | 101.175 | 101.175 | 1 |
| programs_all | latency p50 | ms | 43.252 | 43.252 | 43.252 | 1 |
| programs_all | latency p95 | ms | 55.905 | 55.905 | 55.905 | 1 |
| programs_all | latency p99 | ms | 62.508 | 62.508 | 62.508 | 1 |
| programs_all | logical_write_bytes | bytes | 20531671424 | 20531671424 | 20531671424 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 22.038 | 22.038 | 22.038 | 1 |
| programs_by_service | cpu_ms | ms | 520 | 520 | 520 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.806 | 0.806 | 0.806 | 1 |
| programs_by_service | latency p50 | ms | 0.564 | 0.564 | 0.564 | 1 |
| programs_by_service | latency p95 | ms | 0.658 | 0.658 | 0.658 | 1 |
| programs_by_service | latency p99 | ms | 0.712 | 0.712 | 0.712 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310910924 | 310910924 | 310910924 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1725.435 | 1725.435 | 1725.435 | 1 |
| record_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.277 | 0.277 | 0.277 | 1 |
| record_by_id | latency p50 | ms | 0.121 | 0.121 | 0.121 | 1 |
| record_by_id | latency p95 | ms | 0.133 | 0.133 | 0.133 | 1 |
| record_by_id | latency p99 | ms | 0.161 | 0.161 | 0.161 | 1 |
| record_by_id | logical_write_bytes | bytes | 1481960 | 1481960 | 1481960 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 7933.651 | 7933.651 | 7933.651 | 1 |
| records_list | cpu_ms | ms | 810 | 810 | 810 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.225 | 1.225 | 1.225 | 1 |
| records_list | latency p50 | ms | 0.884 | 0.884 | 0.884 | 1 |
| records_list | latency p95 | ms | 0.916 | 0.916 | 0.916 | 1 |
| records_list | latency p99 | ms | 0.965 | 0.965 | 0.965 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1124.432 | 1124.432 | 1124.432 | 1 |
| schedule_add | cpu_ms | ms | 180 | 180 | 180 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.552 | 2.552 | 2.552 | 1 |
| schedule_add | latency p50 | ms | 0.334 | 0.334 | 0.334 | 1 |
| schedule_add | latency p95 | ms | 0.478 | 0.478 | 0.478 | 1 |
| schedule_add | latency p99 | ms | 0.757 | 0.757 | 0.757 | 1 |
| schedule_add | logical_write_bytes | bytes | 46763544 | 46763544 | 46763544 | 1 |
| schedule_add | physical_write_bytes | bytes | 49315840 | 49315840 | 49315840 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 2574.165 | 2574.165 | 2574.165 | 1 |
| schedule_delete | cpu_ms | ms | 170 | 170 | 170 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.965 | 1.965 | 1.965 | 1 |
| schedule_delete | latency p50 | ms | 0.281 | 0.281 | 0.281 | 1 |
| schedule_delete | latency p95 | ms | 0.431 | 0.431 | 0.431 | 1 |
| schedule_delete | latency p99 | ms | 0.61 | 0.61 | 0.61 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39753180 | 39753180 | 39753180 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44068864 | 44068864 | 44068864 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 3040.216 | 3040.216 | 3040.216 | 1 |
| schedules_list | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.259 | 0.259 | 0.259 | 1 |
| schedules_list | latency p50 | ms | 0.097 | 0.097 | 0.097 | 1 |
| schedules_list | latency p95 | ms | 0.104 | 0.104 | 0.104 | 1 |
| schedules_list | latency p99 | ms | 0.117 | 0.117 | 0.117 | 1 |
| schedules_list | logical_write_bytes | bytes | 12291000 | 12291000 | 12291000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9680.737 | 9680.737 | 9680.737 | 1 |
| startup | data_ready max | ms | 430.029 | 430.029 | 430.029 | 1 |
| startup | data_ready p50 | ms | 360.441 | 360.441 | 360.441 | 1 |
| startup | http_ready max | ms | 70.621 | 70.621 | 70.621 | 1 |
| startup | http_ready p50 | ms | 42.727 | 42.727 | 42.727 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 140 | 140 | 140 | 1 |
| whole_run | cpu_ms | ms | 53030 | 53030 | 53030 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 232353792 | 232353792 | 232353792 | 1 |
