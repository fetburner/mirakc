# B-wal (aarch64-syscalls)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T16:39:08+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 24690688 | 24690688 | 24690688 | 1 |
| idle | cgroup_current | bytes | 198443008 | 198443008 | 198443008 | 1 |
| idle | pss | bytes | 162599936 | 162599936 | 162599936 | 1 |
| idle | rss | bytes | 164339712 | 164339712 | 164339712 | 1 |
| program_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.783 | 0.783 | 0.783 | 1 |
| program_by_id | latency p50 | ms | 0.274 | 0.274 | 0.274 | 1 |
| program_by_id | latency p95 | ms | 0.338 | 0.338 | 0.338 | 1 |
| program_by_id | latency p99 | ms | 0.783 | 0.783 | 0.783 | 1 |
| program_by_id | logical_write_bytes | bytes | 27900 | 27900 | 27900 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 3075.02 | 3075.02 | 3075.02 | 1 |
| programs_all | cpu_ms | ms | 1110 | 1110 | 1110 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 59.405 | 59.405 | 59.405 | 1 |
| programs_all | latency p50 | ms | 53.454 | 53.454 | 53.454 | 1 |
| programs_all | latency p95 | ms | 57.897 | 57.897 | 57.897 | 1 |
| programs_all | latency p99 | ms | 59.405 | 59.405 | 59.405 | 1 |
| programs_all | logical_write_bytes | bytes | 410634540 | 410634540 | 410634540 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 18.624 | 18.624 | 18.624 | 1 |
| programs_by_service | cpu_ms | ms | 20 | 20 | 20 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.876 | 3.876 | 3.876 | 1 |
| programs_by_service | latency p50 | ms | 1.049 | 1.049 | 1.049 | 1 |
| programs_by_service | latency p95 | ms | 1.212 | 1.212 | 1.212 | 1 |
| programs_by_service | latency p99 | ms | 3.876 | 3.876 | 3.876 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6192277 | 6192277 | 6192277 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 817.947 | 817.947 | 817.947 | 1 |
| record_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.989 | 1.989 | 1.989 | 1 |
| record_by_id | latency p50 | ms | 0.386 | 0.386 | 0.386 | 1 |
| record_by_id | latency p95 | ms | 0.544 | 0.544 | 0.544 | 1 |
| record_by_id | latency p99 | ms | 1.989 | 1.989 | 1.989 | 1 |
| record_by_id | logical_write_bytes | bytes | 29933 | 29933 | 29933 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 39 | 39 | 39 | 1 |
| record_by_id | throughput | requests/s | 2008.809 | 2008.809 | 2008.809 | 1 |
| records_list | cpu_ms | ms | 1900 | 1900 | 1900 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 99.567 | 99.567 | 99.567 | 1 |
| records_list | latency p50 | ms | 94.876 | 94.876 | 94.876 | 1 |
| records_list | latency p95 | ms | 99.121 | 99.121 | 99.121 | 1 |
| records_list | latency p99 | ms | 99.567 | 99.567 | 99.567 | 1 |
| records_list | logical_write_bytes | bytes | 254872860 | 254872860 | 254872860 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 377040 | 377040 | 377040 | 1 |
| records_list | throughput | requests/s | 10.466 | 10.466 | 10.466 | 1 |
| schedule_add | cpu_ms | ms | 10 | 10 | 10 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 791040 | 791040 | 791040 | 1 |
| schedule_add | latency max | ms | 2.742 | 2.742 | 2.742 | 1 |
| schedule_add | latency p50 | ms | 0.95 | 0.95 | 0.95 | 1 |
| schedule_add | latency p95 | ms | 1.891 | 1.891 | 1.891 | 1 |
| schedule_add | latency p99 | ms | 2.742 | 2.742 | 2.742 | 1 |
| schedule_add | logical_write_bytes | bytes | 748018 | 748018 | 748018 | 1 |
| schedule_add | physical_write_bytes | bytes | 802816 | 802816 | 802816 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 899.348 | 899.348 | 899.348 | 1 |
| schedule_delete | cpu_ms | ms | 10 | 10 | 10 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 593280 | 593280 | 593280 | 1 |
| schedule_delete | latency max | ms | 1.56 | 1.56 | 1.56 | 1 |
| schedule_delete | latency p50 | ms | 0.818 | 0.818 | 0.818 | 1 |
| schedule_delete | latency p95 | ms | 1.058 | 1.058 | 1.058 | 1 |
| schedule_delete | latency p99 | ms | 1.56 | 1.56 | 1.56 | 1 |
| schedule_delete | logical_write_bytes | bytes | 569244 | 569244 | 569244 | 1 |
| schedule_delete | physical_write_bytes | bytes | 651264 | 651264 | 651264 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 1108.38 | 1108.38 | 1108.38 | 1 |
| schedules_list | cpu_ms | ms | 90 | 90 | 90 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 6.259 | 6.259 | 6.259 | 1 |
| schedules_list | latency p50 | ms | 4.945 | 4.945 | 4.945 | 1 |
| schedules_list | latency p95 | ms | 5.4 | 5.4 | 5.4 | 1 |
| schedules_list | latency p99 | ms | 6.259 | 6.259 | 6.259 | 1 |
| schedules_list | logical_write_bytes | bytes | 26140960 | 26140960 | 26140960 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 196.015 | 196.015 | 196.015 | 1 |
| startup | data_ready | ms | 622.377 | 622.377 | 622.377 | 1 |
| startup | file_write_bytes | bytes | 25148504 | 25148504 | 25148504 | 1 |
| startup | http_ready | ms | 26.335 | 26.335 | 26.335 | 1 |
| startup | syscall_fsync | calls | 109 | 109 | 109 | 1 |
| startup | syscall_open | calls | 119 | 119 | 119 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 3 | 3 | 3 | 1 |
| startup | syscall_stat | calls | 11162 | 11162 | 11162 | 1 |
| whole_run | cgroup_peak | bytes | 304373760 | 304373760 | 304373760 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 4100 | 4100 | 4100 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 263819264 | 263819264 | 263819264 | 1 |
