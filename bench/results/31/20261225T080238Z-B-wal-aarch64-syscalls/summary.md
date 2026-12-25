# B-wal (aarch64-syscalls)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:02:38+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 24666112 | 24666112 | 24666112 | 1 |
| idle | cgroup_current | bytes | 157208576 | 157208576 | 157208576 | 1 |
| idle | pss | bytes | 121381888 | 121381888 | 121381888 | 1 |
| idle | rss | bytes | 123121664 | 123121664 | 123121664 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 5.467 | 5.467 | 5.467 | 1 |
| program_by_id | latency p50 | ms | 0.09 | 0.09 | 0.09 | 1 |
| program_by_id | latency p95 | ms | 0.228 | 0.228 | 0.228 | 1 |
| program_by_id | latency p99 | ms | 5.467 | 5.467 | 5.467 | 1 |
| program_by_id | logical_write_bytes | bytes | 30331 | 30331 | 30331 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 2647.7 | 2647.7 | 2647.7 | 1 |
| programs_all | cpu_ms | ms | 900 | 900 | 900 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 47.869 | 47.869 | 47.869 | 1 |
| programs_all | latency p50 | ms | 41.923 | 41.923 | 41.923 | 1 |
| programs_all | latency p95 | ms | 47.62 | 47.62 | 47.62 | 1 |
| programs_all | latency p99 | ms | 47.869 | 47.869 | 47.869 | 1 |
| programs_all | logical_write_bytes | bytes | 410634004 | 410634004 | 410634004 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 23.392 | 23.392 | 23.392 | 1 |
| programs_by_service | cpu_ms | ms | 10 | 10 | 10 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.192 | 1.192 | 1.192 | 1 |
| programs_by_service | latency p50 | ms | 0.576 | 0.576 | 0.576 | 1 |
| programs_by_service | latency p95 | ms | 0.775 | 0.775 | 0.775 | 1 |
| programs_by_service | latency p99 | ms | 1.192 | 1.192 | 1.192 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6130276 | 6130276 | 6130276 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 1601.841 | 1601.841 | 1601.841 | 1 |
| record_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.954 | 0.954 | 0.954 | 1 |
| record_by_id | latency p50 | ms | 0.143 | 0.143 | 0.143 | 1 |
| record_by_id | latency p95 | ms | 0.719 | 0.719 | 0.719 | 1 |
| record_by_id | latency p99 | ms | 0.954 | 0.954 | 0.954 | 1 |
| record_by_id | logical_write_bytes | bytes | 29153 | 29153 | 29153 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 36 | 36 | 36 | 1 |
| record_by_id | throughput | requests/s | 4452.253 | 4452.253 | 4452.253 | 1 |
| records_list | cpu_ms | ms | 1640 | 1640 | 1640 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 86.2 | 86.2 | 86.2 | 1 |
| records_list | latency p50 | ms | 80.669 | 80.669 | 80.669 | 1 |
| records_list | latency p95 | ms | 82.837 | 82.837 | 82.837 | 1 |
| records_list | latency p99 | ms | 86.2 | 86.2 | 86.2 | 1 |
| records_list | logical_write_bytes | bytes | 254872860 | 254872860 | 254872860 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 377040 | 377040 | 377040 | 1 |
| records_list | throughput | requests/s | 12.29 | 12.29 | 12.29 | 1 |
| schedule_add | cpu_ms | ms | 10 | 10 | 10 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 828120 | 828120 | 828120 | 1 |
| schedule_add | latency max | ms | 1.673 | 1.673 | 1.673 | 1 |
| schedule_add | latency p50 | ms | 0.549 | 0.549 | 0.549 | 1 |
| schedule_add | latency p95 | ms | 0.97 | 0.97 | 0.97 | 1 |
| schedule_add | latency p99 | ms | 1.673 | 1.673 | 1.673 | 1 |
| schedule_add | logical_write_bytes | bytes | 927614 | 927614 | 927614 | 1 |
| schedule_add | physical_write_bytes | bytes | 978944 | 978944 | 978944 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 1517.582 | 1517.582 | 1517.582 | 1 |
| schedule_delete | cpu_ms | ms | 0 | 0 | 0 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 482040 | 482040 | 482040 | 1 |
| schedule_delete | latency max | ms | 1.36 | 1.36 | 1.36 | 1 |
| schedule_delete | latency p50 | ms | 0.911 | 0.911 | 0.911 | 1 |
| schedule_delete | latency p95 | ms | 1.341 | 1.341 | 1.341 | 1 |
| schedule_delete | latency p99 | ms | 1.36 | 1.36 | 1.36 | 1 |
| schedule_delete | logical_write_bytes | bytes | 486820 | 486820 | 486820 | 1 |
| schedule_delete | physical_write_bytes | bytes | 569344 | 569344 | 569344 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 1073.399 | 1073.399 | 1073.399 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 3.853 | 3.853 | 3.853 | 1 |
| schedules_list | latency p50 | ms | 2.488 | 2.488 | 2.488 | 1 |
| schedules_list | latency p95 | ms | 2.907 | 2.907 | 2.907 | 1 |
| schedules_list | latency p99 | ms | 3.853 | 3.853 | 3.853 | 1 |
| schedules_list | logical_write_bytes | bytes | 25815880 | 25815880 | 25815880 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 385.155 | 385.155 | 385.155 | 1 |
| startup | data_ready | ms | 433.844 | 433.844 | 433.844 | 1 |
| startup | file_write_bytes | bytes | 25115544 | 25115544 | 25115544 | 1 |
| startup | http_ready | ms | 22.036 | 22.036 | 22.036 | 1 |
| startup | syscall_fsync | calls | 109 | 109 | 109 | 1 |
| startup | syscall_open | calls | 119 | 119 | 119 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 3 | 3 | 3 | 1 |
| startup | syscall_stat | calls | 11162 | 11162 | 11162 | 1 |
| whole_run | cgroup_peak | bytes | 273092608 | 273092608 | 273092608 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 130 | 130 | 130 | 1 |
| whole_run | cpu_ms | ms | 3260 | 3260 | 3260 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 232325120 | 232325120 | 232325120 | 1 |
