# A-prime (aarch64-syscalls)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T08:01:07+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1609941 | 1609941 | 1609941 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 196268032 | 196268032 | 196268032 | 1 |
| idle | pss | bytes | 158837760 | 158837760 | 158837760 | 1 |
| idle | rss | bytes | 160514048 | 160514048 | 160514048 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.561 | 0.561 | 0.561 | 1 |
| program_by_id | latency p50 | ms | 0.091 | 0.091 | 0.091 | 1 |
| program_by_id | latency p95 | ms | 0.14 | 0.14 | 0.14 | 1 |
| program_by_id | latency p99 | ms | 0.561 | 0.561 | 0.561 | 1 |
| program_by_id | logical_write_bytes | bytes | 30331 | 30331 | 30331 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 7905.488 | 7905.488 | 7905.488 | 1 |
| programs_all | cpu_ms | ms | 810 | 810 | 810 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 44.804 | 44.804 | 44.804 | 1 |
| programs_all | latency p50 | ms | 39.232 | 39.232 | 39.232 | 1 |
| programs_all | latency p95 | ms | 40.43 | 40.43 | 40.43 | 1 |
| programs_all | latency p99 | ms | 44.804 | 44.804 | 44.804 | 1 |
| programs_all | logical_write_bytes | bytes | 410633316 | 410633316 | 410633316 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 25.29 | 25.29 | 25.29 | 1 |
| programs_by_service | cpu_ms | ms | 10 | 10 | 10 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.254 | 1.254 | 1.254 | 1 |
| programs_by_service | latency p50 | ms | 0.61 | 0.61 | 0.61 | 1 |
| programs_by_service | latency p95 | ms | 0.872 | 0.872 | 0.872 | 1 |
| programs_by_service | latency p99 | ms | 1.254 | 1.254 | 1.254 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6130276 | 6130276 | 6130276 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 1513.319 | 1513.319 | 1513.319 | 1 |
| record_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 2.173 | 2.173 | 2.173 | 1 |
| record_by_id | latency p50 | ms | 0.125 | 0.125 | 0.125 | 1 |
| record_by_id | latency p95 | ms | 0.334 | 0.334 | 0.334 | 1 |
| record_by_id | latency p99 | ms | 2.173 | 2.173 | 2.173 | 1 |
| record_by_id | logical_write_bytes | bytes | 29153 | 29153 | 29153 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 20 | 20 | 20 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 40 | 40 | 40 | 1 |
| record_by_id | throughput | requests/s | 4016.16 | 4016.16 | 4016.16 | 1 |
| records_list | cpu_ms | ms | 2420 | 2420 | 2420 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 126.589 | 126.589 | 126.589 | 1 |
| records_list | latency p50 | ms | 121.082 | 121.082 | 121.082 | 1 |
| records_list | latency p95 | ms | 125.35 | 125.35 | 125.35 | 1 |
| records_list | latency p99 | ms | 126.589 | 126.589 | 126.589 | 1 |
| records_list | logical_write_bytes | bytes | 255476600 | 255476600 | 255476600 | 1 |
| records_list | physical_write_bytes | bytes | 602112 | 602112 | 602112 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 200020 | 200020 | 200020 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 598080 | 598080 | 598080 | 1 |
| records_list | throughput | requests/s | 8.222 | 8.222 | 8.222 | 1 |
| schedule_add | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 32529905 | 32529905 | 32529905 | 1 |
| schedule_add | latency max | ms | 10.46 | 10.46 | 10.46 | 1 |
| schedule_add | latency p50 | ms | 3.002 | 3.002 | 3.002 | 1 |
| schedule_add | latency p95 | ms | 7.521 | 7.521 | 7.521 | 1 |
| schedule_add | latency p99 | ms | 10.46 | 10.46 | 10.46 | 1 |
| schedule_add | logical_write_bytes | bytes | 32563911 | 32563911 | 32563911 | 1 |
| schedule_add | physical_write_bytes | bytes | 32571392 | 32571392 | 32571392 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 40 | 40 | 40 | 1 |
| schedule_add | syscall_open | calls | 40 | 40 | 40 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 221.611 | 221.611 | 221.611 | 1 |
| schedule_delete | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 32498222 | 32498222 | 32498222 | 1 |
| schedule_delete | latency max | ms | 7.412 | 7.412 | 7.412 | 1 |
| schedule_delete | latency p50 | ms | 4.093 | 4.093 | 4.093 | 1 |
| schedule_delete | latency p95 | ms | 7.2 | 7.2 | 7.2 | 1 |
| schedule_delete | latency p99 | ms | 7.412 | 7.412 | 7.412 | 1 |
| schedule_delete | logical_write_bytes | bytes | 32503138 | 32503138 | 32503138 | 1 |
| schedule_delete | physical_write_bytes | bytes | 32542720 | 32542720 | 32542720 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 40 | 40 | 40 | 1 |
| schedule_delete | syscall_open | calls | 40 | 40 | 40 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 213.816 | 213.816 | 213.816 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 6.677 | 6.677 | 6.677 | 1 |
| schedules_list | latency p50 | ms | 2.545 | 2.545 | 2.545 | 1 |
| schedules_list | latency p95 | ms | 3.007 | 3.007 | 3.007 | 1 |
| schedules_list | latency p99 | ms | 6.677 | 6.677 | 6.677 | 1 |
| schedules_list | logical_write_bytes | bytes | 25815880 | 25815880 | 25815880 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 356.721 | 356.721 | 356.721 | 1 |
| startup | data_ready | ms | 1643.276 | 1643.276 | 1643.276 | 1 |
| startup | file_write_bytes | bytes | 238202148 | 238202148 | 238202148 | 1 |
| startup | http_ready | ms | 22.395 | 22.395 | 22.395 | 1 |
| startup | syscall_fsync | calls | 472 | 472 | 472 | 1 |
| startup | syscall_open | calls | 20679 | 20679 | 20679 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 236 | 236 | 236 | 1 |
| startup | syscall_stat | calls | 60016 | 60016 | 60016 | 1 |
| whole_run | cgroup_peak | bytes | 307175424 | 307175424 | 307175424 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 120 | 120 | 120 | 1 |
| whole_run | cpu_ms | ms | 4840 | 4840 | 4840 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 266121216 | 266121216 | 266121216 | 1 |
