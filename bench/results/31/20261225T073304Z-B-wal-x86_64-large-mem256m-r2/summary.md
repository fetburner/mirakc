# B-wal (x86_64-large-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:33:04+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 27324416 | 27324416 | 27324416 | 1 |
| idle | cgroup_current | bytes | 236007424 | 236007424 | 236007424 | 1 |
| idle | pss | bytes | 125995008 | 125995008 | 125995008 | 1 |
| idle | rss | bytes | 128499712 | 128499712 | 128499712 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.295 | 0.295 | 0.295 | 1 |
| program_by_id | latency p50 | ms | 0.108 | 0.108 | 0.108 | 1 |
| program_by_id | latency p95 | ms | 0.137 | 0.137 | 0.137 | 1 |
| program_by_id | latency p99 | ms | 0.162 | 0.162 | 0.162 | 1 |
| program_by_id | logical_write_bytes | bytes | 1389130 | 1389130 | 1389130 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8251.994 | 8251.994 | 8251.994 | 1 |
| programs_all | cpu_ms | ms | 45770 | 45770 | 45770 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 61.511 | 61.511 | 61.511 | 1 |
| programs_all | latency p50 | ms | 46.153 | 46.153 | 46.153 | 1 |
| programs_all | latency p95 | ms | 55.601 | 55.601 | 55.601 | 1 |
| programs_all | latency p99 | ms | 58.112 | 58.112 | 58.112 | 1 |
| programs_all | logical_write_bytes | bytes | 20531871744 | 20531871744 | 20531871744 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.111 | 21.111 | 21.111 | 1 |
| programs_by_service | cpu_ms | ms | 560 | 560 | 560 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.873 | 0.873 | 0.873 | 1 |
| programs_by_service | latency p50 | ms | 0.679 | 0.679 | 0.679 | 1 |
| programs_by_service | latency p95 | ms | 0.765 | 0.765 | 0.765 | 1 |
| programs_by_service | latency p99 | ms | 0.812 | 0.812 | 0.812 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310964281 | 310964281 | 310964281 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1435.996 | 1435.996 | 1435.996 | 1 |
| record_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.35 | 0.35 | 0.35 | 1 |
| record_by_id | latency p50 | ms | 0.199 | 0.199 | 0.199 | 1 |
| record_by_id | latency p95 | ms | 0.24 | 0.24 | 0.24 | 1 |
| record_by_id | latency p99 | ms | 0.259 | 0.259 | 0.259 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473552 | 1473552 | 1473552 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4704.98 | 4704.98 | 4704.98 | 1 |
| records_list | cpu_ms | ms | 69110 | 69110 | 69110 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 74.935 | 74.935 | 74.935 | 1 |
| records_list | latency p50 | ms | 70.255 | 70.255 | 70.255 | 1 |
| records_list | latency p95 | ms | 72.877 | 72.877 | 72.877 | 1 |
| records_list | latency p99 | ms | 73.819 | 73.819 | 73.819 | 1 |
| records_list | logical_write_bytes | bytes | 12743643000 | 12743643000 | 12743643000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 14.248 | 14.248 | 14.248 | 1 |
| schedule_add | cpu_ms | ms | 380 | 380 | 380 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.056 | 2.056 | 2.056 | 1 |
| schedule_add | latency p50 | ms | 0.523 | 0.523 | 0.523 | 1 |
| schedule_add | latency p95 | ms | 0.648 | 0.648 | 0.648 | 1 |
| schedule_add | latency p99 | ms | 1.238 | 1.238 | 1.238 | 1 |
| schedule_add | logical_write_bytes | bytes | 52178386 | 52178386 | 52178386 | 1 |
| schedule_add | physical_write_bytes | bytes | 66998272 | 66998272 | 66998272 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1814.422 | 1814.422 | 1814.422 | 1 |
| schedule_delete | cpu_ms | ms | 340 | 340 | 340 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.931 | 1.931 | 1.931 | 1 |
| schedule_delete | latency p50 | ms | 0.475 | 0.475 | 0.475 | 1 |
| schedule_delete | latency p95 | ms | 0.583 | 0.583 | 0.583 | 1 |
| schedule_delete | latency p99 | ms | 0.732 | 0.732 | 0.732 | 1 |
| schedule_delete | logical_write_bytes | bytes | 40448508 | 40448508 | 40448508 | 1 |
| schedule_delete | physical_write_bytes | bytes | 57331712 | 57331712 | 57331712 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1991.383 | 1991.383 | 1991.383 | 1 |
| schedules_list | cpu_ms | ms | 2580 | 2580 | 2580 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 3.603 | 3.603 | 3.603 | 1 |
| schedules_list | latency p50 | ms | 2.884 | 2.884 | 2.884 | 1 |
| schedules_list | latency p95 | ms | 2.93 | 2.93 | 2.93 | 1 |
| schedules_list | latency p99 | ms | 2.957 | 2.957 | 2.957 | 1 |
| schedules_list | logical_write_bytes | bytes | 1274913000 | 1274913000 | 1274913000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 344.062 | 344.062 | 344.062 | 1 |
| startup | data_ready max | ms | 562.976 | 562.976 | 562.976 | 1 |
| startup | data_ready p50 | ms | 546.711 | 546.711 | 546.711 | 1 |
| startup | http_ready max | ms | 62.797 | 62.797 | 62.797 | 1 |
| startup | http_ready p50 | ms | 56.728 | 56.728 | 56.728 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 210 | 210 | 210 | 1 |
| whole_run | cpu_ms | ms | 131830 | 131830 | 131830 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 237056000 | 237056000 | 237056000 | 1 |
