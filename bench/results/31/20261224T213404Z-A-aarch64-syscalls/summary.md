# A (aarch64-syscalls)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T21:34:04+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1594327 | 1594327 | 1594327 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 152629248 | 152629248 | 152629248 | 1 |
| idle | pss | bytes | 114740224 | 114740224 | 114740224 | 1 |
| idle | rss | bytes | 116408320 | 116408320 | 116408320 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 1.01 | 1.01 | 1.01 | 1 |
| program_by_id | latency p50 | ms | 0.277 | 0.277 | 0.277 | 1 |
| program_by_id | latency p95 | ms | 0.343 | 0.343 | 0.343 | 1 |
| program_by_id | latency p99 | ms | 1.01 | 1.01 | 1.01 | 1 |
| program_by_id | logical_write_bytes | bytes | 30543 | 30543 | 30543 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 2877.976 | 2877.976 | 2877.976 | 1 |
| programs_all | cpu_ms | ms | 1130 | 1130 | 1130 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 67.717 | 67.717 | 67.717 | 1 |
| programs_all | latency p50 | ms | 52.922 | 52.922 | 52.922 | 1 |
| programs_all | latency p95 | ms | 62.899 | 62.899 | 62.899 | 1 |
| programs_all | latency p99 | ms | 67.717 | 67.717 | 67.717 | 1 |
| programs_all | logical_write_bytes | bytes | 410634324 | 410634324 | 410634324 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 18.288 | 18.288 | 18.288 | 1 |
| programs_by_service | cpu_ms | ms | 20 | 20 | 20 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.582 | 2.582 | 2.582 | 1 |
| programs_by_service | latency p50 | ms | 1.128 | 1.128 | 1.128 | 1 |
| programs_by_service | latency p95 | ms | 1.344 | 1.344 | 1.344 | 1 |
| programs_by_service | latency p99 | ms | 2.582 | 2.582 | 2.582 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6184279 | 6184279 | 6184279 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 832.214 | 832.214 | 832.214 | 1 |
| record_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 5.122 | 5.122 | 5.122 | 1 |
| record_by_id | latency p50 | ms | 0.375 | 0.375 | 0.375 | 1 |
| record_by_id | latency p95 | ms | 0.485 | 0.485 | 0.485 | 1 |
| record_by_id | latency p99 | ms | 5.122 | 5.122 | 5.122 | 1 |
| record_by_id | logical_write_bytes | bytes | 30103 | 30103 | 30103 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 20 | 20 | 20 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 58 | 58 | 58 | 1 |
| record_by_id | throughput | requests/s | 1578.815 | 1578.815 | 1578.815 | 1 |
| records_list | cpu_ms | ms | 8050 | 8050 | 8050 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 434.516 | 434.516 | 434.516 | 1 |
| records_list | latency p50 | ms | 407.465 | 407.465 | 407.465 | 1 |
| records_list | latency p95 | ms | 423.44 | 423.44 | 423.44 | 1 |
| records_list | latency p99 | ms | 434.516 | 434.516 | 434.516 | 1 |
| records_list | logical_write_bytes | bytes | 257076368 | 257076368 | 257076368 | 1 |
| records_list | physical_write_bytes | bytes | 606208 | 606208 | 606208 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 200020 | 200020 | 200020 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 777120 | 777120 | 777120 | 1 |
| records_list | throughput | requests/s | 2.442 | 2.442 | 2.442 | 1 |
| schedule_add | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 32222708 | 32222708 | 32222708 | 1 |
| schedule_add | latency max | ms | 21.637 | 21.637 | 21.637 | 1 |
| schedule_add | latency p50 | ms | 7.978 | 7.978 | 7.978 | 1 |
| schedule_add | latency p95 | ms | 14.915 | 14.915 | 14.915 | 1 |
| schedule_add | latency p99 | ms | 21.637 | 21.637 | 21.637 | 1 |
| schedule_add | logical_write_bytes | bytes | 32245100 | 32245100 | 32245100 | 1 |
| schedule_add | physical_write_bytes | bytes | 32260096 | 32260096 | 32260096 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_open | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 110.781 | 110.781 | 110.781 | 1 |
| schedule_delete | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 32190904 | 32190904 | 32190904 | 1 |
| schedule_delete | latency max | ms | 8.766 | 8.766 | 8.766 | 1 |
| schedule_delete | latency p50 | ms | 7.867 | 7.867 | 7.867 | 1 |
| schedule_delete | latency p95 | ms | 8.1 | 8.1 | 8.1 | 1 |
| schedule_delete | latency p99 | ms | 8.766 | 8.766 | 8.766 | 1 |
| schedule_delete | logical_write_bytes | bytes | 32183829 | 32183829 | 32183829 | 1 |
| schedule_delete | physical_write_bytes | bytes | 32227328 | 32227328 | 32227328 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_open | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 130.278 | 130.278 | 130.278 | 1 |
| schedules_list | cpu_ms | ms | 110 | 110 | 110 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 6.962 | 6.962 | 6.962 | 1 |
| schedules_list | latency p50 | ms | 5.17 | 5.17 | 5.17 | 1 |
| schedules_list | latency p95 | ms | 6.122 | 6.122 | 6.122 | 1 |
| schedules_list | latency p99 | ms | 6.962 | 6.962 | 6.962 | 1 |
| schedules_list | logical_write_bytes | bytes | 25496320 | 25496320 | 25496320 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 186.227 | 186.227 | 186.227 | 1 |
| startup | data_ready | ms | 2350.409 | 2350.409 | 2350.409 | 1 |
| startup | file_write_bytes | bytes | 236116387 | 236116387 | 236116387 | 1 |
| startup | http_ready | ms | 23.678 | 23.678 | 23.678 | 1 |
| startup | syscall_fsync | calls | 236 | 236 | 236 | 1 |
| startup | syscall_open | calls | 10442 | 10442 | 10442 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 236 | 236 | 236 | 1 |
| startup | syscall_stat | calls | 39164 | 39164 | 39164 | 1 |
| whole_run | cgroup_peak | bytes | 292700160 | 292700160 | 292700160 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 11990 | 11990 | 11990 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 251056128 | 251056128 | 251056128 | 1 |
