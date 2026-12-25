# A (aarch64-syscalls)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T07:59:11+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1610235 | 1610235 | 1610235 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 164859904 | 164859904 | 164859904 | 1 |
| idle | pss | bytes | 127085568 | 127085568 | 127085568 | 1 |
| idle | rss | bytes | 128761856 | 128761856 | 128761856 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.627 | 0.627 | 0.627 | 1 |
| program_by_id | latency p50 | ms | 0.094 | 0.094 | 0.094 | 1 |
| program_by_id | latency p95 | ms | 0.15 | 0.15 | 0.15 | 1 |
| program_by_id | latency p99 | ms | 0.627 | 0.627 | 0.627 | 1 |
| program_by_id | logical_write_bytes | bytes | 30331 | 30331 | 30331 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 7617.022 | 7617.022 | 7617.022 | 1 |
| programs_all | cpu_ms | ms | 850 | 850 | 850 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 48.253 | 48.253 | 48.253 | 1 |
| programs_all | latency p50 | ms | 41.204 | 41.204 | 41.204 | 1 |
| programs_all | latency p95 | ms | 44.147 | 44.147 | 44.147 | 1 |
| programs_all | latency p99 | ms | 48.253 | 48.253 | 48.253 | 1 |
| programs_all | logical_write_bytes | bytes | 410633876 | 410633876 | 410633876 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 24.042 | 24.042 | 24.042 | 1 |
| programs_by_service | cpu_ms | ms | 20 | 20 | 20 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.066 | 1.066 | 1.066 | 1 |
| programs_by_service | latency p50 | ms | 0.583 | 0.583 | 0.583 | 1 |
| programs_by_service | latency p95 | ms | 0.828 | 0.828 | 0.828 | 1 |
| programs_by_service | latency p99 | ms | 1.066 | 1.066 | 1.066 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6130276 | 6130276 | 6130276 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 1560.128 | 1560.128 | 1560.128 | 1 |
| record_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 3.083 | 3.083 | 3.083 | 1 |
| record_by_id | latency p50 | ms | 0.134 | 0.134 | 0.134 | 1 |
| record_by_id | latency p95 | ms | 0.628 | 0.628 | 0.628 | 1 |
| record_by_id | latency p99 | ms | 3.083 | 3.083 | 3.083 | 1 |
| record_by_id | logical_write_bytes | bytes | 29153 | 29153 | 29153 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 20 | 20 | 20 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 56 | 56 | 56 | 1 |
| record_by_id | throughput | requests/s | 3127.569 | 3127.569 | 3127.569 | 1 |
| records_list | cpu_ms | ms | 6350 | 6350 | 6350 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 372.281 | 372.281 | 372.281 | 1 |
| records_list | latency p50 | ms | 330.67 | 330.67 | 330.67 | 1 |
| records_list | latency p95 | ms | 359.632 | 359.632 | 359.632 | 1 |
| records_list | latency p99 | ms | 372.281 | 372.281 | 372.281 | 1 |
| records_list | logical_write_bytes | bytes | 257028384 | 257028384 | 257028384 | 1 |
| records_list | physical_write_bytes | bytes | 606208 | 606208 | 606208 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 200020 | 200020 | 200020 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 777120 | 777120 | 777120 | 1 |
| records_list | throughput | requests/s | 2.995 | 2.995 | 2.995 | 1 |
| schedule_add | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 32535785 | 32535785 | 32535785 | 1 |
| schedule_add | latency max | ms | 6.574 | 6.574 | 6.574 | 1 |
| schedule_add | latency p50 | ms | 3.689 | 3.689 | 3.689 | 1 |
| schedule_add | latency p95 | ms | 6.492 | 6.492 | 6.492 | 1 |
| schedule_add | latency p99 | ms | 6.574 | 6.574 | 6.574 | 1 |
| schedule_add | logical_write_bytes | bytes | 32566078 | 32566078 | 32566078 | 1 |
| schedule_add | physical_write_bytes | bytes | 32579584 | 32579584 | 32579584 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_open | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 220.121 | 220.121 | 220.121 | 1 |
| schedule_delete | cpu_ms | ms | 30 | 30 | 30 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 32504102 | 32504102 | 32504102 | 1 |
| schedule_delete | latency max | ms | 8.626 | 8.626 | 8.626 | 1 |
| schedule_delete | latency p50 | ms | 4.018 | 4.018 | 4.018 | 1 |
| schedule_delete | latency p95 | ms | 7.577 | 7.577 | 7.577 | 1 |
| schedule_delete | latency p99 | ms | 8.626 | 8.626 | 8.626 | 1 |
| schedule_delete | logical_write_bytes | bytes | 32503690 | 32503690 | 32503690 | 1 |
| schedule_delete | physical_write_bytes | bytes | 32546816 | 32546816 | 32546816 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_open | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 211.563 | 211.563 | 211.563 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 5.981 | 5.981 | 5.981 | 1 |
| schedules_list | latency p50 | ms | 2.535 | 2.535 | 2.535 | 1 |
| schedules_list | latency p95 | ms | 2.94 | 2.94 | 2.94 | 1 |
| schedules_list | latency p99 | ms | 5.981 | 5.981 | 5.981 | 1 |
| schedules_list | logical_write_bytes | bytes | 25821760 | 25821760 | 25821760 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 363.759 | 363.759 | 363.759 | 1 |
| startup | data_ready | ms | 1738.262 | 1738.262 | 1738.262 | 1 |
| startup | file_write_bytes | bytes | 238232283 | 238232283 | 238232283 | 1 |
| startup | http_ready | ms | 22.771 | 22.771 | 22.771 | 1 |
| startup | syscall_fsync | calls | 236 | 236 | 236 | 1 |
| startup | syscall_open | calls | 10442 | 10442 | 10442 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 236 | 236 | 236 | 1 |
| startup | syscall_stat | calls | 39164 | 39164 | 39164 | 1 |
| whole_run | cgroup_peak | bytes | 274886656 | 274886656 | 274886656 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 130 | 130 | 130 | 1 |
| whole_run | cpu_ms | ms | 9100 | 9100 | 9100 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 233304064 | 233304064 | 233304064 | 1 |
