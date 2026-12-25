# B-delete (aarch64-syscalls)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:03:53+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 24666112 | 24666112 | 24666112 | 1 |
| idle | cgroup_current | bytes | 157761536 | 157761536 | 157761536 | 1 |
| idle | pss | bytes | 123003904 | 123003904 | 123003904 | 1 |
| idle | rss | bytes | 124743680 | 124743680 | 124743680 | 1 |
| program_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.747 | 0.747 | 0.747 | 1 |
| program_by_id | latency p50 | ms | 0.096 | 0.096 | 0.096 | 1 |
| program_by_id | latency p95 | ms | 0.339 | 0.339 | 0.339 | 1 |
| program_by_id | latency p99 | ms | 0.747 | 0.747 | 0.747 | 1 |
| program_by_id | logical_write_bytes | bytes | 30331 | 30331 | 30331 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 5847.686 | 5847.686 | 5847.686 | 1 |
| programs_all | cpu_ms | ms | 900 | 900 | 900 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 52.863 | 52.863 | 52.863 | 1 |
| programs_all | latency p50 | ms | 40.812 | 40.812 | 40.812 | 1 |
| programs_all | latency p95 | ms | 52.309 | 52.309 | 52.309 | 1 |
| programs_all | latency p99 | ms | 52.863 | 52.863 | 52.863 | 1 |
| programs_all | logical_write_bytes | bytes | 410634060 | 410634060 | 410634060 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 22.575 | 22.575 | 22.575 | 1 |
| programs_by_service | cpu_ms | ms | 10 | 10 | 10 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.128 | 3.128 | 3.128 | 1 |
| programs_by_service | latency p50 | ms | 0.571 | 0.571 | 0.571 | 1 |
| programs_by_service | latency p95 | ms | 0.83 | 0.83 | 0.83 | 1 |
| programs_by_service | latency p99 | ms | 3.128 | 3.128 | 3.128 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6130276 | 6130276 | 6130276 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 1383.476 | 1383.476 | 1383.476 | 1 |
| record_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.755 | 0.755 | 0.755 | 1 |
| record_by_id | latency p50 | ms | 0.144 | 0.144 | 0.144 | 1 |
| record_by_id | latency p95 | ms | 0.346 | 0.346 | 0.346 | 1 |
| record_by_id | latency p99 | ms | 0.755 | 0.755 | 0.755 | 1 |
| record_by_id | logical_write_bytes | bytes | 29153 | 29153 | 29153 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 76 | 76 | 76 | 1 |
| record_by_id | throughput | requests/s | 5082.162 | 5082.162 | 5082.162 | 1 |
| records_list | cpu_ms | ms | 1570 | 1570 | 1570 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 81.739 | 81.739 | 81.739 | 1 |
| records_list | latency p50 | ms | 78.337 | 78.337 | 78.337 | 1 |
| records_list | latency p95 | ms | 79.81 | 79.81 | 79.81 | 1 |
| records_list | latency p99 | ms | 81.739 | 81.739 | 81.739 | 1 |
| records_list | logical_write_bytes | bytes | 254872860 | 254872860 | 254872860 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 377080 | 377080 | 377080 | 1 |
| records_list | throughput | requests/s | 12.716 | 12.716 | 12.716 | 1 |
| schedule_add | cpu_ms | ms | 0 | 0 | 0 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 1789824 | 1789824 | 1789824 | 1 |
| schedule_add | latency max | ms | 2.546 | 2.546 | 2.546 | 1 |
| schedule_add | latency p50 | ms | 1.158 | 1.158 | 1.158 | 1 |
| schedule_add | latency p95 | ms | 1.457 | 1.457 | 1.457 | 1 |
| schedule_add | latency p99 | ms | 2.546 | 2.546 | 2.546 | 1 |
| schedule_add | logical_write_bytes | bytes | 1720918 | 1720918 | 1720918 | 1 |
| schedule_add | physical_write_bytes | bytes | 1843200 | 1843200 | 1843200 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 100 | 100 | 100 | 1 |
| schedule_add | syscall_open | calls | 60 | 60 | 60 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_stat | calls | 80 | 80 | 80 | 1 |
| schedule_add | throughput | requests/s | 787.667 | 787.667 | 787.667 | 1 |
| schedule_delete | cpu_ms | ms | 10 | 10 | 10 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 1117480 | 1117480 | 1117480 | 1 |
| schedule_delete | latency max | ms | 4.937 | 4.937 | 4.937 | 1 |
| schedule_delete | latency p50 | ms | 1.018 | 1.018 | 1.018 | 1 |
| schedule_delete | latency p95 | ms | 1.831 | 1.831 | 1.831 | 1 |
| schedule_delete | latency p99 | ms | 4.937 | 4.937 | 4.937 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1122276 | 1122276 | 1122276 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1273856 | 1273856 | 1273856 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 100 | 100 | 100 | 1 |
| schedule_delete | syscall_open | calls | 60 | 60 | 60 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_stat | calls | 80 | 80 | 80 | 1 |
| schedule_delete | throughput | requests/s | 772.87 | 772.87 | 772.87 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.516 | 4.516 | 4.516 | 1 |
| schedules_list | latency p50 | ms | 2.982 | 2.982 | 2.982 | 1 |
| schedules_list | latency p95 | ms | 3.382 | 3.382 | 3.382 | 1 |
| schedules_list | latency p99 | ms | 4.516 | 4.516 | 4.516 | 1 |
| schedules_list | logical_write_bytes | bytes | 25815880 | 25815880 | 25815880 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 321.765 | 321.765 | 321.765 | 1 |
| startup | data_ready | ms | 449.492 | 449.492 | 449.492 | 1 |
| startup | file_write_bytes | bytes | 27114292 | 27114292 | 27114292 | 1 |
| startup | http_ready | ms | 21.587 | 21.587 | 21.587 | 1 |
| startup | syscall_fsync | calls | 511 | 511 | 511 | 1 |
| startup | syscall_open | calls | 418 | 418 | 418 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 3 | 3 | 3 | 1 |
| startup | syscall_stat | calls | 12040 | 12040 | 12040 | 1 |
| whole_run | cgroup_peak | bytes | 271335424 | 271335424 | 271335424 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 130 | 130 | 130 | 1 |
| whole_run | cpu_ms | ms | 3220 | 3220 | 3220 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 233598976 | 233598976 | 233598976 | 1 |
