# B-wal (x86_64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:37:48+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2949120 | 2949120 | 2949120 | 1 |
| idle | cgroup_current | bytes | 170262528 | 170262528 | 170262528 | 1 |
| idle | pss | bytes | 114640896 | 114640896 | 114640896 | 1 |
| idle | rss | bytes | 116994048 | 116994048 | 116994048 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.421 | 0.421 | 0.421 | 1 |
| program_by_id | latency p50 | ms | 0.281 | 0.281 | 0.281 | 1 |
| program_by_id | latency p95 | ms | 0.336 | 0.336 | 0.336 | 1 |
| program_by_id | latency p99 | ms | 0.357 | 0.357 | 0.357 | 1 |
| program_by_id | logical_write_bytes | bytes | 1383568 | 1383568 | 1383568 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3301.01 | 3301.01 | 3301.01 | 1 |
| programs_all | cpu_ms | ms | 61580 | 61580 | 61580 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 78.756 | 78.756 | 78.756 | 1 |
| programs_all | latency p50 | ms | 60.605 | 60.605 | 60.605 | 1 |
| programs_all | latency p95 | ms | 67.557 | 67.557 | 67.557 | 1 |
| programs_all | latency p99 | ms | 72.418 | 72.418 | 72.418 | 1 |
| programs_all | logical_write_bytes | bytes | 20531817528 | 20531817528 | 20531817528 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 16.301 | 16.301 | 16.301 | 1 |
| programs_by_service | cpu_ms | ms | 840 | 840 | 840 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.519 | 1.519 | 1.519 | 1 |
| programs_by_service | latency p50 | ms | 1.045 | 1.045 | 1.045 | 1 |
| programs_by_service | latency p95 | ms | 1.172 | 1.172 | 1.172 | 1 |
| programs_by_service | latency p99 | ms | 1.265 | 1.265 | 1.265 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310808280 | 310808280 | 310808280 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 935.389 | 935.389 | 935.389 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.626 | 0.626 | 0.626 | 1 |
| record_by_id | latency p50 | ms | 0.367 | 0.367 | 0.367 | 1 |
| record_by_id | latency p95 | ms | 0.42 | 0.42 | 0.42 | 1 |
| record_by_id | latency p99 | ms | 0.465 | 0.465 | 0.465 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483367 | 1483367 | 1483367 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2543.043 | 2543.043 | 2543.043 | 1 |
| records_list | cpu_ms | ms | 1490 | 1490 | 1490 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 3.216 | 3.216 | 3.216 | 1 |
| records_list | latency p50 | ms | 1.641 | 1.641 | 1.641 | 1 |
| records_list | latency p95 | ms | 1.724 | 1.724 | 1.724 | 1 |
| records_list | latency p99 | ms | 1.907 | 1.907 | 1.907 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 597.345 | 597.345 | 597.345 | 1 |
| schedule_add | cpu_ms | ms | 460 | 460 | 460 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 6.212 | 6.212 | 6.212 | 1 |
| schedule_add | latency p50 | ms | 0.804 | 0.804 | 0.804 | 1 |
| schedule_add | latency p95 | ms | 0.966 | 0.966 | 0.966 | 1 |
| schedule_add | latency p99 | ms | 3.349 | 3.349 | 3.349 | 1 |
| schedule_add | logical_write_bytes | bytes | 46967502 | 46967502 | 46967502 | 1 |
| schedule_add | physical_write_bytes | bytes | 49524736 | 49524736 | 49524736 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1152.087 | 1152.087 | 1152.087 | 1 |
| schedule_delete | cpu_ms | ms | 410 | 410 | 410 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 3.895 | 3.895 | 3.895 | 1 |
| schedule_delete | latency p50 | ms | 0.68 | 0.68 | 0.68 | 1 |
| schedule_delete | latency p95 | ms | 0.835 | 0.835 | 0.835 | 1 |
| schedule_delete | latency p99 | ms | 2.579 | 2.579 | 2.579 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39983300 | 39983300 | 39983300 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44294144 | 44294144 | 44294144 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1376.443 | 1376.443 | 1376.443 | 1 |
| schedules_list | cpu_ms | ms | 130 | 130 | 130 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.437 | 0.437 | 0.437 | 1 |
| schedules_list | latency p50 | ms | 0.292 | 0.292 | 0.292 | 1 |
| schedules_list | latency p95 | ms | 0.352 | 0.352 | 0.352 | 1 |
| schedules_list | latency p99 | ms | 0.39 | 0.39 | 0.39 | 1 |
| schedules_list | logical_write_bytes | bytes | 13598000 | 13598000 | 13598000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3119.438 | 3119.438 | 3119.438 | 1 |
| startup | data_ready max | ms | 678.434 | 678.434 | 678.434 | 1 |
| startup | data_ready p50 | ms | 669.032 | 669.032 | 669.032 | 1 |
| startup | http_ready max | ms | 93.181 | 93.181 | 93.181 | 1 |
| startup | http_ready p50 | ms | 87.89 | 87.89 | 87.89 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 72470 | 72470 | 72470 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 232042496 | 232042496 | 232042496 | 1 |
