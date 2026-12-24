# A-prime (aarch64-syscalls)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T16:37:21+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1625910 | 1625910 | 1625910 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 173404160 | 173404160 | 173404160 | 1 |
| idle | pss | bytes | 135654400 | 135654400 | 135654400 | 1 |
| idle | rss | bytes | 137330688 | 137330688 | 137330688 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.877 | 0.877 | 0.877 | 1 |
| program_by_id | latency p50 | ms | 0.252 | 0.252 | 0.252 | 1 |
| program_by_id | latency p95 | ms | 0.323 | 0.323 | 0.323 | 1 |
| program_by_id | latency p99 | ms | 0.877 | 0.877 | 0.877 | 1 |
| program_by_id | logical_write_bytes | bytes | 27900 | 27900 | 27900 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 3200.914 | 3200.914 | 3200.914 | 1 |
| programs_all | cpu_ms | ms | 1090 | 1090 | 1090 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 56.297 | 56.297 | 56.297 | 1 |
| programs_all | latency p50 | ms | 51.671 | 51.671 | 51.671 | 1 |
| programs_all | latency p95 | ms | 55.876 | 55.876 | 55.876 | 1 |
| programs_all | latency p99 | ms | 56.297 | 56.297 | 56.297 | 1 |
| programs_all | logical_write_bytes | bytes | 410634036 | 410634036 | 410634036 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 19.105 | 19.105 | 19.105 | 1 |
| programs_by_service | cpu_ms | ms | 20 | 20 | 20 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 4.448 | 4.448 | 4.448 | 1 |
| programs_by_service | latency p50 | ms | 0.971 | 0.971 | 0.971 | 1 |
| programs_by_service | latency p95 | ms | 1.294 | 1.294 | 1.294 | 1 |
| programs_by_service | latency p99 | ms | 4.448 | 4.448 | 4.448 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6192277 | 6192277 | 6192277 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 840.851 | 840.851 | 840.851 | 1 |
| record_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 2.284 | 2.284 | 2.284 | 1 |
| record_by_id | latency p50 | ms | 0.332 | 0.332 | 0.332 | 1 |
| record_by_id | latency p95 | ms | 0.512 | 0.512 | 0.512 | 1 |
| record_by_id | latency p99 | ms | 2.284 | 2.284 | 2.284 | 1 |
| record_by_id | logical_write_bytes | bytes | 29933 | 29933 | 29933 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 20 | 20 | 20 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 40 | 40 | 40 | 1 |
| record_by_id | throughput | requests/s | 2144.925 | 2144.925 | 2144.925 | 1 |
| records_list | cpu_ms | ms | 3030 | 3030 | 3030 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 155.106 | 155.106 | 155.106 | 1 |
| records_list | latency p50 | ms | 151.946 | 151.946 | 151.946 | 1 |
| records_list | latency p95 | ms | 153.649 | 153.649 | 153.649 | 1 |
| records_list | latency p99 | ms | 155.106 | 155.106 | 155.106 | 1 |
| records_list | logical_write_bytes | bytes | 255476600 | 255476600 | 255476600 | 1 |
| records_list | physical_write_bytes | bytes | 602112 | 602112 | 602112 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 200020 | 200020 | 200020 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 598080 | 598080 | 598080 | 1 |
| records_list | throughput | requests/s | 6.569 | 6.569 | 6.569 | 1 |
| schedule_add | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 32834654 | 32834654 | 32834654 | 1 |
| schedule_add | latency max | ms | 6.337 | 6.337 | 6.337 | 1 |
| schedule_add | latency p50 | ms | 3.845 | 3.845 | 3.845 | 1 |
| schedule_add | latency p95 | ms | 6.2 | 6.2 | 6.2 | 1 |
| schedule_add | latency p99 | ms | 6.337 | 6.337 | 6.337 | 1 |
| schedule_add | logical_write_bytes | bytes | 32866272 | 32866272 | 32866272 | 1 |
| schedule_add | physical_write_bytes | bytes | 32882688 | 32882688 | 32882688 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 40 | 40 | 40 | 1 |
| schedule_add | syscall_open | calls | 40 | 40 | 40 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 212.562 | 212.562 | 212.562 | 1 |
| schedule_delete | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 32805352 | 32805352 | 32805352 | 1 |
| schedule_delete | latency max | ms | 6.642 | 6.642 | 6.642 | 1 |
| schedule_delete | latency p50 | ms | 3.476 | 3.476 | 3.476 | 1 |
| schedule_delete | latency p95 | ms | 6.547 | 6.547 | 6.547 | 1 |
| schedule_delete | latency p99 | ms | 6.642 | 6.642 | 6.642 | 1 |
| schedule_delete | logical_write_bytes | bytes | 32810260 | 32810260 | 32810260 | 1 |
| schedule_delete | physical_write_bytes | bytes | 32849920 | 32849920 | 32849920 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 40 | 40 | 40 | 1 |
| schedule_delete | syscall_open | calls | 40 | 40 | 40 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 214.465 | 214.465 | 214.465 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.465 | 4.465 | 4.465 | 1 |
| schedules_list | latency p50 | ms | 3.564 | 3.564 | 3.564 | 1 |
| schedules_list | latency p95 | ms | 3.708 | 3.708 | 3.708 | 1 |
| schedules_list | latency p99 | ms | 4.465 | 4.465 | 4.465 | 1 |
| schedules_list | logical_write_bytes | bytes | 26140960 | 26140960 | 26140960 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 275.666 | 275.666 | 275.666 | 1 |
| startup | data_ready | ms | 2053.017 | 2053.017 | 2053.017 | 1 |
| startup | file_write_bytes | bytes | 240325827 | 240325827 | 240325827 | 1 |
| startup | http_ready | ms | 22.851 | 22.851 | 22.851 | 1 |
| startup | syscall_fsync | calls | 472 | 472 | 472 | 1 |
| startup | syscall_open | calls | 20679 | 20679 | 20679 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 236 | 236 | 236 | 1 |
| startup | syscall_stat | calls | 60016 | 60016 | 60016 | 1 |
| whole_run | cgroup_peak | bytes | 277417984 | 277417984 | 277417984 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 6350 | 6350 | 6350 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 236253184 | 236253184 | 236253184 | 1 |
