# A-prime (x86_64-syscalls)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T22:12:18+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1586258 | 1586258 | 1586258 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 185049088 | 185049088 | 185049088 | 1 |
| idle | pss | bytes | 149388288 | 149388288 | 149388288 | 1 |
| idle | rss | bytes | 151826432 | 151826432 | 151826432 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.704 | 0.704 | 0.704 | 1 |
| program_by_id | latency p50 | ms | 0.182 | 0.182 | 0.182 | 1 |
| program_by_id | latency p95 | ms | 0.247 | 0.247 | 0.247 | 1 |
| program_by_id | latency p99 | ms | 0.704 | 0.704 | 0.704 | 1 |
| program_by_id | logical_write_bytes | bytes | 27221 | 27221 | 27221 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 4260.751 | 4260.751 | 4260.751 | 1 |
| programs_all | cpu_ms | ms | 960 | 960 | 960 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 59.878 | 59.878 | 59.878 | 1 |
| programs_all | latency p50 | ms | 46.173 | 46.173 | 46.173 | 1 |
| programs_all | latency p95 | ms | 57.969 | 57.969 | 57.969 | 1 |
| programs_all | latency p99 | ms | 59.878 | 59.878 | 59.878 | 1 |
| programs_all | logical_write_bytes | bytes | 410633516 | 410633516 | 410633516 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 21.042 | 21.042 | 21.042 | 1 |
| programs_by_service | cpu_ms | ms | 10 | 10 | 10 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.24 | 1.24 | 1.24 | 1 |
| programs_by_service | latency p50 | ms | 0.689 | 0.689 | 0.689 | 1 |
| programs_by_service | latency p95 | ms | 0.757 | 0.757 | 0.757 | 1 |
| programs_by_service | latency p99 | ms | 1.24 | 1.24 | 1.24 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6308834 | 6308834 | 6308834 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 1401.496 | 1401.496 | 1401.496 | 1 |
| record_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 2.85 | 2.85 | 2.85 | 1 |
| record_by_id | latency p50 | ms | 0.22 | 0.22 | 0.22 | 1 |
| record_by_id | latency p95 | ms | 0.727 | 0.727 | 0.727 | 1 |
| record_by_id | latency p99 | ms | 2.85 | 2.85 | 2.85 | 1 |
| record_by_id | logical_write_bytes | bytes | 29544 | 29544 | 29544 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 20 | 20 | 20 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 40 | 40 | 40 | 1 |
| record_by_id | throughput | requests/s | 2531.855 | 2531.855 | 2531.855 | 1 |
| records_list | cpu_ms | ms | 3420 | 3420 | 3420 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 180.629 | 180.629 | 180.629 | 1 |
| records_list | latency p50 | ms | 170.013 | 170.013 | 170.013 | 1 |
| records_list | latency p95 | ms | 177.138 | 177.138 | 177.138 | 1 |
| records_list | latency p99 | ms | 180.629 | 180.629 | 180.629 | 1 |
| records_list | logical_write_bytes | bytes | 255476600 | 255476600 | 255476600 | 1 |
| records_list | physical_write_bytes | bytes | 606208 | 606208 | 606208 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 200020 | 200020 | 200020 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 598080 | 598080 | 598080 | 1 |
| records_list | throughput | requests/s | 5.845 | 5.845 | 5.845 | 1 |
| schedule_add | cpu_ms | ms | 30 | 30 | 30 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 32063916 | 32063916 | 32063916 | 1 |
| schedule_add | latency max | ms | 10.773 | 10.773 | 10.773 | 1 |
| schedule_add | latency p50 | ms | 7.367 | 7.367 | 7.367 | 1 |
| schedule_add | latency p95 | ms | 7.693 | 7.693 | 7.693 | 1 |
| schedule_add | latency p99 | ms | 10.773 | 10.773 | 10.773 | 1 |
| schedule_add | logical_write_bytes | bytes | 32100375 | 32100375 | 32100375 | 1 |
| schedule_add | physical_write_bytes | bytes | 32112640 | 32112640 | 32112640 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 40 | 40 | 40 | 1 |
| schedule_add | syscall_open | calls | 40 | 40 | 40 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 132.747 | 132.747 | 132.747 | 1 |
| schedule_delete | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 32029807 | 32029807 | 32029807 | 1 |
| schedule_delete | latency max | ms | 8.622 | 8.622 | 8.622 | 1 |
| schedule_delete | latency p50 | ms | 7.216 | 7.216 | 7.216 | 1 |
| schedule_delete | latency p95 | ms | 8.14 | 8.14 | 8.14 | 1 |
| schedule_delete | latency p99 | ms | 8.622 | 8.622 | 8.622 | 1 |
| schedule_delete | logical_write_bytes | bytes | 32034707 | 32034707 | 32034707 | 1 |
| schedule_delete | physical_write_bytes | bytes | 32079872 | 32079872 | 32079872 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 40 | 40 | 40 | 1 |
| schedule_delete | syscall_open | calls | 40 | 40 | 40 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 136.464 | 136.464 | 136.464 | 1 |
| schedules_list | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 3.674 | 3.674 | 3.674 | 1 |
| schedules_list | latency p50 | ms | 2.159 | 2.159 | 2.159 | 1 |
| schedules_list | latency p95 | ms | 2.477 | 2.477 | 2.477 | 1 |
| schedules_list | latency p99 | ms | 3.674 | 3.674 | 3.674 | 1 |
| schedules_list | logical_write_bytes | bytes | 25329480 | 25329480 | 25329480 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 439.68 | 439.68 | 439.68 | 1 |
| startup | data_ready | ms | 2674.822 | 2674.822 | 2674.822 | 1 |
| startup | file_write_bytes | bytes | 235052648 | 235052648 | 235052648 | 1 |
| startup | http_ready | ms | 23.409 | 23.409 | 23.409 | 1 |
| startup | syscall_fsync | calls | 472 | 472 | 472 | 1 |
| startup | syscall_open | calls | 20679 | 20679 | 20679 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 236 | 236 | 236 | 1 |
| startup | syscall_stat | calls | 60016 | 60016 | 60016 | 1 |
| whole_run | cgroup_peak | bytes | 293416960 | 293416960 | 293416960 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 230 | 230 | 230 | 1 |
| whole_run | cpu_ms | ms | 6740 | 6740 | 6740 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 255238144 | 255238144 | 255238144 | 1 |
