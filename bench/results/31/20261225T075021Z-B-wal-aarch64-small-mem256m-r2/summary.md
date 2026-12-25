# B-wal (aarch64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:50:21+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2936832 | 2936832 | 2936832 | 1 |
| idle | cgroup_current | bytes | 168374272 | 168374272 | 168374272 | 1 |
| idle | pss | bytes | 113284096 | 113284096 | 113284096 | 1 |
| idle | rss | bytes | 115023872 | 115023872 | 115023872 | 1 |
| program_by_id | cpu_ms | ms | 20 | 20 | 20 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.175 | 0.175 | 0.175 | 1 |
| program_by_id | latency p50 | ms | 0.078 | 0.078 | 0.078 | 1 |
| program_by_id | latency p95 | ms | 0.084 | 0.084 | 0.084 | 1 |
| program_by_id | latency p99 | ms | 0.095 | 0.095 | 0.095 | 1 |
| program_by_id | logical_write_bytes | bytes | 1368063 | 1368063 | 1368063 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11887.552 | 11887.552 | 11887.552 | 1 |
| programs_all | cpu_ms | ms | 41440 | 41440 | 41440 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 48.764 | 48.764 | 48.764 | 1 |
| programs_all | latency p50 | ms | 38.451 | 38.451 | 38.451 | 1 |
| programs_all | latency p95 | ms | 46.268 | 46.268 | 46.268 | 1 |
| programs_all | latency p99 | ms | 46.917 | 46.917 | 46.917 | 1 |
| programs_all | logical_write_bytes | bytes | 20531718232 | 20531718232 | 20531718232 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 24.594 | 24.594 | 24.594 | 1 |
| programs_by_service | cpu_ms | ms | 470 | 470 | 470 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.798 | 0.798 | 0.798 | 1 |
| programs_by_service | latency p50 | ms | 0.522 | 0.522 | 0.522 | 1 |
| programs_by_service | latency p95 | ms | 0.57 | 0.57 | 0.57 | 1 |
| programs_by_service | latency p99 | ms | 0.612 | 0.612 | 0.612 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310951752 | 310951752 | 310951752 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1884.546 | 1884.546 | 1884.546 | 1 |
| record_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.23 | 0.23 | 0.23 | 1 |
| record_by_id | latency p50 | ms | 0.122 | 0.122 | 0.122 | 1 |
| record_by_id | latency p95 | ms | 0.131 | 0.131 | 0.131 | 1 |
| record_by_id | latency p99 | ms | 0.141 | 0.141 | 0.141 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483612 | 1483612 | 1483612 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 7917.996 | 7917.996 | 7917.996 | 1 |
| records_list | cpu_ms | ms | 820 | 820 | 820 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.127 | 1.127 | 1.127 | 1 |
| records_list | latency p50 | ms | 0.878 | 0.878 | 0.878 | 1 |
| records_list | latency p95 | ms | 0.893 | 0.893 | 0.893 | 1 |
| records_list | latency p99 | ms | 0.94 | 0.94 | 0.94 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1131.267 | 1131.267 | 1131.267 | 1 |
| schedule_add | cpu_ms | ms | 180 | 180 | 180 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.408 | 2.408 | 2.408 | 1 |
| schedule_add | latency p50 | ms | 0.307 | 0.307 | 0.307 | 1 |
| schedule_add | latency p95 | ms | 0.451 | 0.451 | 0.451 | 1 |
| schedule_add | latency p99 | ms | 1.092 | 1.092 | 1.092 | 1 |
| schedule_add | logical_write_bytes | bytes | 47110561 | 47110561 | 47110561 | 1 |
| schedule_add | physical_write_bytes | bytes | 49647616 | 49647616 | 49647616 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 2857.78 | 2857.78 | 2857.78 | 1 |
| schedule_delete | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.773 | 1.773 | 1.773 | 1 |
| schedule_delete | latency p50 | ms | 0.267 | 0.267 | 0.267 | 1 |
| schedule_delete | latency p95 | ms | 0.391 | 0.391 | 0.391 | 1 |
| schedule_delete | latency p99 | ms | 0.674 | 0.674 | 0.674 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39637164 | 39637164 | 39637164 | 1 |
| schedule_delete | physical_write_bytes | bytes | 43958272 | 43958272 | 43958272 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 3224.499 | 3224.499 | 3224.499 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.19 | 0.19 | 0.19 | 1 |
| schedules_list | latency p50 | ms | 0.098 | 0.098 | 0.098 | 1 |
| schedules_list | latency p95 | ms | 0.105 | 0.105 | 0.105 | 1 |
| schedules_list | latency p99 | ms | 0.112 | 0.112 | 0.112 | 1 |
| schedules_list | logical_write_bytes | bytes | 13283000 | 13283000 | 13283000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9633.1 | 9633.1 | 9633.1 | 1 |
| startup | data_ready max | ms | 460.321 | 460.321 | 460.321 | 1 |
| startup | data_ready p50 | ms | 347.566 | 347.566 | 347.566 | 1 |
| startup | http_ready max | ms | 156.764 | 156.764 | 156.764 | 1 |
| startup | http_ready p50 | ms | 40.881 | 40.881 | 40.881 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 140 | 140 | 140 | 1 |
| whole_run | cpu_ms | ms | 47920 | 47920 | 47920 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 230998016 | 230998016 | 230998016 | 1 |
