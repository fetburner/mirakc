# A (aarch64-syscalls)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T16:35:03+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1626201 | 1626201 | 1626201 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 165777408 | 165777408 | 165777408 | 1 |
| idle | pss | bytes | 128039936 | 128039936 | 128039936 | 1 |
| idle | rss | bytes | 129712128 | 129712128 | 129712128 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.765 | 0.765 | 0.765 | 1 |
| program_by_id | latency p50 | ms | 0.262 | 0.262 | 0.262 | 1 |
| program_by_id | latency p95 | ms | 0.338 | 0.338 | 0.338 | 1 |
| program_by_id | latency p99 | ms | 0.765 | 0.765 | 0.765 | 1 |
| program_by_id | logical_write_bytes | bytes | 27900 | 27900 | 27900 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 3123.739 | 3123.739 | 3123.739 | 1 |
| programs_all | cpu_ms | ms | 1180 | 1180 | 1180 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 66.202 | 66.202 | 66.202 | 1 |
| programs_all | latency p50 | ms | 56.267 | 56.267 | 56.267 | 1 |
| programs_all | latency p95 | ms | 62.559 | 62.559 | 62.559 | 1 |
| programs_all | latency p99 | ms | 66.202 | 66.202 | 66.202 | 1 |
| programs_all | logical_write_bytes | bytes | 410634524 | 410634524 | 410634524 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 17.53 | 17.53 | 17.53 | 1 |
| programs_by_service | cpu_ms | ms | 10 | 10 | 10 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.672 | 2.672 | 2.672 | 1 |
| programs_by_service | latency p50 | ms | 1.206 | 1.206 | 1.206 | 1 |
| programs_by_service | latency p95 | ms | 1.42 | 1.42 | 1.42 | 1 |
| programs_by_service | latency p99 | ms | 2.672 | 2.672 | 2.672 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6192277 | 6192277 | 6192277 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 812.026 | 812.026 | 812.026 | 1 |
| record_by_id | cpu_ms | ms | 20 | 20 | 20 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 9.771 | 9.771 | 9.771 | 1 |
| record_by_id | latency p50 | ms | 0.361 | 0.361 | 0.361 | 1 |
| record_by_id | latency p95 | ms | 0.937 | 0.937 | 0.937 | 1 |
| record_by_id | latency p99 | ms | 9.771 | 9.771 | 9.771 | 1 |
| record_by_id | logical_write_bytes | bytes | 29933 | 29933 | 29933 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 20 | 20 | 20 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 60 | 60 | 60 | 1 |
| record_by_id | throughput | requests/s | 1123.636 | 1123.636 | 1123.636 | 1 |
| records_list | cpu_ms | ms | 8140 | 8140 | 8140 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 434.234 | 434.234 | 434.234 | 1 |
| records_list | latency p50 | ms | 407.809 | 407.809 | 407.809 | 1 |
| records_list | latency p95 | ms | 426.528 | 426.528 | 426.528 | 1 |
| records_list | latency p99 | ms | 434.234 | 434.234 | 434.234 | 1 |
| records_list | logical_write_bytes | bytes | 257076312 | 257076312 | 257076312 | 1 |
| records_list | physical_write_bytes | bytes | 606208 | 606208 | 606208 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 200020 | 200020 | 200020 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 777120 | 777120 | 777120 | 1 |
| records_list | throughput | requests/s | 2.43 | 2.43 | 2.43 | 1 |
| schedule_add | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 32840474 | 32840474 | 32840474 | 1 |
| schedule_add | latency max | ms | 8.199 | 8.199 | 8.199 | 1 |
| schedule_add | latency p50 | ms | 3.935 | 3.935 | 3.935 | 1 |
| schedule_add | latency p95 | ms | 6.325 | 6.325 | 6.325 | 1 |
| schedule_add | latency p99 | ms | 8.199 | 8.199 | 8.199 | 1 |
| schedule_add | logical_write_bytes | bytes | 32872060 | 32872060 | 32872060 | 1 |
| schedule_add | physical_write_bytes | bytes | 32890880 | 32890880 | 32890880 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_open | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 204.599 | 204.599 | 204.599 | 1 |
| schedule_delete | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 32811172 | 32811172 | 32811172 | 1 |
| schedule_delete | latency max | ms | 6.317 | 6.317 | 6.317 | 1 |
| schedule_delete | latency p50 | ms | 4.203 | 4.203 | 4.203 | 1 |
| schedule_delete | latency p95 | ms | 6.175 | 6.175 | 6.175 | 1 |
| schedule_delete | latency p99 | ms | 6.317 | 6.317 | 6.317 | 1 |
| schedule_delete | logical_write_bytes | bytes | 32816104 | 32816104 | 32816104 | 1 |
| schedule_delete | physical_write_bytes | bytes | 32862208 | 32862208 | 32862208 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_open | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 212.883 | 212.883 | 212.883 | 1 |
| schedules_list | cpu_ms | ms | 90 | 90 | 90 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 5.759 | 5.759 | 5.759 | 1 |
| schedules_list | latency p50 | ms | 4.243 | 4.243 | 4.243 | 1 |
| schedules_list | latency p95 | ms | 5.025 | 5.025 | 5.025 | 1 |
| schedules_list | latency p99 | ms | 5.759 | 5.759 | 5.759 | 1 |
| schedules_list | logical_write_bytes | bytes | 26146780 | 26146780 | 26146780 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 223.788 | 223.788 | 223.788 | 1 |
| startup | data_ready | ms | 2207.495 | 2207.495 | 2207.495 | 1 |
| startup | file_write_bytes | bytes | 240355497 | 240355497 | 240355497 | 1 |
| startup | http_ready | ms | 23.844 | 23.844 | 23.844 | 1 |
| startup | syscall_fsync | calls | 236 | 236 | 236 | 1 |
| startup | syscall_open | calls | 10442 | 10442 | 10442 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 236 | 236 | 236 | 1 |
| startup | syscall_stat | calls | 39164 | 39164 | 39164 | 1 |
| whole_run | cgroup_peak | bytes | 293408768 | 293408768 | 293408768 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 230 | 230 | 230 | 1 |
| whole_run | cpu_ms | ms | 12030 | 12030 | 12030 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 252399616 | 252399616 | 252399616 | 1 |
