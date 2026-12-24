# B-wal (aarch64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:17:22+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2912256 | 2912256 | 2912256 | 1 |
| idle | cgroup_current | bytes | 172412928 | 172412928 | 172412928 | 1 |
| idle | pss | bytes | 117756928 | 117756928 | 117756928 | 1 |
| idle | rss | bytes | 119496704 | 119496704 | 119496704 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.456 | 0.456 | 0.456 | 1 |
| program_by_id | latency p50 | ms | 0.298 | 0.298 | 0.298 | 1 |
| program_by_id | latency p95 | ms | 0.334 | 0.334 | 0.334 | 1 |
| program_by_id | latency p99 | ms | 0.353 | 0.353 | 0.353 | 1 |
| program_by_id | logical_write_bytes | bytes | 1382880 | 1382880 | 1382880 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3097.266 | 3097.266 | 3097.266 | 1 |
| programs_all | cpu_ms | ms | 56380 | 56380 | 56380 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 68.776 | 68.776 | 68.776 | 1 |
| programs_all | latency p50 | ms | 53.937 | 53.937 | 53.937 | 1 |
| programs_all | latency p95 | ms | 59.698 | 59.698 | 59.698 | 1 |
| programs_all | latency p99 | ms | 61.509 | 61.509 | 61.509 | 1 |
| programs_all | logical_write_bytes | bytes | 20531734872 | 20531734872 | 20531734872 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.468 | 18.468 | 18.468 | 1 |
| programs_by_service | cpu_ms | ms | 830 | 830 | 830 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.018 | 3.018 | 3.018 | 1 |
| programs_by_service | latency p50 | ms | 1.016 | 1.016 | 1.016 | 1 |
| programs_by_service | latency p95 | ms | 1.149 | 1.149 | 1.149 | 1 |
| programs_by_service | latency p99 | ms | 1.236 | 1.236 | 1.236 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310932524 | 310932524 | 310932524 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 949.858 | 949.858 | 949.858 | 1 |
| record_by_id | cpu_ms | ms | 200 | 200 | 200 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.566 | 0.566 | 0.566 | 1 |
| record_by_id | latency p50 | ms | 0.378 | 0.378 | 0.378 | 1 |
| record_by_id | latency p95 | ms | 0.466 | 0.466 | 0.466 | 1 |
| record_by_id | latency p99 | ms | 0.506 | 0.506 | 0.506 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482837 | 1482837 | 1482837 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2438.879 | 2438.879 | 2438.879 | 1 |
| records_list | cpu_ms | ms | 1200 | 1200 | 1200 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.61 | 1.61 | 1.61 | 1 |
| records_list | latency p50 | ms | 1.356 | 1.356 | 1.356 | 1 |
| records_list | latency p95 | ms | 1.505 | 1.505 | 1.505 | 1 |
| records_list | latency p99 | ms | 1.536 | 1.536 | 1.536 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 704.465 | 704.465 | 704.465 | 1 |
| schedule_add | cpu_ms | ms | 560 | 560 | 560 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.089 | 5.089 | 5.089 | 1 |
| schedule_add | latency p50 | ms | 0.98 | 0.98 | 0.98 | 1 |
| schedule_add | latency p95 | ms | 1.18 | 1.18 | 1.18 | 1 |
| schedule_add | latency p99 | ms | 1.956 | 1.956 | 1.956 | 1 |
| schedule_add | logical_write_bytes | bytes | 46835725 | 46835725 | 46835725 | 1 |
| schedule_add | physical_write_bytes | bytes | 49381376 | 49381376 | 49381376 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 944.282 | 944.282 | 944.282 | 1 |
| schedule_delete | cpu_ms | ms | 490 | 490 | 490 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.999 | 4.999 | 4.999 | 1 |
| schedule_delete | latency p50 | ms | 0.833 | 0.833 | 0.833 | 1 |
| schedule_delete | latency p95 | ms | 1.031 | 1.031 | 1.031 | 1 |
| schedule_delete | latency p99 | ms | 1.463 | 1.463 | 1.463 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39728356 | 39728356 | 39728356 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44052480 | 44052480 | 44052480 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1114.522 | 1114.522 | 1114.522 | 1 |
| schedules_list | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.478 | 0.478 | 0.478 | 1 |
| schedules_list | latency p50 | ms | 0.379 | 0.379 | 0.379 | 1 |
| schedules_list | latency p95 | ms | 0.414 | 0.414 | 0.414 | 1 |
| schedules_list | latency p99 | ms | 0.433 | 0.433 | 0.433 | 1 |
| schedules_list | logical_write_bytes | bytes | 14222000 | 14222000 | 14222000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2476.014 | 2476.014 | 2476.014 | 1 |
| startup | data_ready max | ms | 1357.071 | 1357.071 | 1357.071 | 1 |
| startup | data_ready p50 | ms | 874.497 | 874.497 | 874.497 | 1 |
| startup | http_ready max | ms | 781.832 | 781.832 | 781.832 | 1 |
| startup | http_ready p50 | ms | 64.421 | 64.421 | 64.421 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 280 | 280 | 280 | 1 |
| whole_run | cpu_ms | ms | 66410 | 66410 | 66410 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 226103296 | 226103296 | 226103296 | 1 |
