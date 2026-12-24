# B-wal (aarch64-syscalls)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:38:09+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 24608768 | 24608768 | 24608768 | 1 |
| idle | cgroup_current | bytes | 179634176 | 179634176 | 179634176 | 1 |
| idle | pss | bytes | 143565824 | 143565824 | 143565824 | 1 |
| idle | rss | bytes | 145305600 | 145305600 | 145305600 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.726 | 0.726 | 0.726 | 1 |
| program_by_id | latency p50 | ms | 0.246 | 0.246 | 0.246 | 1 |
| program_by_id | latency p95 | ms | 0.29 | 0.29 | 0.29 | 1 |
| program_by_id | latency p99 | ms | 0.726 | 0.726 | 0.726 | 1 |
| program_by_id | logical_write_bytes | bytes | 27978 | 27978 | 27978 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 3358.559 | 3358.559 | 3358.559 | 1 |
| programs_all | cpu_ms | ms | 1080 | 1080 | 1080 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 62.213 | 62.213 | 62.213 | 1 |
| programs_all | latency p50 | ms | 52.391 | 52.391 | 52.391 | 1 |
| programs_all | latency p95 | ms | 60.873 | 60.873 | 60.873 | 1 |
| programs_all | latency p99 | ms | 62.213 | 62.213 | 62.213 | 1 |
| programs_all | logical_write_bytes | bytes | 410635012 | 410635012 | 410635012 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 18.73 | 18.73 | 18.73 | 1 |
| programs_by_service | cpu_ms | ms | 20 | 20 | 20 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.432 | 3.432 | 3.432 | 1 |
| programs_by_service | latency p50 | ms | 0.916 | 0.916 | 0.916 | 1 |
| programs_by_service | latency p95 | ms | 1.422 | 1.422 | 1.422 | 1 |
| programs_by_service | latency p99 | ms | 3.432 | 3.432 | 3.432 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6191016 | 6191016 | 6191016 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 909.431 | 909.431 | 909.431 | 1 |
| record_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.985 | 0.985 | 0.985 | 1 |
| record_by_id | latency p50 | ms | 0.397 | 0.397 | 0.397 | 1 |
| record_by_id | latency p95 | ms | 0.555 | 0.555 | 0.555 | 1 |
| record_by_id | latency p99 | ms | 0.985 | 0.985 | 0.985 | 1 |
| record_by_id | logical_write_bytes | bytes | 29661 | 29661 | 29661 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 38 | 38 | 38 | 1 |
| record_by_id | throughput | requests/s | 2215.012 | 2215.012 | 2215.012 | 1 |
| records_list | cpu_ms | ms | 1880 | 1880 | 1880 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 97.277 | 97.277 | 97.277 | 1 |
| records_list | latency p50 | ms | 94.946 | 94.946 | 94.946 | 1 |
| records_list | latency p95 | ms | 95.267 | 95.267 | 95.267 | 1 |
| records_list | latency p99 | ms | 97.277 | 97.277 | 97.277 | 1 |
| records_list | logical_write_bytes | bytes | 254872860 | 254872860 | 254872860 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 377040 | 377040 | 377040 | 1 |
| records_list | throughput | requests/s | 10.522 | 10.522 | 10.522 | 1 |
| schedule_add | cpu_ms | ms | 0 | 0 | 0 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 803400 | 803400 | 803400 | 1 |
| schedule_add | latency max | ms | 2.885 | 2.885 | 2.885 | 1 |
| schedule_add | latency p50 | ms | 0.861 | 0.861 | 0.861 | 1 |
| schedule_add | latency p95 | ms | 2.571 | 2.571 | 2.571 | 1 |
| schedule_add | latency p99 | ms | 2.885 | 2.885 | 2.885 | 1 |
| schedule_add | logical_write_bytes | bytes | 837028 | 837028 | 837028 | 1 |
| schedule_add | physical_write_bytes | bytes | 888832 | 888832 | 888832 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 915.245 | 915.245 | 915.245 | 1 |
| schedule_delete | cpu_ms | ms | 20 | 20 | 20 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 482040 | 482040 | 482040 | 1 |
| schedule_delete | latency max | ms | 1.704 | 1.704 | 1.704 | 1 |
| schedule_delete | latency p50 | ms | 0.735 | 0.735 | 0.735 | 1 |
| schedule_delete | latency p95 | ms | 0.894 | 0.894 | 0.894 | 1 |
| schedule_delete | latency p99 | ms | 1.704 | 1.704 | 1.704 | 1 |
| schedule_delete | logical_write_bytes | bytes | 486820 | 486820 | 486820 | 1 |
| schedule_delete | physical_write_bytes | bytes | 569344 | 569344 | 569344 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 1218.76 | 1218.76 | 1218.76 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.56 | 4.56 | 4.56 | 1 |
| schedules_list | latency p50 | ms | 3.439 | 3.439 | 3.439 | 1 |
| schedules_list | latency p95 | ms | 3.726 | 3.726 | 3.726 | 1 |
| schedules_list | latency p99 | ms | 4.56 | 4.56 | 4.56 | 1 |
| schedules_list | logical_write_bytes | bytes | 25490380 | 25490380 | 25490380 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 282.118 | 282.118 | 282.118 | 1 |
| startup | data_ready | ms | 593.364 | 593.364 | 593.364 | 1 |
| startup | file_write_bytes | bytes | 25127904 | 25127904 | 25127904 | 1 |
| startup | http_ready | ms | 23.334 | 23.334 | 23.334 | 1 |
| startup | syscall_fsync | calls | 109 | 109 | 109 | 1 |
| startup | syscall_open | calls | 119 | 119 | 119 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 3 | 3 | 3 | 1 |
| startup | syscall_stat | calls | 11162 | 11162 | 11162 | 1 |
| whole_run | cgroup_peak | bytes | 302825472 | 302825472 | 302825472 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 220 | 220 | 220 | 1 |
| whole_run | cpu_ms | ms | 3980 | 3980 | 3980 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 268304384 | 268304384 | 268304384 | 1 |
