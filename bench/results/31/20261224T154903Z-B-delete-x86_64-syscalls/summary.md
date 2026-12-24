# B-delete (x86_64-syscalls)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:49:03+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 24649728 | 24649728 | 24649728 | 1 |
| idle | cgroup_current | bytes | 203280384 | 203280384 | 203280384 | 1 |
| idle | pss | bytes | 170192896 | 170192896 | 170192896 | 1 |
| idle | rss | bytes | 172756992 | 172756992 | 172756992 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.739 | 0.739 | 0.739 | 1 |
| program_by_id | latency p50 | ms | 0.252 | 0.252 | 0.252 | 1 |
| program_by_id | latency p95 | ms | 0.417 | 0.417 | 0.417 | 1 |
| program_by_id | latency p99 | ms | 0.739 | 0.739 | 0.739 | 1 |
| program_by_id | logical_write_bytes | bytes | 26780 | 26780 | 26780 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 3228.136 | 3228.136 | 3228.136 | 1 |
| programs_all | cpu_ms | ms | 1430 | 1430 | 1430 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 82.807 | 82.807 | 82.807 | 1 |
| programs_all | latency p50 | ms | 77.099 | 77.099 | 77.099 | 1 |
| programs_all | latency p95 | ms | 82.219 | 82.219 | 82.219 | 1 |
| programs_all | latency p99 | ms | 82.807 | 82.807 | 82.807 | 1 |
| programs_all | logical_write_bytes | bytes | 410637428 | 410637428 | 410637428 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 13.557 | 13.557 | 13.557 | 1 |
| programs_by_service | cpu_ms | ms | 40 | 40 | 40 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 12.326 | 12.326 | 12.326 | 1 |
| programs_by_service | latency p50 | ms | 1.094 | 1.094 | 1.094 | 1 |
| programs_by_service | latency p95 | ms | 4.043 | 4.043 | 4.043 | 1 |
| programs_by_service | latency p99 | ms | 12.326 | 12.326 | 12.326 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6068864 | 6068864 | 6068864 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 538.495 | 538.495 | 538.495 | 1 |
| record_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.849 | 1.849 | 1.849 | 1 |
| record_by_id | latency p50 | ms | 0.35 | 0.35 | 0.35 | 1 |
| record_by_id | latency p95 | ms | 0.573 | 0.573 | 0.573 | 1 |
| record_by_id | latency p99 | ms | 1.849 | 1.849 | 1.849 | 1 |
| record_by_id | logical_write_bytes | bytes | 29619 | 29619 | 29619 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 78 | 78 | 78 | 1 |
| record_by_id | throughput | requests/s | 2156.576 | 2156.576 | 2156.576 | 1 |
| records_list | cpu_ms | ms | 2130 | 2130 | 2130 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 112.882 | 112.882 | 112.882 | 1 |
| records_list | latency p50 | ms | 107.575 | 107.575 | 107.575 | 1 |
| records_list | latency p95 | ms | 111.601 | 111.601 | 111.601 | 1 |
| records_list | latency p99 | ms | 112.882 | 112.882 | 112.882 | 1 |
| records_list | logical_write_bytes | bytes | 254872860 | 254872860 | 254872860 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 377080 | 377080 | 377080 | 1 |
| records_list | throughput | requests/s | 9.241 | 9.241 | 9.241 | 1 |
| schedule_add | cpu_ms | ms | 20 | 20 | 20 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 1629912 | 1629912 | 1629912 | 1 |
| schedule_add | latency max | ms | 3.479 | 3.479 | 3.479 | 1 |
| schedule_add | latency p50 | ms | 1.484 | 1.484 | 1.484 | 1 |
| schedule_add | latency p95 | ms | 2.055 | 2.055 | 2.055 | 1 |
| schedule_add | latency p99 | ms | 3.479 | 3.479 | 3.479 | 1 |
| schedule_add | logical_write_bytes | bytes | 1629073 | 1629073 | 1629073 | 1 |
| schedule_add | physical_write_bytes | bytes | 1753088 | 1753088 | 1753088 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 100 | 100 | 100 | 1 |
| schedule_add | syscall_open | calls | 60 | 60 | 60 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_stat | calls | 80 | 80 | 80 | 1 |
| schedule_add | throughput | requests/s | 594.388 | 594.388 | 594.388 | 1 |
| schedule_delete | cpu_ms | ms | 10 | 10 | 10 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 1265080 | 1265080 | 1265080 | 1 |
| schedule_delete | latency max | ms | 2.287 | 2.287 | 2.287 | 1 |
| schedule_delete | latency p50 | ms | 1.358 | 1.358 | 1.358 | 1 |
| schedule_delete | latency p95 | ms | 2.242 | 2.242 | 2.242 | 1 |
| schedule_delete | latency p99 | ms | 2.287 | 2.287 | 2.287 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1196076 | 1196076 | 1196076 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1347584 | 1347584 | 1347584 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 100 | 100 | 100 | 1 |
| schedule_delete | syscall_open | calls | 60 | 60 | 60 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_stat | calls | 80 | 80 | 80 | 1 |
| schedule_delete | throughput | requests/s | 649.587 | 649.587 | 649.587 | 1 |
| schedules_list | cpu_ms | ms | 90 | 90 | 90 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 6.066 | 6.066 | 6.066 | 1 |
| schedules_list | latency p50 | ms | 4.956 | 4.956 | 4.956 | 1 |
| schedules_list | latency p95 | ms | 5.178 | 5.178 | 5.178 | 1 |
| schedules_list | latency p99 | ms | 6.066 | 6.066 | 6.066 | 1 |
| schedules_list | logical_write_bytes | bytes | 26024040 | 26024040 | 26024040 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 196.985 | 196.985 | 196.985 | 1 |
| startup | data_ready | ms | 782.901 | 782.901 | 782.901 | 1 |
| startup | file_write_bytes | bytes | 27130692 | 27130692 | 27130692 | 1 |
| startup | http_ready | ms | 23.72 | 23.72 | 23.72 | 1 |
| startup | syscall_fsync | calls | 511 | 511 | 511 | 1 |
| startup | syscall_open | calls | 418 | 418 | 418 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 3 | 3 | 3 | 1 |
| startup | syscall_stat | calls | 12040 | 12040 | 12040 | 1 |
| whole_run | cgroup_peak | bytes | 285958144 | 285958144 | 285958144 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 4840 | 4840 | 4840 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 250675200 | 250675200 | 250675200 | 1 |
