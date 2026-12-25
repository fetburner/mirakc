# B-wal (x86_64-small-r5)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:09:29+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2977792 | 2977792 | 2977792 | 1 |
| idle | cgroup_current | bytes | 174419968 | 174419968 | 174419968 | 1 |
| idle | pss | bytes | 119197696 | 119197696 | 119197696 | 1 |
| idle | rss | bytes | 121757696 | 121757696 | 121757696 | 1 |
| program_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.338 | 0.338 | 0.338 | 1 |
| program_by_id | latency p50 | ms | 0.155 | 0.155 | 0.155 | 1 |
| program_by_id | latency p95 | ms | 0.231 | 0.231 | 0.231 | 1 |
| program_by_id | latency p99 | ms | 0.254 | 0.254 | 0.254 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377323 | 1377323 | 1377323 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 5416.756 | 5416.756 | 5416.756 | 1 |
| programs_all | cpu_ms | ms | 65040 | 65040 | 65040 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 82.975 | 82.975 | 82.975 | 1 |
| programs_all | latency p50 | ms | 60.835 | 60.835 | 60.835 | 1 |
| programs_all | latency p95 | ms | 76.637 | 76.637 | 76.637 | 1 |
| programs_all | latency p99 | ms | 80.087 | 80.087 | 80.087 | 1 |
| programs_all | logical_write_bytes | bytes | 20531855824 | 20531855824 | 20531855824 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.198 | 15.198 | 15.198 | 1 |
| programs_by_service | cpu_ms | ms | 780 | 780 | 780 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 5.652 | 5.652 | 5.652 | 1 |
| programs_by_service | latency p50 | ms | 0.913 | 0.913 | 0.913 | 1 |
| programs_by_service | latency p95 | ms | 1.097 | 1.097 | 1.097 | 1 |
| programs_by_service | latency p99 | ms | 1.18 | 1.18 | 1.18 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310745848 | 310745848 | 310745848 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1042.4 | 1042.4 | 1042.4 | 1 |
| record_by_id | cpu_ms | ms | 170 | 170 | 170 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.466 | 0.466 | 0.466 | 1 |
| record_by_id | latency p50 | ms | 0.328 | 0.328 | 0.328 | 1 |
| record_by_id | latency p95 | ms | 0.38 | 0.38 | 0.38 | 1 |
| record_by_id | latency p99 | ms | 0.398 | 0.398 | 0.398 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485275 | 1485275 | 1485275 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2923.748 | 2923.748 | 2923.748 | 1 |
| records_list | cpu_ms | ms | 1050 | 1050 | 1050 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.627 | 1.627 | 1.627 | 1 |
| records_list | latency p50 | ms | 1.238 | 1.238 | 1.238 | 1 |
| records_list | latency p95 | ms | 1.338 | 1.338 | 1.338 | 1 |
| records_list | latency p99 | ms | 1.382 | 1.382 | 1.382 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 784.638 | 784.638 | 784.638 | 1 |
| schedule_add | cpu_ms | ms | 480 | 480 | 480 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 6.501 | 6.501 | 6.501 | 1 |
| schedule_add | latency p50 | ms | 0.993 | 0.993 | 0.993 | 1 |
| schedule_add | latency p95 | ms | 1.15 | 1.15 | 1.15 | 1 |
| schedule_add | latency p99 | ms | 1.389 | 1.389 | 1.389 | 1 |
| schedule_add | logical_write_bytes | bytes | 46896602 | 46896602 | 46896602 | 1 |
| schedule_add | physical_write_bytes | bytes | 49553408 | 49553408 | 49553408 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 940.93 | 940.93 | 940.93 | 1 |
| schedule_delete | cpu_ms | ms | 440 | 440 | 440 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.242 | 5.242 | 5.242 | 1 |
| schedule_delete | latency p50 | ms | 0.872 | 0.872 | 0.872 | 1 |
| schedule_delete | latency p95 | ms | 1.003 | 1.003 | 1.003 | 1 |
| schedule_delete | latency p99 | ms | 1.261 | 1.261 | 1.261 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39997900 | 39997900 | 39997900 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44380160 | 44380160 | 44380160 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1098.472 | 1098.472 | 1098.472 | 1 |
| schedules_list | cpu_ms | ms | 90 | 90 | 90 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.629 | 0.629 | 0.629 | 1 |
| schedules_list | latency p50 | ms | 0.248 | 0.248 | 0.248 | 1 |
| schedules_list | latency p95 | ms | 0.296 | 0.296 | 0.296 | 1 |
| schedules_list | latency p99 | ms | 0.317 | 0.317 | 0.317 | 1 |
| schedules_list | logical_write_bytes | bytes | 13139000 | 13139000 | 13139000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4135.503 | 4135.503 | 4135.503 | 1 |
| startup | data_ready max | ms | 1592.384 | 1592.384 | 1592.384 | 1 |
| startup | data_ready p50 | ms | 1418.656 | 1418.656 | 1418.656 | 1 |
| startup | http_ready max | ms | 1120.089 | 1120.089 | 1120.089 | 1 |
| startup | http_ready p50 | ms | 620.891 | 620.891 | 620.891 | 1 |
| whole_run | cgroup_peak | bytes | 273764352 | 273764352 | 273764352 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 75400 | 75400 | 75400 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 215547904 | 215547904 | 215547904 | 1 |
