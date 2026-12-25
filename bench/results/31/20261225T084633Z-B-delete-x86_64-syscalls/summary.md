# B-delete (x86_64-syscalls)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:46:33+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 24686592 | 24686592 | 24686592 | 1 |
| idle | cgroup_current | bytes | 166727680 | 166727680 | 166727680 | 1 |
| idle | pss | bytes | 133500928 | 133500928 | 133500928 | 1 |
| idle | rss | bytes | 136052736 | 136052736 | 136052736 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.63 | 0.63 | 0.63 | 1 |
| program_by_id | latency p50 | ms | 0.23 | 0.23 | 0.23 | 1 |
| program_by_id | latency p95 | ms | 0.272 | 0.272 | 0.272 | 1 |
| program_by_id | latency p99 | ms | 0.63 | 0.63 | 0.63 | 1 |
| program_by_id | logical_write_bytes | bytes | 27123 | 27123 | 27123 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 3678.985 | 3678.985 | 3678.985 | 1 |
| programs_all | cpu_ms | ms | 1060 | 1060 | 1060 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 69.163 | 69.163 | 69.163 | 1 |
| programs_all | latency p50 | ms | 51.704 | 51.704 | 51.704 | 1 |
| programs_all | latency p95 | ms | 55.152 | 55.152 | 55.152 | 1 |
| programs_all | latency p99 | ms | 69.163 | 69.163 | 69.163 | 1 |
| programs_all | logical_write_bytes | bytes | 410637572 | 410637572 | 410637572 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 18.841 | 18.841 | 18.841 | 1 |
| programs_by_service | cpu_ms | ms | 20 | 20 | 20 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.229 | 1.229 | 1.229 | 1 |
| programs_by_service | latency p50 | ms | 0.751 | 0.751 | 0.751 | 1 |
| programs_by_service | latency p95 | ms | 0.901 | 0.901 | 0.901 | 1 |
| programs_by_service | latency p99 | ms | 1.229 | 1.229 | 1.229 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6184625 | 6184625 | 6184625 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 1230.258 | 1230.258 | 1230.258 | 1 |
| record_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.822 | 0.822 | 0.822 | 1 |
| record_by_id | latency p50 | ms | 0.327 | 0.327 | 0.327 | 1 |
| record_by_id | latency p95 | ms | 0.451 | 0.451 | 0.451 | 1 |
| record_by_id | latency p99 | ms | 0.822 | 0.822 | 0.822 | 1 |
| record_by_id | logical_write_bytes | bytes | 29389 | 29389 | 29389 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 79 | 79 | 79 | 1 |
| record_by_id | throughput | requests/s | 2627.993 | 2627.993 | 2627.993 | 1 |
| records_list | cpu_ms | ms | 2200 | 2200 | 2200 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 121.004 | 121.004 | 121.004 | 1 |
| records_list | latency p50 | ms | 108.599 | 108.599 | 108.599 | 1 |
| records_list | latency p95 | ms | 112.761 | 112.761 | 112.761 | 1 |
| records_list | latency p99 | ms | 121.004 | 121.004 | 121.004 | 1 |
| records_list | logical_write_bytes | bytes | 254872860 | 254872860 | 254872860 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 377080 | 377080 | 377080 | 1 |
| records_list | throughput | requests/s | 9.126 | 9.126 | 9.126 | 1 |
| schedule_add | cpu_ms | ms | 20 | 20 | 20 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 1511032 | 1511032 | 1511032 | 1 |
| schedule_add | latency max | ms | 2.655 | 2.655 | 2.655 | 1 |
| schedule_add | latency p50 | ms | 1.359 | 1.359 | 1.359 | 1 |
| schedule_add | latency p95 | ms | 1.615 | 1.615 | 1.615 | 1 |
| schedule_add | latency p99 | ms | 2.655 | 2.655 | 2.655 | 1 |
| schedule_add | logical_write_bytes | bytes | 1573105 | 1573105 | 1573105 | 1 |
| schedule_add | physical_write_bytes | bytes | 1695744 | 1695744 | 1695744 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 100 | 100 | 100 | 1 |
| schedule_add | syscall_open | calls | 60 | 60 | 60 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_stat | calls | 80 | 80 | 80 | 1 |
| schedule_add | throughput | requests/s | 688.001 | 688.001 | 688.001 | 1 |
| schedule_delete | cpu_ms | ms | 0 | 0 | 0 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 1166680 | 1166680 | 1166680 | 1 |
| schedule_delete | latency max | ms | 1.956 | 1.956 | 1.956 | 1 |
| schedule_delete | latency p50 | ms | 1.188 | 1.188 | 1.188 | 1 |
| schedule_delete | latency p95 | ms | 1.576 | 1.576 | 1.576 | 1 |
| schedule_delete | latency p99 | ms | 1.956 | 1.956 | 1.956 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1171460 | 1171460 | 1171460 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1323008 | 1323008 | 1323008 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 100 | 100 | 100 | 1 |
| schedule_delete | syscall_open | calls | 60 | 60 | 60 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_stat | calls | 80 | 80 | 80 | 1 |
| schedule_delete | throughput | requests/s | 782.078 | 782.078 | 782.078 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 5.793 | 5.793 | 5.793 | 1 |
| schedules_list | latency p50 | ms | 2.795 | 2.795 | 2.795 | 1 |
| schedules_list | latency p95 | ms | 4.154 | 4.154 | 4.154 | 1 |
| schedules_list | latency p99 | ms | 5.793 | 5.793 | 5.793 | 1 |
| schedules_list | logical_write_bytes | bytes | 26387820 | 26387820 | 26387820 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 328.065 | 328.065 | 328.065 | 1 |
| startup | data_ready | ms | 691.488 | 691.488 | 691.488 | 1 |
| startup | file_write_bytes | bytes | 27130692 | 27130692 | 27130692 | 1 |
| startup | http_ready | ms | 24.2 | 24.2 | 24.2 | 1 |
| startup | syscall_fsync | calls | 511 | 511 | 511 | 1 |
| startup | syscall_open | calls | 418 | 418 | 418 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 3 | 3 | 3 | 1 |
| startup | syscall_stat | calls | 12040 | 12040 | 12040 | 1 |
| whole_run | cgroup_peak | bytes | 272216064 | 272216064 | 272216064 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 4340 | 4340 | 4340 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 236171264 | 236171264 | 236171264 | 1 |
