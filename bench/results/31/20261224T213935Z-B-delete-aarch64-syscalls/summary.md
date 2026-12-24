# B-delete (aarch64-syscalls)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:39:35+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 24608768 | 24608768 | 24608768 | 1 |
| idle | cgroup_current | bytes | 199639040 | 199639040 | 199639040 | 1 |
| idle | pss | bytes | 164942848 | 164942848 | 164942848 | 1 |
| idle | rss | bytes | 166682624 | 166682624 | 166682624 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.72 | 0.72 | 0.72 | 1 |
| program_by_id | latency p50 | ms | 0.252 | 0.252 | 0.252 | 1 |
| program_by_id | latency p95 | ms | 0.323 | 0.323 | 0.323 | 1 |
| program_by_id | latency p99 | ms | 0.72 | 0.72 | 0.72 | 1 |
| program_by_id | logical_write_bytes | bytes | 27978 | 27978 | 27978 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 3278.454 | 3278.454 | 3278.454 | 1 |
| programs_all | cpu_ms | ms | 1060 | 1060 | 1060 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 56.805 | 56.805 | 56.805 | 1 |
| programs_all | latency p50 | ms | 51.817 | 51.817 | 51.817 | 1 |
| programs_all | latency p95 | ms | 55.343 | 55.343 | 55.343 | 1 |
| programs_all | latency p99 | ms | 56.805 | 56.805 | 56.805 | 1 |
| programs_all | logical_write_bytes | bytes | 410635052 | 410635052 | 410635052 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 19.153 | 19.153 | 19.153 | 1 |
| programs_by_service | cpu_ms | ms | 20 | 20 | 20 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.487 | 1.487 | 1.487 | 1 |
| programs_by_service | latency p50 | ms | 0.935 | 0.935 | 0.935 | 1 |
| programs_by_service | latency p95 | ms | 1.328 | 1.328 | 1.328 | 1 |
| programs_by_service | latency p99 | ms | 1.487 | 1.487 | 1.487 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6191016 | 6191016 | 6191016 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 963.338 | 963.338 | 963.338 | 1 |
| record_by_id | cpu_ms | ms | 20 | 20 | 20 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.91 | 0.91 | 0.91 | 1 |
| record_by_id | latency p50 | ms | 0.341 | 0.341 | 0.341 | 1 |
| record_by_id | latency p95 | ms | 0.568 | 0.568 | 0.568 | 1 |
| record_by_id | latency p99 | ms | 0.91 | 0.91 | 0.91 | 1 |
| record_by_id | logical_write_bytes | bytes | 29661 | 29661 | 29661 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 78 | 78 | 78 | 1 |
| record_by_id | throughput | requests/s | 2367.415 | 2367.415 | 2367.415 | 1 |
| records_list | cpu_ms | ms | 1880 | 1880 | 1880 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 97.438 | 97.438 | 97.438 | 1 |
| records_list | latency p50 | ms | 94.602 | 94.602 | 94.602 | 1 |
| records_list | latency p95 | ms | 97.074 | 97.074 | 97.074 | 1 |
| records_list | latency p99 | ms | 97.438 | 97.438 | 97.438 | 1 |
| records_list | logical_write_bytes | bytes | 254872860 | 254872860 | 254872860 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 377080 | 377080 | 377080 | 1 |
| records_list | throughput | requests/s | 10.541 | 10.541 | 10.541 | 1 |
| schedule_add | cpu_ms | ms | 20 | 20 | 20 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 1584824 | 1584824 | 1584824 | 1 |
| schedule_add | latency max | ms | 4.122 | 4.122 | 4.122 | 1 |
| schedule_add | latency p50 | ms | 1.642 | 1.642 | 1.642 | 1 |
| schedule_add | latency p95 | ms | 3.576 | 3.576 | 3.576 | 1 |
| schedule_add | latency p99 | ms | 4.122 | 4.122 | 4.122 | 1 |
| schedule_add | logical_write_bytes | bytes | 1618166 | 1618166 | 1618166 | 1 |
| schedule_add | physical_write_bytes | bytes | 1740800 | 1740800 | 1740800 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 100 | 100 | 100 | 1 |
| schedule_add | syscall_open | calls | 60 | 60 | 60 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_stat | calls | 80 | 80 | 80 | 1 |
| schedule_add | throughput | requests/s | 514.203 | 514.203 | 514.203 | 1 |
| schedule_delete | cpu_ms | ms | 20 | 20 | 20 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 1166680 | 1166680 | 1166680 | 1 |
| schedule_delete | latency max | ms | 2.717 | 2.717 | 2.717 | 1 |
| schedule_delete | latency p50 | ms | 1.418 | 1.418 | 1.418 | 1 |
| schedule_delete | latency p95 | ms | 1.696 | 1.696 | 1.696 | 1 |
| schedule_delete | latency p99 | ms | 2.717 | 2.717 | 2.717 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1171452 | 1171452 | 1171452 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1323008 | 1323008 | 1323008 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 100 | 100 | 100 | 1 |
| schedule_delete | syscall_open | calls | 60 | 60 | 60 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_stat | calls | 80 | 80 | 80 | 1 |
| schedule_delete | throughput | requests/s | 653.717 | 653.717 | 653.717 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.761 | 4.761 | 4.761 | 1 |
| schedules_list | latency p50 | ms | 3.51 | 3.51 | 3.51 | 1 |
| schedules_list | latency p95 | ms | 3.717 | 3.717 | 3.717 | 1 |
| schedules_list | latency p99 | ms | 4.761 | 4.761 | 4.761 | 1 |
| schedules_list | logical_write_bytes | bytes | 25490380 | 25490380 | 25490380 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 275.72 | 275.72 | 275.72 | 1 |
| startup | data_ready | ms | 617.614 | 617.614 | 617.614 | 1 |
| startup | file_write_bytes | bytes | 27122492 | 27122492 | 27122492 | 1 |
| startup | http_ready | ms | 24.949 | 24.949 | 24.949 | 1 |
| startup | syscall_fsync | calls | 511 | 511 | 511 | 1 |
| startup | syscall_open | calls | 418 | 418 | 418 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 3 | 3 | 3 | 1 |
| startup | syscall_stat | calls | 12040 | 12040 | 12040 | 1 |
| whole_run | cgroup_peak | bytes | 281468928 | 281468928 | 281468928 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 220 | 220 | 220 | 1 |
| whole_run | cpu_ms | ms | 3980 | 3980 | 3980 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 243593216 | 243593216 | 243593216 | 1 |
