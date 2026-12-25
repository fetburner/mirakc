# A (aarch64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T07:32:10+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 13863 | 13863 | 13863 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 173682688 | 173682688 | 173682688 | 1 |
| idle | pss | bytes | 118234112 | 118234112 | 118234112 | 1 |
| idle | rss | bytes | 119906304 | 119906304 | 119906304 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.45 | 0.45 | 0.45 | 1 |
| program_by_id | latency p50 | ms | 0.283 | 0.283 | 0.283 | 1 |
| program_by_id | latency p95 | ms | 0.314 | 0.314 | 0.314 | 1 |
| program_by_id | latency p99 | ms | 0.328 | 0.328 | 0.328 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373218 | 1373218 | 1373218 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3255.233 | 3255.233 | 3255.233 | 1 |
| programs_all | cpu_ms | ms | 53500 | 53500 | 53500 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 85.754 | 85.754 | 85.754 | 1 |
| programs_all | latency p50 | ms | 50.618 | 50.618 | 50.618 | 1 |
| programs_all | latency p95 | ms | 59.252 | 59.252 | 59.252 | 1 |
| programs_all | latency p99 | ms | 62.85 | 62.85 | 62.85 | 1 |
| programs_all | logical_write_bytes | bytes | 20531725224 | 20531725224 | 20531725224 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.481 | 19.481 | 19.481 | 1 |
| programs_by_service | cpu_ms | ms | 900 | 900 | 900 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.749 | 3.749 | 3.749 | 1 |
| programs_by_service | latency p50 | ms | 1.124 | 1.124 | 1.124 | 1 |
| programs_by_service | latency p95 | ms | 1.306 | 1.306 | 1.306 | 1 |
| programs_by_service | latency p99 | ms | 1.375 | 1.375 | 1.375 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310922568 | 310922568 | 310922568 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 884.345 | 884.345 | 884.345 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.594 | 0.594 | 0.594 | 1 |
| record_by_id | latency p50 | ms | 0.385 | 0.385 | 0.385 | 1 |
| record_by_id | latency p95 | ms | 0.424 | 0.424 | 0.424 | 1 |
| record_by_id | latency p99 | ms | 0.446 | 0.446 | 0.446 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484570 | 1484570 | 1484570 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2445.217 | 2445.217 | 2445.217 | 1 |
| records_list | cpu_ms | ms | 4630 | 4630 | 4630 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 6.304 | 6.304 | 6.304 | 1 |
| records_list | latency p50 | ms | 4.894 | 4.894 | 4.894 | 1 |
| records_list | latency p95 | ms | 5.188 | 5.188 | 5.188 | 1 |
| records_list | latency p99 | ms | 5.306 | 5.306 | 5.306 | 1 |
| records_list | logical_write_bytes | bytes | 129047824 | 129047824 | 129047824 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 202.75 | 202.75 | 202.75 | 1 |
| schedule_add | cpu_ms | ms | 2040 | 2040 | 2040 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.686 | 9.686 | 9.686 | 1 |
| schedule_add | latency p50 | ms | 2.801 | 2.801 | 2.801 | 1 |
| schedule_add | latency p95 | ms | 5.071 | 5.071 | 5.071 | 1 |
| schedule_add | latency p99 | ms | 5.277 | 5.277 | 5.277 | 1 |
| schedule_add | logical_write_bytes | bytes | 1022982880 | 1022982880 | 1022982880 | 1 |
| schedule_add | physical_write_bytes | bytes | 1023430656 | 1023430656 | 1023430656 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 314.453 | 314.453 | 314.453 | 1 |
| schedule_delete | cpu_ms | ms | 2040 | 2040 | 2040 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 9.618 | 9.618 | 9.618 | 1 |
| schedule_delete | latency p50 | ms | 2.665 | 2.665 | 2.665 | 1 |
| schedule_delete | latency p95 | ms | 5.039 | 5.039 | 5.039 | 1 |
| schedule_delete | latency p99 | ms | 5.187 | 5.187 | 5.187 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1029913793 | 1029913793 | 1029913793 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1031987200 | 1031987200 | 1031987200 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 335.352 | 335.352 | 335.352 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.462 | 0.462 | 0.462 | 1 |
| schedules_list | latency p50 | ms | 0.348 | 0.348 | 0.348 | 1 |
| schedules_list | latency p95 | ms | 0.377 | 0.377 | 0.377 | 1 |
| schedules_list | latency p99 | ms | 0.391 | 0.391 | 0.391 | 1 |
| schedules_list | logical_write_bytes | bytes | 11254000 | 11254000 | 11254000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2691.393 | 2691.393 | 2691.393 | 1 |
| startup | data_ready max | ms | 504.922 | 504.922 | 504.922 | 1 |
| startup | data_ready p50 | ms | 491.835 | 491.835 | 491.835 | 1 |
| startup | http_ready max | ms | 54.973 | 54.973 | 54.973 | 1 |
| startup | http_ready p50 | ms | 49.439 | 49.439 | 49.439 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 70200 | 70200 | 70200 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 239001600 | 239001600 | 239001600 | 1 |
