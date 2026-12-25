# A-prime (x86_64-syscalls)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T08:43:06+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1638250 | 1638250 | 1638250 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 177029120 | 177029120 | 177029120 | 1 |
| idle | pss | bytes | 141256704 | 141256704 | 141256704 | 1 |
| idle | rss | bytes | 143745024 | 143745024 | 143745024 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.64 | 0.64 | 0.64 | 1 |
| program_by_id | latency p50 | ms | 0.236 | 0.236 | 0.236 | 1 |
| program_by_id | latency p95 | ms | 0.29 | 0.29 | 0.29 | 1 |
| program_by_id | latency p99 | ms | 0.64 | 0.64 | 0.64 | 1 |
| program_by_id | logical_write_bytes | bytes | 26221 | 26221 | 26221 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 3568.9 | 3568.9 | 3568.9 | 1 |
| programs_all | cpu_ms | ms | 1150 | 1150 | 1150 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 70.115 | 70.115 | 70.115 | 1 |
| programs_all | latency p50 | ms | 60.646 | 60.646 | 60.646 | 1 |
| programs_all | latency p95 | ms | 66.721 | 66.721 | 66.721 | 1 |
| programs_all | latency p99 | ms | 70.115 | 70.115 | 70.115 | 1 |
| programs_all | logical_write_bytes | bytes | 410637076 | 410637076 | 410637076 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 17.427 | 17.427 | 17.427 | 1 |
| programs_by_service | cpu_ms | ms | 20 | 20 | 20 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 5.217 | 5.217 | 5.217 | 1 |
| programs_by_service | latency p50 | ms | 0.781 | 0.781 | 0.781 | 1 |
| programs_by_service | latency p95 | ms | 0.916 | 0.916 | 0.916 | 1 |
| programs_by_service | latency p99 | ms | 5.217 | 5.217 | 5.217 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6199774 | 6199774 | 6199774 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 967.793 | 967.793 | 967.793 | 1 |
| record_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 3.489 | 3.489 | 3.489 | 1 |
| record_by_id | latency p50 | ms | 0.252 | 0.252 | 0.252 | 1 |
| record_by_id | latency p95 | ms | 0.761 | 0.761 | 0.761 | 1 |
| record_by_id | latency p99 | ms | 3.489 | 3.489 | 3.489 | 1 |
| record_by_id | logical_write_bytes | bytes | 29041 | 29041 | 29041 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 20 | 20 | 20 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 40 | 40 | 40 | 1 |
| record_by_id | throughput | requests/s | 2176.521 | 2176.521 | 2176.521 | 1 |
| records_list | cpu_ms | ms | 3780 | 3780 | 3780 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 196.298 | 196.298 | 196.298 | 1 |
| records_list | latency p50 | ms | 190.894 | 190.894 | 190.894 | 1 |
| records_list | latency p95 | ms | 192.113 | 192.113 | 192.113 | 1 |
| records_list | latency p99 | ms | 196.298 | 196.298 | 196.298 | 1 |
| records_list | logical_write_bytes | bytes | 255476600 | 255476600 | 255476600 | 1 |
| records_list | physical_write_bytes | bytes | 606208 | 606208 | 606208 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 200020 | 200020 | 200020 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 598080 | 598080 | 598080 | 1 |
| records_list | throughput | requests/s | 5.29 | 5.29 | 5.29 | 1 |
| schedule_add | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 33121300 | 33121300 | 33121300 | 1 |
| schedule_add | latency max | ms | 11.216 | 11.216 | 11.216 | 1 |
| schedule_add | latency p50 | ms | 6.006 | 6.006 | 6.006 | 1 |
| schedule_add | latency p95 | ms | 11.159 | 11.159 | 11.159 | 1 |
| schedule_add | latency p99 | ms | 11.216 | 11.216 | 11.216 | 1 |
| schedule_add | logical_write_bytes | bytes | 33157038 | 33157038 | 33157038 | 1 |
| schedule_add | physical_write_bytes | bytes | 33173504 | 33173504 | 33173504 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 40 | 40 | 40 | 1 |
| schedule_add | syscall_open | calls | 40 | 40 | 40 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 149.186 | 149.186 | 149.186 | 1 |
| schedule_delete | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 33087919 | 33087919 | 33087919 | 1 |
| schedule_delete | latency max | ms | 9.895 | 9.895 | 9.895 | 1 |
| schedule_delete | latency p50 | ms | 5.959 | 5.959 | 5.959 | 1 |
| schedule_delete | latency p95 | ms | 9.852 | 9.852 | 9.852 | 1 |
| schedule_delete | latency p99 | ms | 9.895 | 9.895 | 9.895 | 1 |
| schedule_delete | logical_write_bytes | bytes | 33092819 | 33092819 | 33092819 | 1 |
| schedule_delete | physical_write_bytes | bytes | 33136640 | 33136640 | 33136640 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 40 | 40 | 40 | 1 |
| schedule_delete | syscall_open | calls | 40 | 40 | 40 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 162.108 | 162.108 | 162.108 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 5.102 | 5.102 | 5.102 | 1 |
| schedules_list | latency p50 | ms | 3.571 | 3.571 | 3.571 | 1 |
| schedules_list | latency p95 | ms | 3.915 | 3.915 | 3.915 | 1 |
| schedules_list | latency p99 | ms | 5.102 | 5.102 | 5.102 | 1 |
| schedules_list | logical_write_bytes | bytes | 26387820 | 26387820 | 26387820 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 268.867 | 268.867 | 268.867 | 1 |
| startup | data_ready | ms | 2959.949 | 2959.949 | 2959.949 | 1 |
| startup | file_write_bytes | bytes | 241967410 | 241967410 | 241967410 | 1 |
| startup | http_ready | ms | 22.885 | 22.885 | 22.885 | 1 |
| startup | syscall_fsync | calls | 472 | 472 | 472 | 1 |
| startup | syscall_open | calls | 20679 | 20679 | 20679 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 236 | 236 | 236 | 1 |
| startup | syscall_stat | calls | 60016 | 60016 | 60016 | 1 |
| whole_run | cgroup_peak | bytes | 297488384 | 297488384 | 297488384 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 230 | 230 | 230 | 1 |
| whole_run | cpu_ms | ms | 7800 | 7800 | 7800 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 259174400 | 259174400 | 259174400 | 1 |
