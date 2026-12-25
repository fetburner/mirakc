# B-wal-1m (aarch64-select)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:15:42+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 25415680 | 25415680 | 25415680 | 1 |
| idle | cgroup_current | bytes | 230518784 | 230518784 | 230518784 | 1 |
| idle | pss | bytes | 119858176 | 119858176 | 119858176 | 1 |
| idle | rss | bytes | 121597952 | 121597952 | 121597952 | 1 |
| program_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.158 | 0.158 | 0.158 | 1 |
| program_by_id | latency p50 | ms | 0.081 | 0.081 | 0.081 | 1 |
| program_by_id | latency p95 | ms | 0.089 | 0.089 | 0.089 | 1 |
| program_by_id | latency p99 | ms | 0.103 | 0.103 | 0.103 | 1 |
| program_by_id | logical_write_bytes | bytes | 275520 | 275520 | 275520 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 200 | 200 | 200 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 200 | 200 | 200 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 11428.225 | 11428.225 | 11428.225 | 1 |
| programs_all | cpu_ms | ms | 8900 | 8900 | 8900 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 53.752 | 53.752 | 53.752 | 1 |
| programs_all | latency p50 | ms | 40.698 | 40.698 | 40.698 | 1 |
| programs_all | latency p95 | ms | 51.207 | 51.207 | 51.207 | 1 |
| programs_all | latency p99 | ms | 52.974 | 52.974 | 52.974 | 1 |
| programs_all | logical_write_bytes | bytes | 4106344144 | 4106344144 | 4106344144 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 200 | 200 | 200 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 200 | 200 | 200 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 22.84 | 22.84 | 22.84 | 1 |
| programs_by_service | cpu_ms | ms | 100 | 100 | 100 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.796 | 0.796 | 0.796 | 1 |
| programs_by_service | latency p50 | ms | 0.562 | 0.562 | 0.562 | 1 |
| programs_by_service | latency p95 | ms | 0.646 | 0.646 | 0.646 | 1 |
| programs_by_service | latency p99 | ms | 0.697 | 0.697 | 0.697 | 1 |
| programs_by_service | logical_write_bytes | bytes | 62195502 | 62195502 | 62195502 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 200 | 200 | 200 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 200 | 200 | 200 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 1733.657 | 1733.657 | 1733.657 | 1 |
| record_by_id | cpu_ms | ms | 20 | 20 | 20 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.347 | 0.347 | 0.347 | 1 |
| record_by_id | latency p50 | ms | 0.134 | 0.134 | 0.134 | 1 |
| record_by_id | latency p95 | ms | 0.177 | 0.177 | 0.177 | 1 |
| record_by_id | latency p99 | ms | 0.296 | 0.296 | 0.296 | 1 |
| record_by_id | logical_write_bytes | bytes | 293922 | 293922 | 293922 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 200 | 200 | 200 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_operations | operations | 200 | 200 | 200 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 382 | 382 | 382 | 1 |
| record_by_id | throughput | requests/s | 6739.895 | 6739.895 | 6739.895 | 1 |
| records_list | cpu_ms | ms | 15900 | 15900 | 15900 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 82.394 | 82.394 | 82.394 | 1 |
| records_list | latency p50 | ms | 79.642 | 79.642 | 79.642 | 1 |
| records_list | latency p95 | ms | 81.694 | 81.694 | 81.694 | 1 |
| records_list | latency p99 | ms | 82.25 | 82.25 | 82.25 | 1 |
| records_list | logical_write_bytes | bytes | 2548728600 | 2548728600 | 2548728600 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 200 | 200 | 200 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_operations | operations | 200 | 200 | 200 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 3770400 | 3770400 | 3770400 | 1 |
| records_list | throughput | requests/s | 12.549 | 12.549 | 12.549 | 1 |
| schedule_add | cpu_ms | ms | 30 | 30 | 30 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 9971848 | 9971848 | 9971848 | 1 |
| schedule_add | latency max | ms | 2.948 | 2.948 | 2.948 | 1 |
| schedule_add | latency p50 | ms | 0.343 | 0.343 | 0.343 | 1 |
| schedule_add | latency p95 | ms | 0.447 | 0.447 | 0.447 | 1 |
| schedule_add | latency p99 | ms | 0.568 | 0.568 | 0.568 | 1 |
| schedule_add | logical_write_bytes | bytes | 10381936 | 10381936 | 10381936 | 1 |
| schedule_add | physical_write_bytes | bytes | 13598720 | 13598720 | 13598720 | 1 |
| schedule_add | requests | requests | 200 | 200 | 200 | 1 |
| schedule_add | syscall_fsync | calls | 206 | 206 | 206 | 1 |
| schedule_add | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_operations | operations | 200 | 200 | 200 | 1 |
| schedule_add | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 2567.865 | 2567.865 | 2567.865 | 1 |
| schedule_delete | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 10153400 | 10153400 | 10153400 | 1 |
| schedule_delete | latency max | ms | 3.038 | 3.038 | 3.038 | 1 |
| schedule_delete | latency p50 | ms | 0.274 | 0.274 | 0.274 | 1 |
| schedule_delete | latency p95 | ms | 0.401 | 0.401 | 0.401 | 1 |
| schedule_delete | latency p99 | ms | 0.863 | 0.863 | 0.863 | 1 |
| schedule_delete | logical_write_bytes | bytes | 10233316 | 10233316 | 10233316 | 1 |
| schedule_delete | physical_write_bytes | bytes | 14372864 | 14372864 | 14372864 | 1 |
| schedule_delete | requests | requests | 300 | 300 | 300 | 1 |
| schedule_delete | syscall_fsync | calls | 306 | 306 | 306 | 1 |
| schedule_delete | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_operations | operations | 300 | 300 | 300 | 1 |
| schedule_delete | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 2996.927 | 2996.927 | 2996.927 | 1 |
| schedules_list | cpu_ms | ms | 490 | 490 | 490 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 2.676 | 2.676 | 2.676 | 1 |
| schedules_list | latency p50 | ms | 2.53 | 2.53 | 2.53 | 1 |
| schedules_list | latency p95 | ms | 2.556 | 2.556 | 2.556 | 1 |
| schedules_list | latency p99 | ms | 2.604 | 2.604 | 2.604 | 1 |
| schedules_list | logical_write_bytes | bytes | 258132400 | 258132400 | 258132400 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 200 | 200 | 200 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 200 | 200 | 200 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 392.868 | 392.868 | 392.868 | 1 |
| startup | data_ready max | ms | 498.661 | 498.661 | 498.661 | 1 |
| startup | data_ready p50 | ms | 492.314 | 492.314 | 492.314 | 1 |
| startup | file_write_bytes | bytes | 25140264 | 25140264 | 25140264 | 1 |
| startup | http_ready max | ms | 46.974 | 46.974 | 46.974 | 1 |
| startup | http_ready p50 | ms | 46.328 | 46.328 | 46.328 | 1 |
| startup | syscall_fsync | calls | 109 | 109 | 109 | 1 |
| startup | syscall_open | calls | 119 | 119 | 119 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 3 | 3 | 3 | 1 |
| startup | syscall_stat | calls | 11162 | 11162 | 11162 | 1 |
| whole_run | cgroup_peak | bytes | 341721088 | 341721088 | 341721088 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 150 | 150 | 150 | 1 |
| whole_run | cpu_ms | ms | 38830 | 38830 | 38830 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 227647488 | 227647488 | 227647488 | 1 |
