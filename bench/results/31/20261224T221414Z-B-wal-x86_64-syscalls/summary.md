# B-wal (x86_64-syscalls)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T22:14:14+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 24662016 | 24662016 | 24662016 | 1 |
| idle | cgroup_current | bytes | 203075584 | 203075584 | 203075584 | 1 |
| idle | pss | bytes | 168828928 | 168828928 | 168828928 | 1 |
| idle | rss | bytes | 171438080 | 171438080 | 171438080 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.719 | 0.719 | 0.719 | 1 |
| program_by_id | latency p50 | ms | 0.182 | 0.182 | 0.182 | 1 |
| program_by_id | latency p95 | ms | 0.246 | 0.246 | 0.246 | 1 |
| program_by_id | latency p99 | ms | 0.719 | 0.719 | 0.719 | 1 |
| program_by_id | logical_write_bytes | bytes | 27221 | 27221 | 27221 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 4376.249 | 4376.249 | 4376.249 | 1 |
| programs_all | cpu_ms | ms | 1010 | 1010 | 1010 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 64.46 | 64.46 | 64.46 | 1 |
| programs_all | latency p50 | ms | 44.833 | 44.833 | 44.833 | 1 |
| programs_all | latency p95 | ms | 57.881 | 57.881 | 57.881 | 1 |
| programs_all | latency p99 | ms | 64.46 | 64.46 | 64.46 | 1 |
| programs_all | logical_write_bytes | bytes | 410634780 | 410634780 | 410634780 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 20.218 | 20.218 | 20.218 | 1 |
| programs_by_service | cpu_ms | ms | 10 | 10 | 10 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.965 | 2.965 | 2.965 | 1 |
| programs_by_service | latency p50 | ms | 0.659 | 0.659 | 0.659 | 1 |
| programs_by_service | latency p95 | ms | 1.135 | 1.135 | 1.135 | 1 |
| programs_by_service | latency p99 | ms | 2.965 | 2.965 | 2.965 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6308834 | 6308834 | 6308834 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 1226.189 | 1226.189 | 1226.189 | 1 |
| record_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.692 | 1.692 | 1.692 | 1 |
| record_by_id | latency p50 | ms | 0.226 | 0.226 | 0.226 | 1 |
| record_by_id | latency p95 | ms | 0.921 | 0.921 | 0.921 | 1 |
| record_by_id | latency p99 | ms | 1.692 | 1.692 | 1.692 | 1 |
| record_by_id | logical_write_bytes | bytes | 29544 | 29544 | 29544 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 36 | 36 | 36 | 1 |
| record_by_id | throughput | requests/s | 2778.052 | 2778.052 | 2778.052 | 1 |
| records_list | cpu_ms | ms | 2000 | 2000 | 2000 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 104.765 | 104.765 | 104.765 | 1 |
| records_list | latency p50 | ms | 99.284 | 99.284 | 99.284 | 1 |
| records_list | latency p95 | ms | 104.491 | 104.491 | 104.491 | 1 |
| records_list | latency p99 | ms | 104.765 | 104.765 | 104.765 | 1 |
| records_list | logical_write_bytes | bytes | 254872860 | 254872860 | 254872860 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 377040 | 377040 | 377040 | 1 |
| records_list | throughput | requests/s | 9.999 | 9.999 | 9.999 | 1 |
| schedule_add | cpu_ms | ms | 10 | 10 | 10 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 861080 | 861080 | 861080 | 1 |
| schedule_add | latency max | ms | 1.871 | 1.871 | 1.871 | 1 |
| schedule_add | latency p50 | ms | 0.884 | 0.884 | 0.884 | 1 |
| schedule_add | latency p95 | ms | 1.469 | 1.469 | 1.469 | 1 |
| schedule_add | latency p99 | ms | 1.871 | 1.871 | 1.871 | 1 |
| schedule_add | logical_write_bytes | bytes | 884755 | 884755 | 884755 | 1 |
| schedule_add | physical_write_bytes | bytes | 933888 | 933888 | 933888 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 1002.625 | 1002.625 | 1002.625 | 1 |
| schedule_delete | cpu_ms | ms | 0 | 0 | 0 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 552080 | 552080 | 552080 | 1 |
| schedule_delete | latency max | ms | 1.419 | 1.419 | 1.419 | 1 |
| schedule_delete | latency p50 | ms | 0.758 | 0.758 | 0.758 | 1 |
| schedule_delete | latency p95 | ms | 0.958 | 0.958 | 0.958 | 1 |
| schedule_delete | latency p99 | ms | 1.419 | 1.419 | 1.419 | 1 |
| schedule_delete | logical_write_bytes | bytes | 528020 | 528020 | 528020 | 1 |
| schedule_delete | physical_write_bytes | bytes | 610304 | 610304 | 610304 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 1193.868 | 1193.868 | 1193.868 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.779 | 4.779 | 4.779 | 1 |
| schedules_list | latency p50 | ms | 2.174 | 2.174 | 2.174 | 1 |
| schedules_list | latency p95 | ms | 3.36 | 3.36 | 3.36 | 1 |
| schedules_list | latency p99 | ms | 4.779 | 4.779 | 4.779 | 1 |
| schedules_list | logical_write_bytes | bytes | 25329480 | 25329480 | 25329480 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 416.013 | 416.013 | 416.013 | 1 |
| startup | data_ready | ms | 582.273 | 582.273 | 582.273 | 1 |
| startup | file_write_bytes | bytes | 25123784 | 25123784 | 25123784 | 1 |
| startup | http_ready | ms | 25.023 | 25.023 | 25.023 | 1 |
| startup | syscall_fsync | calls | 109 | 109 | 109 | 1 |
| startup | syscall_open | calls | 119 | 119 | 119 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 3 | 3 | 3 | 1 |
| startup | syscall_stat | calls | 11162 | 11162 | 11162 | 1 |
| whole_run | cgroup_peak | bytes | 299089920 | 299089920 | 299089920 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 230 | 230 | 230 | 1 |
| whole_run | cpu_ms | ms | 3960 | 3960 | 3960 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 262434816 | 262434816 | 262434816 | 1 |
