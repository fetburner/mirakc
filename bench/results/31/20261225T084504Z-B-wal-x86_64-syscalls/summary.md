# B-wal (x86_64-syscalls)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:45:04+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 24686592 | 24686592 | 24686592 | 1 |
| idle | cgroup_current | bytes | 171421696 | 171421696 | 171421696 | 1 |
| idle | pss | bytes | 136859648 | 136859648 | 136859648 | 1 |
| idle | rss | bytes | 139374592 | 139374592 | 139374592 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.51 | 0.51 | 0.51 | 1 |
| program_by_id | latency p50 | ms | 0.234 | 0.234 | 0.234 | 1 |
| program_by_id | latency p95 | ms | 0.263 | 0.263 | 0.263 | 1 |
| program_by_id | latency p99 | ms | 0.51 | 0.51 | 0.51 | 1 |
| program_by_id | logical_write_bytes | bytes | 27123 | 27123 | 27123 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 3749.45 | 3749.45 | 3749.45 | 1 |
| programs_all | cpu_ms | ms | 1140 | 1140 | 1140 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 71.503 | 71.503 | 71.503 | 1 |
| programs_all | latency p50 | ms | 51.089 | 51.089 | 51.089 | 1 |
| programs_all | latency p95 | ms | 69.129 | 69.129 | 69.129 | 1 |
| programs_all | latency p99 | ms | 71.503 | 71.503 | 71.503 | 1 |
| programs_all | logical_write_bytes | bytes | 410636564 | 410636564 | 410636564 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 17.613 | 17.613 | 17.613 | 1 |
| programs_by_service | cpu_ms | ms | 20 | 20 | 20 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.579 | 3.579 | 3.579 | 1 |
| programs_by_service | latency p50 | ms | 0.833 | 0.833 | 0.833 | 1 |
| programs_by_service | latency p95 | ms | 3.524 | 3.524 | 3.524 | 1 |
| programs_by_service | latency p99 | ms | 3.579 | 3.579 | 3.579 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6184625 | 6184625 | 6184625 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 900.396 | 900.396 | 900.396 | 1 |
| record_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 2.306 | 2.306 | 2.306 | 1 |
| record_by_id | latency p50 | ms | 0.279 | 0.279 | 0.279 | 1 |
| record_by_id | latency p95 | ms | 0.435 | 0.435 | 0.435 | 1 |
| record_by_id | latency p99 | ms | 2.306 | 2.306 | 2.306 | 1 |
| record_by_id | logical_write_bytes | bytes | 29389 | 29389 | 29389 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 39 | 39 | 39 | 1 |
| record_by_id | throughput | requests/s | 2467.605 | 2467.605 | 2467.605 | 1 |
| records_list | cpu_ms | ms | 2240 | 2240 | 2240 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 119.894 | 119.894 | 119.894 | 1 |
| records_list | latency p50 | ms | 112.074 | 112.074 | 112.074 | 1 |
| records_list | latency p95 | ms | 118.208 | 118.208 | 118.208 | 1 |
| records_list | latency p99 | ms | 119.894 | 119.894 | 119.894 | 1 |
| records_list | logical_write_bytes | bytes | 254872860 | 254872860 | 254872860 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 377040 | 377040 | 377040 | 1 |
| records_list | throughput | requests/s | 8.926 | 8.926 | 8.926 | 1 |
| schedule_add | cpu_ms | ms | 10 | 10 | 10 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 741600 | 741600 | 741600 | 1 |
| schedule_add | latency max | ms | 3.046 | 3.046 | 3.046 | 1 |
| schedule_add | latency p50 | ms | 0.798 | 0.798 | 0.798 | 1 |
| schedule_add | latency p95 | ms | 1.516 | 1.516 | 1.516 | 1 |
| schedule_add | latency p99 | ms | 3.046 | 3.046 | 3.046 | 1 |
| schedule_add | logical_write_bytes | bytes | 774985 | 774985 | 774985 | 1 |
| schedule_add | physical_write_bytes | bytes | 827392 | 827392 | 827392 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 1020.286 | 1020.286 | 1020.286 | 1 |
| schedule_delete | cpu_ms | ms | 10 | 10 | 10 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 523240 | 523240 | 523240 | 1 |
| schedule_delete | latency max | ms | 1.73 | 1.73 | 1.73 | 1 |
| schedule_delete | latency p50 | ms | 0.693 | 0.693 | 0.693 | 1 |
| schedule_delete | latency p95 | ms | 1.458 | 1.458 | 1.458 | 1 |
| schedule_delete | latency p99 | ms | 1.73 | 1.73 | 1.73 | 1 |
| schedule_delete | logical_write_bytes | bytes | 528028 | 528028 | 528028 | 1 |
| schedule_delete | physical_write_bytes | bytes | 610304 | 610304 | 610304 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 1171.409 | 1171.409 | 1171.409 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.797 | 4.797 | 4.797 | 1 |
| schedules_list | latency p50 | ms | 2.77 | 2.77 | 2.77 | 1 |
| schedules_list | latency p95 | ms | 2.86 | 2.86 | 2.86 | 1 |
| schedules_list | latency p99 | ms | 4.797 | 4.797 | 4.797 | 1 |
| schedules_list | logical_write_bytes | bytes | 26387820 | 26387820 | 26387820 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 343.936 | 343.936 | 343.936 | 1 |
| startup | data_ready | ms | 651.337 | 651.337 | 651.337 | 1 |
| startup | file_write_bytes | bytes | 25123784 | 25123784 | 25123784 | 1 |
| startup | http_ready | ms | 22.797 | 22.797 | 22.797 | 1 |
| startup | syscall_fsync | calls | 109 | 109 | 109 | 1 |
| startup | syscall_open | calls | 119 | 119 | 119 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 3 | 3 | 3 | 1 |
| startup | syscall_stat | calls | 11162 | 11162 | 11162 | 1 |
| whole_run | cgroup_peak | bytes | 289894400 | 289894400 | 289894400 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 4420 | 4420 | 4420 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 252899328 | 252899328 | 252899328 | 1 |
