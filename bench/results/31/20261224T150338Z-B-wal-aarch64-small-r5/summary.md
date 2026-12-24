# B-wal (aarch64-small-r5)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:03:38+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 24858022 | 24858022 | 24858022 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2949120 | 2949120 | 2949120 | 1 |
| idle | cgroup_current | bytes | 166756352 | 166756352 | 166756352 | 1 |
| idle | pss | bytes | 110912512 | 110912512 | 110912512 | 1 |
| idle | rss | bytes | 112640000 | 112640000 | 112640000 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.448 | 0.448 | 0.448 | 1 |
| program_by_id | latency p50 | ms | 0.315 | 0.315 | 0.315 | 1 |
| program_by_id | latency p95 | ms | 0.345 | 0.345 | 0.345 | 1 |
| program_by_id | latency p99 | ms | 0.36 | 0.36 | 0.36 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393834 | 1393834 | 1393834 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2928.743 | 2928.743 | 2928.743 | 1 |
| programs_all | cpu_ms | ms | 53220 | 53220 | 53220 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 73.294 | 73.294 | 73.294 | 1 |
| programs_all | latency p50 | ms | 50.706 | 50.706 | 50.706 | 1 |
| programs_all | latency p95 | ms | 54.881 | 54.881 | 54.881 | 1 |
| programs_all | latency p99 | ms | 58.167 | 58.167 | 58.167 | 1 |
| programs_all | logical_write_bytes | bytes | 18313582616 | 18313582616 | 18313582616 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.649 | 19.649 | 19.649 | 1 |
| programs_by_service | cpu_ms | ms | 800 | 800 | 800 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.239 | 1.239 | 1.239 | 1 |
| programs_by_service | latency p50 | ms | 1.013 | 1.013 | 1.013 | 1 |
| programs_by_service | latency p95 | ms | 1.122 | 1.122 | 1.122 | 1 |
| programs_by_service | latency p99 | ms | 1.159 | 1.159 | 1.159 | 1 |
| programs_by_service | logical_write_bytes | bytes | 277582543 | 277582543 | 277582543 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 952.474 | 952.474 | 952.474 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.593 | 0.593 | 0.593 | 1 |
| record_by_id | latency p50 | ms | 0.403 | 0.403 | 0.403 | 1 |
| record_by_id | latency p95 | ms | 0.51 | 0.51 | 0.51 | 1 |
| record_by_id | latency p99 | ms | 0.529 | 0.529 | 0.529 | 1 |
| record_by_id | logical_write_bytes | bytes | 1476386 | 1476386 | 1476386 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2238.985 | 2238.985 | 2238.985 | 1 |
| records_list | cpu_ms | ms | 1210 | 1210 | 1210 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.185 | 2.185 | 2.185 | 1 |
| records_list | latency p50 | ms | 1.414 | 1.414 | 1.414 | 1 |
| records_list | latency p95 | ms | 1.507 | 1.507 | 1.507 | 1 |
| records_list | latency p99 | ms | 1.543 | 1.543 | 1.543 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 691.092 | 691.092 | 691.092 | 1 |
| schedule_add | cpu_ms | ms | 560 | 560 | 560 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.61 | 5.61 | 5.61 | 1 |
| schedule_add | latency p50 | ms | 1.041 | 1.041 | 1.041 | 1 |
| schedule_add | latency p95 | ms | 1.177 | 1.177 | 1.177 | 1 |
| schedule_add | latency p99 | ms | 1.92 | 1.92 | 1.92 | 1 |
| schedule_add | logical_write_bytes | bytes | 46925817 | 46925817 | 46925817 | 1 |
| schedule_add | physical_write_bytes | bytes | 49631232 | 49631232 | 49631232 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 896.082 | 896.082 | 896.082 | 1 |
| schedule_delete | cpu_ms | ms | 530 | 530 | 530 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.249 | 5.249 | 5.249 | 1 |
| schedule_delete | latency p50 | ms | 0.946 | 0.946 | 0.946 | 1 |
| schedule_delete | latency p95 | ms | 1.08 | 1.08 | 1.08 | 1 |
| schedule_delete | latency p99 | ms | 1.4 | 1.4 | 1.4 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39733740 | 39733740 | 39733740 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44113920 | 44113920 | 44113920 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1000.055 | 1000.055 | 1000.055 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.428 | 0.428 | 0.428 | 1 |
| schedules_list | latency p50 | ms | 0.347 | 0.347 | 0.347 | 1 |
| schedules_list | latency p95 | ms | 0.376 | 0.376 | 0.376 | 1 |
| schedules_list | latency p99 | ms | 0.391 | 0.391 | 0.391 | 1 |
| schedules_list | logical_write_bytes | bytes | 14196000 | 14196000 | 14196000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2689.315 | 2689.315 | 2689.315 | 1 |
| startup | data_ready max | ms | 1320.497 | 1320.497 | 1320.497 | 1 |
| startup | data_ready p50 | ms | 934.357 | 934.357 | 934.357 | 1 |
| startup | http_ready max | ms | 442.636 | 442.636 | 442.636 | 1 |
| startup | http_ready p50 | ms | 110.729 | 110.729 | 110.729 | 1 |
| whole_run | cgroup_peak | bytes | 253956096 | 253956096 | 253956096 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 280 | 280 | 280 | 1 |
| whole_run | cpu_ms | ms | 63020 | 63020 | 63020 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 194936832 | 194936832 | 194936832 | 1 |
