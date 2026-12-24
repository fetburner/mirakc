# A-prime (x86_64-syscalls)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:45:30+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1620388 | 1620388 | 1620388 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 182751232 | 182751232 | 182751232 | 1 |
| idle | pss | bytes | 146675712 | 146675712 | 146675712 | 1 |
| idle | rss | bytes | 149110784 | 149110784 | 149110784 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.914 | 0.914 | 0.914 | 1 |
| program_by_id | latency p50 | ms | 0.227 | 0.227 | 0.227 | 1 |
| program_by_id | latency p95 | ms | 0.33 | 0.33 | 0.33 | 1 |
| program_by_id | latency p99 | ms | 0.914 | 0.914 | 0.914 | 1 |
| program_by_id | logical_write_bytes | bytes | 26780 | 26780 | 26780 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 3484.891 | 3484.891 | 3484.891 | 1 |
| programs_all | cpu_ms | ms | 1480 | 1480 | 1480 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 90.491 | 90.491 | 90.491 | 1 |
| programs_all | latency p50 | ms | 74.831 | 74.831 | 74.831 | 1 |
| programs_all | latency p95 | ms | 90.347 | 90.347 | 90.347 | 1 |
| programs_all | latency p99 | ms | 90.491 | 90.491 | 90.491 | 1 |
| programs_all | logical_write_bytes | bytes | 410637292 | 410637292 | 410637292 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 13.087 | 13.087 | 13.087 | 1 |
| programs_by_service | cpu_ms | ms | 30 | 30 | 30 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 4.976 | 4.976 | 4.976 | 1 |
| programs_by_service | latency p50 | ms | 1.062 | 1.062 | 1.062 | 1 |
| programs_by_service | latency p95 | ms | 1.412 | 1.412 | 1.412 | 1 |
| programs_by_service | latency p99 | ms | 4.976 | 4.976 | 4.976 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6068864 | 6068864 | 6068864 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 761.707 | 761.707 | 761.707 | 1 |
| record_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 2.931 | 2.931 | 2.931 | 1 |
| record_by_id | latency p50 | ms | 0.322 | 0.322 | 0.322 | 1 |
| record_by_id | latency p95 | ms | 0.552 | 0.552 | 0.552 | 1 |
| record_by_id | latency p99 | ms | 2.931 | 2.931 | 2.931 | 1 |
| record_by_id | logical_write_bytes | bytes | 29619 | 29619 | 29619 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 20 | 20 | 20 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 40 | 40 | 40 | 1 |
| record_by_id | throughput | requests/s | 1985.849 | 1985.849 | 1985.849 | 1 |
| records_list | cpu_ms | ms | 3270 | 3270 | 3270 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 175.606 | 175.606 | 175.606 | 1 |
| records_list | latency p50 | ms | 164.138 | 164.138 | 164.138 | 1 |
| records_list | latency p95 | ms | 175.442 | 175.442 | 175.442 | 1 |
| records_list | latency p99 | ms | 175.606 | 175.606 | 175.606 | 1 |
| records_list | logical_write_bytes | bytes | 255476600 | 255476600 | 255476600 | 1 |
| records_list | physical_write_bytes | bytes | 602112 | 602112 | 602112 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 200020 | 200020 | 200020 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 598080 | 598080 | 598080 | 1 |
| records_list | throughput | requests/s | 6.056 | 6.056 | 6.056 | 1 |
| schedule_add | cpu_ms | ms | 90 | 90 | 90 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 32729535 | 32729535 | 32729535 | 1 |
| schedule_add | latency max | ms | 7.582 | 7.582 | 7.582 | 1 |
| schedule_add | latency p50 | ms | 4.896 | 4.896 | 4.896 | 1 |
| schedule_add | latency p95 | ms | 7.145 | 7.145 | 7.145 | 1 |
| schedule_add | latency p99 | ms | 7.582 | 7.582 | 7.582 | 1 |
| schedule_add | logical_write_bytes | bytes | 32761928 | 32761928 | 32761928 | 1 |
| schedule_add | physical_write_bytes | bytes | 32776192 | 32776192 | 32776192 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 40 | 40 | 40 | 1 |
| schedule_add | syscall_open | calls | 40 | 40 | 40 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 191.522 | 191.522 | 191.522 | 1 |
| schedule_delete | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 32699476 | 32699476 | 32699476 | 1 |
| schedule_delete | latency max | ms | 6.433 | 6.433 | 6.433 | 1 |
| schedule_delete | latency p50 | ms | 5.23 | 5.23 | 5.23 | 1 |
| schedule_delete | latency p95 | ms | 5.715 | 5.715 | 5.715 | 1 |
| schedule_delete | latency p99 | ms | 6.433 | 6.433 | 6.433 | 1 |
| schedule_delete | logical_write_bytes | bytes | 32704440 | 32704440 | 32704440 | 1 |
| schedule_delete | physical_write_bytes | bytes | 32747520 | 32747520 | 32747520 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 40 | 40 | 40 | 1 |
| schedule_delete | syscall_open | calls | 40 | 40 | 40 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 186.85 | 186.85 | 186.85 | 1 |
| schedules_list | cpu_ms | ms | 110 | 110 | 110 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 10.599 | 10.599 | 10.599 | 1 |
| schedules_list | latency p50 | ms | 6.112 | 6.112 | 6.112 | 1 |
| schedules_list | latency p95 | ms | 6.517 | 6.517 | 6.517 | 1 |
| schedules_list | latency p99 | ms | 10.599 | 10.599 | 10.599 | 1 |
| schedules_list | logical_write_bytes | bytes | 26024040 | 26024040 | 26024040 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 156.544 | 156.544 | 156.544 | 1 |
| startup | data_ready | ms | 1912.21 | 1912.21 | 1912.21 | 1 |
| startup | file_write_bytes | bytes | 239591458 | 239591458 | 239591458 | 1 |
| startup | http_ready | ms | 24.198 | 24.198 | 24.198 | 1 |
| startup | syscall_fsync | calls | 472 | 472 | 472 | 1 |
| startup | syscall_open | calls | 20679 | 20679 | 20679 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 236 | 236 | 236 | 1 |
| startup | syscall_stat | calls | 60016 | 60016 | 60016 | 1 |
| whole_run | cgroup_peak | bytes | 314920960 | 314920960 | 314920960 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 230 | 230 | 230 | 1 |
| whole_run | cpu_ms | ms | 7270 | 7270 | 7270 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 276111360 | 276111360 | 276111360 | 1 |
