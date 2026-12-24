# B-delete (aarch64-syscalls)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T16:40:33+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 24698880 | 24698880 | 24698880 | 1 |
| idle | cgroup_current | bytes | 180289536 | 180289536 | 180289536 | 1 |
| idle | pss | bytes | 145822720 | 145822720 | 145822720 | 1 |
| idle | rss | bytes | 147562496 | 147562496 | 147562496 | 1 |
| program_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.721 | 0.721 | 0.721 | 1 |
| program_by_id | latency p50 | ms | 0.288 | 0.288 | 0.288 | 1 |
| program_by_id | latency p95 | ms | 0.337 | 0.337 | 0.337 | 1 |
| program_by_id | latency p99 | ms | 0.721 | 0.721 | 0.721 | 1 |
| program_by_id | logical_write_bytes | bytes | 26558 | 26558 | 26558 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 2977.518 | 2977.518 | 2977.518 | 1 |
| programs_all | cpu_ms | ms | 1160 | 1160 | 1160 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 63.404 | 63.404 | 63.404 | 1 |
| programs_all | latency p50 | ms | 54.699 | 54.699 | 54.699 | 1 |
| programs_all | latency p95 | ms | 62.584 | 62.584 | 62.584 | 1 |
| programs_all | latency p99 | ms | 63.404 | 63.404 | 63.404 | 1 |
| programs_all | logical_write_bytes | bytes | 410634380 | 410634380 | 410634380 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 17.889 | 17.889 | 17.889 | 1 |
| programs_by_service | cpu_ms | ms | 10 | 10 | 10 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.919 | 2.919 | 2.919 | 1 |
| programs_by_service | latency p50 | ms | 0.992 | 0.992 | 0.992 | 1 |
| programs_by_service | latency p95 | ms | 1.432 | 1.432 | 1.432 | 1 |
| programs_by_service | latency p99 | ms | 2.919 | 2.919 | 2.919 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6196032 | 6196032 | 6196032 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 871.925 | 871.925 | 871.925 | 1 |
| record_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 8.157 | 8.157 | 8.157 | 1 |
| record_by_id | latency p50 | ms | 0.412 | 0.412 | 0.412 | 1 |
| record_by_id | latency p95 | ms | 2.005 | 2.005 | 2.005 | 1 |
| record_by_id | latency p99 | ms | 8.157 | 8.157 | 8.157 | 1 |
| record_by_id | logical_write_bytes | bytes | 29608 | 29608 | 29608 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 79 | 79 | 79 | 1 |
| record_by_id | throughput | requests/s | 1109.031 | 1109.031 | 1109.031 | 1 |
| records_list | cpu_ms | ms | 2040 | 2040 | 2040 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 109.715 | 109.715 | 109.715 | 1 |
| records_list | latency p50 | ms | 99.251 | 99.251 | 99.251 | 1 |
| records_list | latency p95 | ms | 109.416 | 109.416 | 109.416 | 1 |
| records_list | latency p99 | ms | 109.715 | 109.715 | 109.715 | 1 |
| records_list | logical_write_bytes | bytes | 254872860 | 254872860 | 254872860 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 377080 | 377080 | 377080 | 1 |
| records_list | throughput | requests/s | 9.794 | 9.794 | 9.794 | 1 |
| schedule_add | cpu_ms | ms | 20 | 20 | 20 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 1547920 | 1547920 | 1547920 | 1 |
| schedule_add | latency max | ms | 4.566 | 4.566 | 4.566 | 1 |
| schedule_add | latency p50 | ms | 1.625 | 1.625 | 1.625 | 1 |
| schedule_add | latency p95 | ms | 3.72 | 3.72 | 3.72 | 1 |
| schedule_add | latency p99 | ms | 4.566 | 4.566 | 4.566 | 1 |
| schedule_add | logical_write_bytes | bytes | 1581896 | 1581896 | 1581896 | 1 |
| schedule_add | physical_write_bytes | bytes | 1703936 | 1703936 | 1703936 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 100 | 100 | 100 | 1 |
| schedule_add | syscall_open | calls | 60 | 60 | 60 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_stat | calls | 80 | 80 | 80 | 1 |
| schedule_add | throughput | requests/s | 493.778 | 493.778 | 493.778 | 1 |
| schedule_delete | cpu_ms | ms | 10 | 10 | 10 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 1289680 | 1289680 | 1289680 | 1 |
| schedule_delete | latency max | ms | 2.5 | 2.5 | 2.5 | 1 |
| schedule_delete | latency p50 | ms | 1.609 | 1.609 | 1.609 | 1 |
| schedule_delete | latency p95 | ms | 1.903 | 1.903 | 1.903 | 1 |
| schedule_delete | latency p99 | ms | 2.5 | 2.5 | 2.5 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1294484 | 1294484 | 1294484 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1445888 | 1445888 | 1445888 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 100 | 100 | 100 | 1 |
| schedule_delete | syscall_open | calls | 60 | 60 | 60 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_stat | calls | 80 | 80 | 80 | 1 |
| schedule_delete | throughput | requests/s | 590.248 | 590.248 | 590.248 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.964 | 4.964 | 4.964 | 1 |
| schedules_list | latency p50 | ms | 3.897 | 3.897 | 3.897 | 1 |
| schedules_list | latency p95 | ms | 4.09 | 4.09 | 4.09 | 1 |
| schedules_list | latency p99 | ms | 4.964 | 4.964 | 4.964 | 1 |
| schedules_list | logical_write_bytes | bytes | 26140960 | 26140960 | 26140960 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 249.913 | 249.913 | 249.913 | 1 |
| startup | data_ready | ms | 611.452 | 611.452 | 611.452 | 1 |
| startup | file_write_bytes | bytes | 27167588 | 27167588 | 27167588 | 1 |
| startup | http_ready | ms | 23.406 | 23.406 | 23.406 | 1 |
| startup | syscall_fsync | calls | 511 | 511 | 511 | 1 |
| startup | syscall_open | calls | 418 | 418 | 418 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 3 | 3 | 3 | 1 |
| startup | syscall_stat | calls | 12040 | 12040 | 12040 | 1 |
| whole_run | cgroup_peak | bytes | 309448704 | 309448704 | 309448704 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 220 | 220 | 220 | 1 |
| whole_run | cpu_ms | ms | 4250 | 4250 | 4250 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 271609856 | 271609856 | 271609856 | 1 |
