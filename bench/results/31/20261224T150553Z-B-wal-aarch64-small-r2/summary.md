# B-wal (aarch64-small-r2)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:05:53+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2945024 | 2945024 | 2945024 | 1 |
| idle | cgroup_current | bytes | 170315776 | 170315776 | 170315776 | 1 |
| idle | pss | bytes | 115352576 | 115352576 | 115352576 | 1 |
| idle | rss | bytes | 117080064 | 117080064 | 117080064 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.401 | 0.401 | 0.401 | 1 |
| program_by_id | latency p50 | ms | 0.297 | 0.297 | 0.297 | 1 |
| program_by_id | latency p95 | ms | 0.332 | 0.332 | 0.332 | 1 |
| program_by_id | latency p99 | ms | 0.348 | 0.348 | 0.348 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387667 | 1387667 | 1387667 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3108.684 | 3108.684 | 3108.684 | 1 |
| programs_all | cpu_ms | ms | 58260 | 58260 | 58260 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 67.781 | 67.781 | 67.781 | 1 |
| programs_all | latency p50 | ms | 55.936 | 55.936 | 55.936 | 1 |
| programs_all | latency p95 | ms | 61.967 | 61.967 | 61.967 | 1 |
| programs_all | latency p99 | ms | 64.864 | 64.864 | 64.864 | 1 |
| programs_all | logical_write_bytes | bytes | 20531752584 | 20531752584 | 20531752584 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.801 | 17.801 | 17.801 | 1 |
| programs_by_service | cpu_ms | ms | 830 | 830 | 830 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.277 | 1.277 | 1.277 | 1 |
| programs_by_service | latency p50 | ms | 1.015 | 1.015 | 1.015 | 1 |
| programs_by_service | latency p95 | ms | 1.18 | 1.18 | 1.18 | 1 |
| programs_by_service | latency p99 | ms | 1.238 | 1.238 | 1.238 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311004065 | 311004065 | 311004065 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 944.776 | 944.776 | 944.776 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.56 | 0.56 | 0.56 | 1 |
| record_by_id | latency p50 | ms | 0.405 | 0.405 | 0.405 | 1 |
| record_by_id | latency p95 | ms | 0.494 | 0.494 | 0.494 | 1 |
| record_by_id | latency p99 | ms | 0.527 | 0.527 | 0.527 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477101 | 1477101 | 1477101 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2250.699 | 2250.699 | 2250.699 | 1 |
| records_list | cpu_ms | ms | 1220 | 1220 | 1220 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.012 | 5.012 | 5.012 | 1 |
| records_list | latency p50 | ms | 1.452 | 1.452 | 1.452 | 1 |
| records_list | latency p95 | ms | 1.515 | 1.515 | 1.515 | 1 |
| records_list | latency p99 | ms | 1.558 | 1.558 | 1.558 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 673.878 | 673.878 | 673.878 | 1 |
| schedule_add | cpu_ms | ms | 560 | 560 | 560 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.495 | 5.495 | 5.495 | 1 |
| schedule_add | latency p50 | ms | 0.941 | 0.941 | 0.941 | 1 |
| schedule_add | latency p95 | ms | 1.12 | 1.12 | 1.12 | 1 |
| schedule_add | latency p99 | ms | 1.622 | 1.622 | 1.622 | 1 |
| schedule_add | logical_write_bytes | bytes | 46749678 | 46749678 | 46749678 | 1 |
| schedule_add | physical_write_bytes | bytes | 49475584 | 49475584 | 49475584 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 986.296 | 986.296 | 986.296 | 1 |
| schedule_delete | cpu_ms | ms | 500 | 500 | 500 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5 | 5 | 5 | 1 |
| schedule_delete | latency p50 | ms | 0.839 | 0.839 | 0.839 | 1 |
| schedule_delete | latency p95 | ms | 1.004 | 1.004 | 1.004 | 1 |
| schedule_delete | latency p99 | ms | 1.165 | 1.165 | 1.165 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39539748 | 39539748 | 39539748 | 1 |
| schedule_delete | physical_write_bytes | bytes | 43937792 | 43937792 | 43937792 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1125.916 | 1125.916 | 1125.916 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.546 | 0.546 | 0.546 | 1 |
| schedules_list | latency p50 | ms | 0.357 | 0.357 | 0.357 | 1 |
| schedules_list | latency p95 | ms | 0.39 | 0.39 | 0.39 | 1 |
| schedules_list | latency p99 | ms | 0.404 | 0.404 | 0.404 | 1 |
| schedules_list | logical_write_bytes | bytes | 16674000 | 16674000 | 16674000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2617.957 | 2617.957 | 2617.957 | 1 |
| startup | data_ready max | ms | 1482.517 | 1482.517 | 1482.517 | 1 |
| startup | data_ready p50 | ms | 1022.912 | 1022.912 | 1022.912 | 1 |
| startup | http_ready max | ms | 655.607 | 655.607 | 655.607 | 1 |
| startup | http_ready p50 | ms | 286.047 | 286.047 | 286.047 | 1 |
| whole_run | cgroup_peak | bytes | 289103872 | 289103872 | 289103872 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 68610 | 68610 | 68610 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 232546304 | 232546304 | 232546304 | 1 |
