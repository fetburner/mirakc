# B-wal (x86_64-syscalls)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:47:30+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 24645632 | 24645632 | 24645632 | 1 |
| idle | cgroup_current | bytes | 189132800 | 189132800 | 189132800 | 1 |
| idle | pss | bytes | 155127808 | 155127808 | 155127808 | 1 |
| idle | rss | bytes | 157696000 | 157696000 | 157696000 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.674 | 0.674 | 0.674 | 1 |
| program_by_id | latency p50 | ms | 0.278 | 0.278 | 0.278 | 1 |
| program_by_id | latency p95 | ms | 0.471 | 0.471 | 0.471 | 1 |
| program_by_id | latency p99 | ms | 0.674 | 0.674 | 0.674 | 1 |
| program_by_id | logical_write_bytes | bytes | 26780 | 26780 | 26780 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 2955.888 | 2955.888 | 2955.888 | 1 |
| programs_all | cpu_ms | ms | 1430 | 1430 | 1430 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 80.956 | 80.956 | 80.956 | 1 |
| programs_all | latency p50 | ms | 77.709 | 77.709 | 77.709 | 1 |
| programs_all | latency p95 | ms | 80.467 | 80.467 | 80.467 | 1 |
| programs_all | latency p99 | ms | 80.956 | 80.956 | 80.956 | 1 |
| programs_all | logical_write_bytes | bytes | 410637548 | 410637548 | 410637548 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 13.551 | 13.551 | 13.551 | 1 |
| programs_by_service | cpu_ms | ms | 30 | 30 | 30 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.894 | 3.894 | 3.894 | 1 |
| programs_by_service | latency p50 | ms | 1.072 | 1.072 | 1.072 | 1 |
| programs_by_service | latency p95 | ms | 3.057 | 3.057 | 3.057 | 1 |
| programs_by_service | latency p99 | ms | 3.894 | 3.894 | 3.894 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6068864 | 6068864 | 6068864 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 737.455 | 737.455 | 737.455 | 1 |
| record_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.933 | 1.933 | 1.933 | 1 |
| record_by_id | latency p50 | ms | 0.322 | 0.322 | 0.322 | 1 |
| record_by_id | latency p95 | ms | 0.646 | 0.646 | 0.646 | 1 |
| record_by_id | latency p99 | ms | 1.933 | 1.933 | 1.933 | 1 |
| record_by_id | logical_write_bytes | bytes | 29619 | 29619 | 29619 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 38 | 38 | 38 | 1 |
| record_by_id | throughput | requests/s | 2224.365 | 2224.365 | 2224.365 | 1 |
| records_list | cpu_ms | ms | 2100 | 2100 | 2100 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 113.913 | 113.913 | 113.913 | 1 |
| records_list | latency p50 | ms | 106.607 | 106.607 | 106.607 | 1 |
| records_list | latency p95 | ms | 109.413 | 109.413 | 109.413 | 1 |
| records_list | latency p99 | ms | 113.913 | 113.913 | 113.913 | 1 |
| records_list | logical_write_bytes | bytes | 254872860 | 254872860 | 254872860 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 377040 | 377040 | 377040 | 1 |
| records_list | throughput | requests/s | 9.359 | 9.359 | 9.359 | 1 |
| schedule_add | cpu_ms | ms | 20 | 20 | 20 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 803400 | 803400 | 803400 | 1 |
| schedule_add | latency max | ms | 6.605 | 6.605 | 6.605 | 1 |
| schedule_add | latency p50 | ms | 0.888 | 0.888 | 0.888 | 1 |
| schedule_add | latency p95 | ms | 2.171 | 2.171 | 2.171 | 1 |
| schedule_add | latency p99 | ms | 6.605 | 6.605 | 6.605 | 1 |
| schedule_add | logical_write_bytes | bytes | 860073 | 860073 | 860073 | 1 |
| schedule_add | physical_write_bytes | bytes | 913408 | 913408 | 913408 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 767.475 | 767.475 | 767.475 | 1 |
| schedule_delete | cpu_ms | ms | 10 | 10 | 10 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 535600 | 535600 | 535600 | 1 |
| schedule_delete | latency max | ms | 1.563 | 1.563 | 1.563 | 1 |
| schedule_delete | latency p50 | ms | 0.781 | 0.781 | 0.781 | 1 |
| schedule_delete | latency p95 | ms | 1.124 | 1.124 | 1.124 | 1 |
| schedule_delete | latency p99 | ms | 1.563 | 1.563 | 1.563 | 1 |
| schedule_delete | logical_write_bytes | bytes | 540388 | 540388 | 540388 | 1 |
| schedule_delete | physical_write_bytes | bytes | 622592 | 622592 | 622592 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 1133.41 | 1133.41 | 1133.41 | 1 |
| schedules_list | cpu_ms | ms | 90 | 90 | 90 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 6.975 | 6.975 | 6.975 | 1 |
| schedules_list | latency p50 | ms | 5.022 | 5.022 | 5.022 | 1 |
| schedules_list | latency p95 | ms | 5.24 | 5.24 | 5.24 | 1 |
| schedules_list | latency p99 | ms | 6.975 | 6.975 | 6.975 | 1 |
| schedules_list | logical_write_bytes | bytes | 26024040 | 26024040 | 26024040 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 193.867 | 193.867 | 193.867 | 1 |
| startup | data_ready | ms | 765.895 | 765.895 | 765.895 | 1 |
| startup | file_write_bytes | bytes | 25123784 | 25123784 | 25123784 | 1 |
| startup | http_ready | ms | 24.966 | 24.966 | 24.966 | 1 |
| startup | syscall_fsync | calls | 109 | 109 | 109 | 1 |
| startup | syscall_open | calls | 119 | 119 | 119 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 3 | 3 | 3 | 1 |
| startup | syscall_stat | calls | 11162 | 11162 | 11162 | 1 |
| whole_run | cgroup_peak | bytes | 285032448 | 285032448 | 285032448 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 4740 | 4740 | 4740 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 248184832 | 248184832 | 248184832 | 1 |
