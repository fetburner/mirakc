# B-delete (x86_64-syscalls)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T22:15:40+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 24653824 | 24653824 | 24653824 | 1 |
| idle | cgroup_current | bytes | 198590464 | 198590464 | 198590464 | 1 |
| idle | pss | bytes | 165242880 | 165242880 | 165242880 | 1 |
| idle | rss | bytes | 167755776 | 167755776 | 167755776 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.831 | 0.831 | 0.831 | 1 |
| program_by_id | latency p50 | ms | 0.127 | 0.127 | 0.127 | 1 |
| program_by_id | latency p95 | ms | 0.185 | 0.185 | 0.185 | 1 |
| program_by_id | latency p99 | ms | 0.831 | 0.831 | 0.831 | 1 |
| program_by_id | logical_write_bytes | bytes | 27221 | 27221 | 27221 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 5565.43 | 5565.43 | 5565.43 | 1 |
| programs_all | cpu_ms | ms | 1180 | 1180 | 1180 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 68.501 | 68.501 | 68.501 | 1 |
| programs_all | latency p50 | ms | 52.923 | 52.923 | 52.923 | 1 |
| programs_all | latency p95 | ms | 68.141 | 68.141 | 68.141 | 1 |
| programs_all | latency p99 | ms | 68.501 | 68.501 | 68.501 | 1 |
| programs_all | logical_write_bytes | bytes | 410634692 | 410634692 | 410634692 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 17.137 | 17.137 | 17.137 | 1 |
| programs_by_service | cpu_ms | ms | 20 | 20 | 20 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.217 | 3.217 | 3.217 | 1 |
| programs_by_service | latency p50 | ms | 0.699 | 0.699 | 0.699 | 1 |
| programs_by_service | latency p95 | ms | 0.887 | 0.887 | 0.887 | 1 |
| programs_by_service | latency p99 | ms | 3.217 | 3.217 | 3.217 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6308834 | 6308834 | 6308834 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 1164.249 | 1164.249 | 1164.249 | 1 |
| record_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.977 | 1.977 | 1.977 | 1 |
| record_by_id | latency p50 | ms | 0.283 | 0.283 | 0.283 | 1 |
| record_by_id | latency p95 | ms | 1.153 | 1.153 | 1.153 | 1 |
| record_by_id | latency p99 | ms | 1.977 | 1.977 | 1.977 | 1 |
| record_by_id | logical_write_bytes | bytes | 29544 | 29544 | 29544 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 76 | 76 | 76 | 1 |
| record_by_id | throughput | requests/s | 2397.439 | 2397.439 | 2397.439 | 1 |
| records_list | cpu_ms | ms | 2050 | 2050 | 2050 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 108.382 | 108.382 | 108.382 | 1 |
| records_list | latency p50 | ms | 102.934 | 102.934 | 102.934 | 1 |
| records_list | latency p95 | ms | 107.651 | 107.651 | 107.651 | 1 |
| records_list | latency p99 | ms | 108.382 | 108.382 | 108.382 | 1 |
| records_list | logical_write_bytes | bytes | 254872860 | 254872860 | 254872860 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 377080 | 377080 | 377080 | 1 |
| records_list | throughput | requests/s | 9.695 | 9.695 | 9.695 | 1 |
| schedule_add | cpu_ms | ms | 20 | 20 | 20 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 1691424 | 1691424 | 1691424 | 1 |
| schedule_add | latency max | ms | 3.451 | 3.451 | 3.451 | 1 |
| schedule_add | latency p50 | ms | 1.536 | 1.536 | 1.536 | 1 |
| schedule_add | latency p95 | ms | 1.721 | 1.721 | 1.721 | 1 |
| schedule_add | latency p99 | ms | 3.451 | 3.451 | 3.451 | 1 |
| schedule_add | logical_write_bytes | bytes | 1728638 | 1728638 | 1728638 | 1 |
| schedule_add | physical_write_bytes | bytes | 1847296 | 1847296 | 1847296 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 100 | 100 | 100 | 1 |
| schedule_add | syscall_open | calls | 60 | 60 | 60 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_stat | calls | 80 | 80 | 80 | 1 |
| schedule_add | throughput | requests/s | 605.498 | 605.498 | 605.498 | 1 |
| schedule_delete | cpu_ms | ms | 10 | 10 | 10 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 1240480 | 1240480 | 1240480 | 1 |
| schedule_delete | latency max | ms | 2.161 | 2.161 | 2.161 | 1 |
| schedule_delete | latency p50 | ms | 1.333 | 1.333 | 1.333 | 1 |
| schedule_delete | latency p95 | ms | 1.545 | 1.545 | 1.545 | 1 |
| schedule_delete | latency p99 | ms | 2.161 | 2.161 | 2.161 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1245268 | 1245268 | 1245268 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1396736 | 1396736 | 1396736 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 100 | 100 | 100 | 1 |
| schedule_delete | syscall_open | calls | 60 | 60 | 60 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_stat | calls | 80 | 80 | 80 | 1 |
| schedule_delete | throughput | requests/s | 709.997 | 709.997 | 709.997 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.414 | 4.414 | 4.414 | 1 |
| schedules_list | latency p50 | ms | 2.774 | 2.774 | 2.774 | 1 |
| schedules_list | latency p95 | ms | 3.414 | 3.414 | 3.414 | 1 |
| schedules_list | latency p99 | ms | 4.414 | 4.414 | 4.414 | 1 |
| schedules_list | logical_write_bytes | bytes | 25329480 | 25329480 | 25329480 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 340.026 | 340.026 | 340.026 | 1 |
| startup | data_ready | ms | 663.099 | 663.099 | 663.099 | 1 |
| startup | file_write_bytes | bytes | 27130692 | 27130692 | 27130692 | 1 |
| startup | http_ready | ms | 24.903 | 24.903 | 24.903 | 1 |
| startup | syscall_fsync | calls | 511 | 511 | 511 | 1 |
| startup | syscall_open | calls | 418 | 418 | 418 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 3 | 3 | 3 | 1 |
| startup | syscall_stat | calls | 12040 | 12040 | 12040 | 1 |
| whole_run | cgroup_peak | bytes | 308301824 | 308301824 | 308301824 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 4280 | 4280 | 4280 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 273014784 | 273014784 | 273014784 | 1 |
