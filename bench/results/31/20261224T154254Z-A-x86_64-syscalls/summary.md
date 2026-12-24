# A (x86_64-syscalls)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:42:54+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1620679 | 1620679 | 1620679 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 155320320 | 155320320 | 155320320 | 1 |
| idle | pss | bytes | 118701056 | 118701056 | 118701056 | 1 |
| idle | rss | bytes | 121126912 | 121126912 | 121126912 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 3.935 | 3.935 | 3.935 | 1 |
| program_by_id | latency p50 | ms | 0.2 | 0.2 | 0.2 | 1 |
| program_by_id | latency p95 | ms | 0.336 | 0.336 | 0.336 | 1 |
| program_by_id | latency p99 | ms | 3.935 | 3.935 | 3.935 | 1 |
| program_by_id | logical_write_bytes | bytes | 26829 | 26829 | 26829 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 2433.118 | 2433.118 | 2433.118 | 1 |
| programs_all | cpu_ms | ms | 1420 | 1420 | 1420 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 91.982 | 91.982 | 91.982 | 1 |
| programs_all | latency p50 | ms | 67.035 | 67.035 | 67.035 | 1 |
| programs_all | latency p95 | ms | 88.139 | 88.139 | 88.139 | 1 |
| programs_all | latency p99 | ms | 91.982 | 91.982 | 91.982 | 1 |
| programs_all | logical_write_bytes | bytes | 410636724 | 410636724 | 410636724 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 13.727 | 13.727 | 13.727 | 1 |
| programs_by_service | cpu_ms | ms | 30 | 30 | 30 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 11.276 | 11.276 | 11.276 | 1 |
| programs_by_service | latency p50 | ms | 1.104 | 1.104 | 1.104 | 1 |
| programs_by_service | latency p95 | ms | 1.514 | 1.514 | 1.514 | 1 |
| programs_by_service | latency p99 | ms | 11.276 | 11.276 | 11.276 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6120286 | 6120286 | 6120286 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 613.955 | 613.955 | 613.955 | 1 |
| record_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 9.719 | 9.719 | 9.719 | 1 |
| record_by_id | latency p50 | ms | 0.278 | 0.278 | 0.278 | 1 |
| record_by_id | latency p95 | ms | 0.819 | 0.819 | 0.819 | 1 |
| record_by_id | latency p99 | ms | 9.719 | 9.719 | 9.719 | 1 |
| record_by_id | logical_write_bytes | bytes | 29395 | 29395 | 29395 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 20 | 20 | 20 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 57 | 57 | 57 | 1 |
| record_by_id | throughput | requests/s | 1235.711 | 1235.711 | 1235.711 | 1 |
| records_list | cpu_ms | ms | 10160 | 10160 | 10160 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 565.746 | 565.746 | 565.746 | 1 |
| records_list | latency p50 | ms | 525.095 | 525.095 | 525.095 | 1 |
| records_list | latency p95 | ms | 562.862 | 562.862 | 562.862 | 1 |
| records_list | latency p99 | ms | 565.746 | 565.746 | 565.746 | 1 |
| records_list | logical_write_bytes | bytes | 257076248 | 257076248 | 257076248 | 1 |
| records_list | physical_write_bytes | bytes | 606208 | 606208 | 606208 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 200020 | 200020 | 200020 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 777120 | 777120 | 777120 | 1 |
| records_list | throughput | requests/s | 1.878 | 1.878 | 1.878 | 1 |
| schedule_add | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 32707265 | 32707265 | 32707265 | 1 |
| schedule_add | latency max | ms | 7.63 | 7.63 | 7.63 | 1 |
| schedule_add | latency p50 | ms | 4.857 | 4.857 | 4.857 | 1 |
| schedule_add | latency p95 | ms | 5.686 | 5.686 | 5.686 | 1 |
| schedule_add | latency p99 | ms | 7.63 | 7.63 | 7.63 | 1 |
| schedule_add | logical_write_bytes | bytes | 32739448 | 32739448 | 32739448 | 1 |
| schedule_add | physical_write_bytes | bytes | 32747520 | 32747520 | 32747520 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_open | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 196.957 | 196.957 | 196.957 | 1 |
| schedule_delete | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 32677419 | 32677419 | 32677419 | 1 |
| schedule_delete | latency max | ms | 6.413 | 6.413 | 6.413 | 1 |
| schedule_delete | latency p50 | ms | 4.791 | 4.791 | 4.791 | 1 |
| schedule_delete | latency p95 | ms | 5.51 | 5.51 | 5.51 | 1 |
| schedule_delete | latency p99 | ms | 6.413 | 6.413 | 6.413 | 1 |
| schedule_delete | logical_write_bytes | bytes | 32682383 | 32682383 | 32682383 | 1 |
| schedule_delete | physical_write_bytes | bytes | 32718848 | 32718848 | 32718848 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_open | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 203.864 | 203.864 | 203.864 | 1 |
| schedules_list | cpu_ms | ms | 120 | 120 | 120 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 9.929 | 9.929 | 9.929 | 1 |
| schedules_list | latency p50 | ms | 6.062 | 6.062 | 6.062 | 1 |
| schedules_list | latency p95 | ms | 6.716 | 6.716 | 6.716 | 1 |
| schedules_list | latency p99 | ms | 9.929 | 9.929 | 9.929 | 1 |
| schedules_list | logical_write_bytes | bytes | 26029860 | 26029860 | 26029860 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 157.217 | 157.217 | 157.217 | 1 |
| startup | data_ready | ms | 1976.544 | 1976.544 | 1976.544 | 1 |
| startup | file_write_bytes | bytes | 239621071 | 239621071 | 239621071 | 1 |
| startup | http_ready | ms | 24.213 | 24.213 | 24.213 | 1 |
| startup | syscall_fsync | calls | 236 | 236 | 236 | 1 |
| startup | syscall_open | calls | 10442 | 10442 | 10442 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 236 | 236 | 236 | 1 |
| startup | syscall_stat | calls | 39164 | 39164 | 39164 | 1 |
| whole_run | cgroup_peak | bytes | 264183808 | 264183808 | 264183808 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 230 | 230 | 230 | 1 |
| whole_run | cpu_ms | ms | 14550 | 14550 | 14550 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 225312768 | 225312768 | 225312768 | 1 |
