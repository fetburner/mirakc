# A (x86_64-syscalls)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T22:09:52+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1586555 | 1586555 | 1586555 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 144367616 | 144367616 | 144367616 | 1 |
| idle | pss | bytes | 108136448 | 108136448 | 108136448 | 1 |
| idle | rss | bytes | 110571520 | 110571520 | 110571520 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.64 | 0.64 | 0.64 | 1 |
| program_by_id | latency p50 | ms | 0.181 | 0.181 | 0.181 | 1 |
| program_by_id | latency p95 | ms | 0.219 | 0.219 | 0.219 | 1 |
| program_by_id | latency p99 | ms | 0.64 | 0.64 | 0.64 | 1 |
| program_by_id | logical_write_bytes | bytes | 27221 | 27221 | 27221 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 4511.526 | 4511.526 | 4511.526 | 1 |
| programs_all | cpu_ms | ms | 1170 | 1170 | 1170 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 65.25 | 65.25 | 65.25 | 1 |
| programs_all | latency p50 | ms | 53.918 | 53.918 | 53.918 | 1 |
| programs_all | latency p95 | ms | 63.293 | 63.293 | 63.293 | 1 |
| programs_all | latency p99 | ms | 65.25 | 65.25 | 65.25 | 1 |
| programs_all | logical_write_bytes | bytes | 410635972 | 410635972 | 410635972 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 17.896 | 17.896 | 17.896 | 1 |
| programs_by_service | cpu_ms | ms | 20 | 20 | 20 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.979 | 1.979 | 1.979 | 1 |
| programs_by_service | latency p50 | ms | 0.757 | 0.757 | 0.757 | 1 |
| programs_by_service | latency p95 | ms | 1.27 | 1.27 | 1.27 | 1 |
| programs_by_service | latency p99 | ms | 1.979 | 1.979 | 1.979 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6308834 | 6308834 | 6308834 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 1183.071 | 1183.071 | 1183.071 | 1 |
| record_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.766 | 0.766 | 0.766 | 1 |
| record_by_id | latency p50 | ms | 0.189 | 0.189 | 0.189 | 1 |
| record_by_id | latency p95 | ms | 0.356 | 0.356 | 0.356 | 1 |
| record_by_id | latency p99 | ms | 0.766 | 0.766 | 0.766 | 1 |
| record_by_id | logical_write_bytes | bytes | 29544 | 29544 | 29544 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 20 | 20 | 20 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 56 | 56 | 56 | 1 |
| record_by_id | throughput | requests/s | 4153.234 | 4153.234 | 4153.234 | 1 |
| records_list | cpu_ms | ms | 8950 | 8950 | 8950 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 449.656 | 449.656 | 449.656 | 1 |
| records_list | latency p50 | ms | 421.377 | 421.377 | 421.377 | 1 |
| records_list | latency p95 | ms | 449.321 | 449.321 | 449.321 | 1 |
| records_list | latency p99 | ms | 449.656 | 449.656 | 449.656 | 1 |
| records_list | logical_write_bytes | bytes | 257073680 | 257073680 | 257073680 | 1 |
| records_list | physical_write_bytes | bytes | 606208 | 606208 | 606208 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 200020 | 200020 | 200020 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 777120 | 777120 | 777120 | 1 |
| records_list | throughput | requests/s | 2.352 | 2.352 | 2.352 | 1 |
| schedule_add | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 32069856 | 32069856 | 32069856 | 1 |
| schedule_add | latency max | ms | 10.398 | 10.398 | 10.398 | 1 |
| schedule_add | latency p50 | ms | 8.417 | 8.417 | 8.417 | 1 |
| schedule_add | latency p95 | ms | 9.27 | 9.27 | 9.27 | 1 |
| schedule_add | latency p99 | ms | 10.398 | 10.398 | 10.398 | 1 |
| schedule_add | logical_write_bytes | bytes | 32106275 | 32106275 | 32106275 | 1 |
| schedule_add | physical_write_bytes | bytes | 32112640 | 32112640 | 32112640 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_open | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 116.672 | 116.672 | 116.672 | 1 |
| schedule_delete | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 32035747 | 32035747 | 32035747 | 1 |
| schedule_delete | latency max | ms | 9.313 | 9.313 | 9.313 | 1 |
| schedule_delete | latency p50 | ms | 8.323 | 8.323 | 8.323 | 1 |
| schedule_delete | latency p95 | ms | 8.962 | 8.962 | 8.962 | 1 |
| schedule_delete | latency p99 | ms | 9.313 | 9.313 | 9.313 | 1 |
| schedule_delete | logical_write_bytes | bytes | 32040647 | 32040647 | 32040647 | 1 |
| schedule_delete | physical_write_bytes | bytes | 32079872 | 32079872 | 32079872 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_open | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 119.573 | 119.573 | 119.573 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.173 | 4.173 | 4.173 | 1 |
| schedules_list | latency p50 | ms | 2.66 | 2.66 | 2.66 | 1 |
| schedules_list | latency p95 | ms | 3.869 | 3.869 | 3.869 | 1 |
| schedules_list | latency p99 | ms | 4.173 | 4.173 | 4.173 | 1 |
| schedules_list | logical_write_bytes | bytes | 25335420 | 25335420 | 25335420 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 350.701 | 350.701 | 350.701 | 1 |
| startup | data_ready | ms | 3036.506 | 3036.506 | 3036.506 | 1 |
| startup | file_write_bytes | bytes | 235082711 | 235082711 | 235082711 | 1 |
| startup | http_ready | ms | 22.759 | 22.759 | 22.759 | 1 |
| startup | syscall_fsync | calls | 236 | 236 | 236 | 1 |
| startup | syscall_open | calls | 10442 | 10442 | 10442 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 236 | 236 | 236 | 1 |
| startup | syscall_stat | calls | 39164 | 39164 | 39164 | 1 |
| whole_run | cgroup_peak | bytes | 252051456 | 252051456 | 252051456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 13040 | 13040 | 13040 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 213295104 | 213295104 | 213295104 | 1 |
