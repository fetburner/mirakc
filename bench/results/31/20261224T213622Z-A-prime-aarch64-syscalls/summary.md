# A-prime (aarch64-syscalls)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T21:36:23+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1594030 | 1594030 | 1594030 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 192282624 | 192282624 | 192282624 | 1 |
| idle | pss | bytes | 154745856 | 154745856 | 154745856 | 1 |
| idle | rss | bytes | 156422144 | 156422144 | 156422144 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.795 | 0.795 | 0.795 | 1 |
| program_by_id | latency p50 | ms | 0.275 | 0.275 | 0.275 | 1 |
| program_by_id | latency p95 | ms | 0.343 | 0.343 | 0.343 | 1 |
| program_by_id | latency p99 | ms | 0.795 | 0.795 | 0.795 | 1 |
| program_by_id | logical_write_bytes | bytes | 27978 | 27978 | 27978 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 3062.412 | 3062.412 | 3062.412 | 1 |
| programs_all | cpu_ms | ms | 1040 | 1040 | 1040 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 57.263 | 57.263 | 57.263 | 1 |
| programs_all | latency p50 | ms | 49.681 | 49.681 | 49.681 | 1 |
| programs_all | latency p95 | ms | 55.75 | 55.75 | 55.75 | 1 |
| programs_all | latency p99 | ms | 57.263 | 57.263 | 57.263 | 1 |
| programs_all | logical_write_bytes | bytes | 410634012 | 410634012 | 410634012 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 19.974 | 19.974 | 19.974 | 1 |
| programs_by_service | cpu_ms | ms | 20 | 20 | 20 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.298 | 3.298 | 3.298 | 1 |
| programs_by_service | latency p50 | ms | 1.107 | 1.107 | 1.107 | 1 |
| programs_by_service | latency p95 | ms | 1.434 | 1.434 | 1.434 | 1 |
| programs_by_service | latency p99 | ms | 3.298 | 3.298 | 3.298 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6191016 | 6191016 | 6191016 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 841.134 | 841.134 | 841.134 | 1 |
| record_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 2.243 | 2.243 | 2.243 | 1 |
| record_by_id | latency p50 | ms | 0.329 | 0.329 | 0.329 | 1 |
| record_by_id | latency p95 | ms | 1.095 | 1.095 | 1.095 | 1 |
| record_by_id | latency p99 | ms | 2.243 | 2.243 | 2.243 | 1 |
| record_by_id | logical_write_bytes | bytes | 29661 | 29661 | 29661 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 20 | 20 | 20 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 40 | 40 | 40 | 1 |
| record_by_id | throughput | requests/s | 2040.761 | 2040.761 | 2040.761 | 1 |
| records_list | cpu_ms | ms | 2990 | 2990 | 2990 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 155.566 | 155.566 | 155.566 | 1 |
| records_list | latency p50 | ms | 149.873 | 149.873 | 149.873 | 1 |
| records_list | latency p95 | ms | 153.548 | 153.548 | 153.548 | 1 |
| records_list | latency p99 | ms | 155.566 | 155.566 | 155.566 | 1 |
| records_list | logical_write_bytes | bytes | 255476600 | 255476600 | 255476600 | 1 |
| records_list | physical_write_bytes | bytes | 602112 | 602112 | 602112 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 200020 | 200020 | 200020 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 598080 | 598080 | 598080 | 1 |
| records_list | throughput | requests/s | 6.671 | 6.671 | 6.671 | 1 |
| schedule_add | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 32216768 | 32216768 | 32216768 | 1 |
| schedule_add | latency max | ms | 15.318 | 15.318 | 15.318 | 1 |
| schedule_add | latency p50 | ms | 7.025 | 7.025 | 7.025 | 1 |
| schedule_add | latency p95 | ms | 13.468 | 13.468 | 13.468 | 1 |
| schedule_add | latency p99 | ms | 15.318 | 15.318 | 15.318 | 1 |
| schedule_add | logical_write_bytes | bytes | 32250876 | 32250876 | 32250876 | 1 |
| schedule_add | physical_write_bytes | bytes | 32256000 | 32256000 | 32256000 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 40 | 40 | 40 | 1 |
| schedule_add | syscall_open | calls | 40 | 40 | 40 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 127.363 | 127.363 | 127.363 | 1 |
| schedule_delete | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 32184964 | 32184964 | 32184964 | 1 |
| schedule_delete | latency max | ms | 8.368 | 8.368 | 8.368 | 1 |
| schedule_delete | latency p50 | ms | 6.978 | 6.978 | 6.978 | 1 |
| schedule_delete | latency p95 | ms | 7.793 | 7.793 | 7.793 | 1 |
| schedule_delete | latency p99 | ms | 8.368 | 8.368 | 8.368 | 1 |
| schedule_delete | logical_write_bytes | bytes | 32189864 | 32189864 | 32189864 | 1 |
| schedule_delete | physical_write_bytes | bytes | 32227328 | 32227328 | 32227328 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 40 | 40 | 40 | 1 |
| schedule_delete | syscall_open | calls | 40 | 40 | 40 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 140.64 | 140.64 | 140.64 | 1 |
| schedules_list | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 8.225 | 8.225 | 8.225 | 1 |
| schedules_list | latency p50 | ms | 3.632 | 3.632 | 3.632 | 1 |
| schedules_list | latency p95 | ms | 3.993 | 3.993 | 3.993 | 1 |
| schedules_list | latency p99 | ms | 8.225 | 8.225 | 8.225 | 1 |
| schedules_list | logical_write_bytes | bytes | 25490380 | 25490380 | 25490380 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 254.895 | 254.895 | 254.895 | 1 |
| startup | data_ready | ms | 2258.61 | 2258.61 | 2258.61 | 1 |
| startup | file_write_bytes | bytes | 236085793 | 236085793 | 236085793 | 1 |
| startup | http_ready | ms | 22.448 | 22.448 | 22.448 | 1 |
| startup | syscall_fsync | calls | 472 | 472 | 472 | 1 |
| startup | syscall_open | calls | 20679 | 20679 | 20679 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 236 | 236 | 236 | 1 |
| startup | syscall_stat | calls | 60016 | 60016 | 60016 | 1 |
| whole_run | cgroup_peak | bytes | 305319936 | 305319936 | 305319936 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 220 | 220 | 220 | 1 |
| whole_run | cpu_ms | ms | 6250 | 6250 | 6250 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 264876032 | 264876032 | 264876032 | 1 |
