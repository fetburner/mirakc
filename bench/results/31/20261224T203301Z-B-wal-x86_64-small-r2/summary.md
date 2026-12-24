# B-wal (x86_64-small-r2)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:33:02+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2928640 | 2928640 | 2928640 | 1 |
| idle | cgroup_current | bytes | 167596032 | 167596032 | 167596032 | 1 |
| idle | pss | bytes | 112076800 | 112076800 | 112076800 | 1 |
| idle | rss | bytes | 114417664 | 114417664 | 114417664 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.345 | 0.345 | 0.345 | 1 |
| program_by_id | latency p50 | ms | 0.253 | 0.253 | 0.253 | 1 |
| program_by_id | latency p95 | ms | 0.286 | 0.286 | 0.286 | 1 |
| program_by_id | latency p99 | ms | 0.31 | 0.31 | 0.31 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393408 | 1393408 | 1393408 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3617.698 | 3617.698 | 3617.698 | 1 |
| programs_all | cpu_ms | ms | 67030 | 67030 | 67030 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 89.588 | 89.588 | 89.588 | 1 |
| programs_all | latency p50 | ms | 63.244 | 63.244 | 63.244 | 1 |
| programs_all | latency p95 | ms | 75.709 | 75.709 | 75.709 | 1 |
| programs_all | latency p99 | ms | 78.326 | 78.326 | 78.326 | 1 |
| programs_all | logical_write_bytes | bytes | 20531847712 | 20531847712 | 20531847712 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.983 | 14.983 | 14.983 | 1 |
| programs_by_service | cpu_ms | ms | 850 | 850 | 850 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.313 | 2.313 | 2.313 | 1 |
| programs_by_service | latency p50 | ms | 1.048 | 1.048 | 1.048 | 1 |
| programs_by_service | latency p95 | ms | 1.186 | 1.186 | 1.186 | 1 |
| programs_by_service | latency p99 | ms | 1.276 | 1.276 | 1.276 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310853652 | 310853652 | 310853652 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 924.984 | 924.984 | 924.984 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.746 | 0.746 | 0.746 | 1 |
| record_by_id | latency p50 | ms | 0.382 | 0.382 | 0.382 | 1 |
| record_by_id | latency p95 | ms | 0.422 | 0.422 | 0.422 | 1 |
| record_by_id | latency p99 | ms | 0.437 | 0.437 | 0.437 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480466 | 1480466 | 1480466 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2487.705 | 2487.705 | 2487.705 | 1 |
| records_list | cpu_ms | ms | 1460 | 1460 | 1460 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.016 | 2.016 | 2.016 | 1 |
| records_list | latency p50 | ms | 1.638 | 1.638 | 1.638 | 1 |
| records_list | latency p95 | ms | 1.706 | 1.706 | 1.706 | 1 |
| records_list | latency p99 | ms | 1.775 | 1.775 | 1.775 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 600.504 | 600.504 | 600.504 | 1 |
| schedule_add | cpu_ms | ms | 470 | 470 | 470 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.577 | 8.577 | 8.577 | 1 |
| schedule_add | latency p50 | ms | 0.824 | 0.824 | 0.824 | 1 |
| schedule_add | latency p95 | ms | 1.052 | 1.052 | 1.052 | 1 |
| schedule_add | latency p99 | ms | 3.277 | 3.277 | 3.277 | 1 |
| schedule_add | logical_write_bytes | bytes | 46618413 | 46618413 | 46618413 | 1 |
| schedule_add | physical_write_bytes | bytes | 49307648 | 49307648 | 49307648 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1110.357 | 1110.357 | 1110.357 | 1 |
| schedule_delete | cpu_ms | ms | 420 | 420 | 420 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 6.571 | 6.571 | 6.571 | 1 |
| schedule_delete | latency p50 | ms | 0.698 | 0.698 | 0.698 | 1 |
| schedule_delete | latency p95 | ms | 0.87 | 0.87 | 0.87 | 1 |
| schedule_delete | latency p99 | ms | 2.761 | 2.761 | 2.761 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39912660 | 39912660 | 39912660 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44290048 | 44290048 | 44290048 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1313.317 | 1313.317 | 1313.317 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.525 | 0.525 | 0.525 | 1 |
| schedules_list | latency p50 | ms | 0.295 | 0.295 | 0.295 | 1 |
| schedules_list | latency p95 | ms | 0.375 | 0.375 | 0.375 | 1 |
| schedules_list | latency p99 | ms | 0.419 | 0.419 | 0.419 | 1 |
| schedules_list | logical_write_bytes | bytes | 12426000 | 12426000 | 12426000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3057.205 | 3057.205 | 3057.205 | 1 |
| startup | data_ready max | ms | 691.235 | 691.235 | 691.235 | 1 |
| startup | data_ready p50 | ms | 663.781 | 663.781 | 663.781 | 1 |
| startup | http_ready max | ms | 92.369 | 92.369 | 92.369 | 1 |
| startup | http_ready p50 | ms | 87.345 | 87.345 | 87.345 | 1 |
| whole_run | cgroup_peak | bytes | 292810752 | 292810752 | 292810752 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 78420 | 78420 | 78420 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 234139648 | 234139648 | 234139648 | 1 |
