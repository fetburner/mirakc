# B-wal (aarch64-large-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:35:55+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 27385856 | 27385856 | 27385856 | 1 |
| idle | cgroup_current | bytes | 239620096 | 239620096 | 239620096 | 1 |
| idle | pss | bytes | 130126848 | 130126848 | 130126848 | 1 |
| idle | rss | bytes | 131866624 | 131866624 | 131866624 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.243 | 0.243 | 0.243 | 1 |
| program_by_id | latency p50 | ms | 0.078 | 0.078 | 0.078 | 1 |
| program_by_id | latency p95 | ms | 0.085 | 0.085 | 0.085 | 1 |
| program_by_id | latency p99 | ms | 0.093 | 0.093 | 0.093 | 1 |
| program_by_id | logical_write_bytes | bytes | 1389130 | 1389130 | 1389130 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11884.567 | 11884.567 | 11884.567 | 1 |
| programs_all | cpu_ms | ms | 40660 | 40660 | 40660 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 65.522 | 65.522 | 65.522 | 1 |
| programs_all | latency p50 | ms | 38.149 | 38.149 | 38.149 | 1 |
| programs_all | latency p95 | ms | 46.275 | 46.275 | 46.275 | 1 |
| programs_all | latency p99 | ms | 47.36 | 47.36 | 47.36 | 1 |
| programs_all | logical_write_bytes | bytes | 20531717536 | 20531717536 | 20531717536 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 25.075 | 25.075 | 25.075 | 1 |
| programs_by_service | cpu_ms | ms | 460 | 460 | 460 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.965 | 0.965 | 0.965 | 1 |
| programs_by_service | latency p50 | ms | 0.518 | 0.518 | 0.518 | 1 |
| programs_by_service | latency p95 | ms | 0.569 | 0.569 | 0.569 | 1 |
| programs_by_service | latency p99 | ms | 0.607 | 0.607 | 0.607 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310964273 | 310964273 | 310964273 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1900.03 | 1900.03 | 1900.03 | 1 |
| record_by_id | cpu_ms | ms | 310 | 310 | 310 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 8.11 | 8.11 | 8.11 | 1 |
| record_by_id | latency p50 | ms | 1.995 | 1.995 | 1.995 | 1 |
| record_by_id | latency p95 | ms | 5.188 | 5.188 | 5.188 | 1 |
| record_by_id | latency p99 | ms | 6.854 | 6.854 | 6.854 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473552 | 1473552 | 1473552 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 471.972 | 471.972 | 471.972 | 1 |
| records_list | cpu_ms | ms | 79930 | 79930 | 79930 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 116.658 | 116.658 | 116.658 | 1 |
| records_list | latency p50 | ms | 90.543 | 90.543 | 90.543 | 1 |
| records_list | latency p95 | ms | 101.775 | 101.775 | 101.775 | 1 |
| records_list | latency p99 | ms | 110.828 | 110.828 | 110.828 | 1 |
| records_list | logical_write_bytes | bytes | 12743643080 | 12743643080 | 12743643080 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 10.841 | 10.841 | 10.841 | 1 |
| schedule_add | cpu_ms | ms | 180 | 180 | 180 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.207 | 2.207 | 2.207 | 1 |
| schedule_add | latency p50 | ms | 0.328 | 0.328 | 0.328 | 1 |
| schedule_add | latency p95 | ms | 0.541 | 0.541 | 0.541 | 1 |
| schedule_add | latency p99 | ms | 0.86 | 0.86 | 0.86 | 1 |
| schedule_add | logical_write_bytes | bytes | 52526756 | 52526756 | 52526756 | 1 |
| schedule_add | physical_write_bytes | bytes | 61898752 | 61898752 | 61898752 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 2612.514 | 2612.514 | 2612.514 | 1 |
| schedule_delete | cpu_ms | ms | 180 | 180 | 180 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.778 | 1.778 | 1.778 | 1 |
| schedule_delete | latency p50 | ms | 0.282 | 0.282 | 0.282 | 1 |
| schedule_delete | latency p95 | ms | 0.406 | 0.406 | 0.406 | 1 |
| schedule_delete | latency p99 | ms | 0.588 | 0.588 | 0.588 | 1 |
| schedule_delete | logical_write_bytes | bytes | 40772916 | 40772916 | 40772916 | 1 |
| schedule_delete | physical_write_bytes | bytes | 52641792 | 52641792 | 52641792 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 3041.629 | 3041.629 | 3041.629 | 1 |
| schedules_list | cpu_ms | ms | 2300 | 2300 | 2300 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 2.601 | 2.601 | 2.601 | 1 |
| schedules_list | latency p50 | ms | 2.459 | 2.459 | 2.459 | 1 |
| schedules_list | latency p95 | ms | 2.481 | 2.481 | 2.481 | 1 |
| schedules_list | latency p99 | ms | 2.534 | 2.534 | 2.534 | 1 |
| schedules_list | logical_write_bytes | bytes | 1286557000 | 1286557000 | 1286557000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 404.51 | 404.51 | 404.51 | 1 |
| startup | data_ready max | ms | 470.367 | 470.367 | 470.367 | 1 |
| startup | data_ready p50 | ms | 464.586 | 464.586 | 464.586 | 1 |
| startup | http_ready max | ms | 46.599 | 46.599 | 46.599 | 1 |
| startup | http_ready p50 | ms | 42.626 | 42.626 | 42.626 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 130 | 130 | 130 | 1 |
| whole_run | cpu_ms | ms | 137260 | 137260 | 137260 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 263593984 | 263593984 | 263593984 | 1 |
