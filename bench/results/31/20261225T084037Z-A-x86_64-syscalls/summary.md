# A (x86_64-syscalls)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T08:40:37+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1638541 | 1638541 | 1638541 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 152776704 | 152776704 | 152776704 | 1 |
| idle | pss | bytes | 116484096 | 116484096 | 116484096 | 1 |
| idle | rss | bytes | 118972416 | 118972416 | 118972416 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 1.152 | 1.152 | 1.152 | 1 |
| program_by_id | latency p50 | ms | 0.184 | 0.184 | 0.184 | 1 |
| program_by_id | latency p95 | ms | 0.537 | 0.537 | 0.537 | 1 |
| program_by_id | latency p99 | ms | 1.152 | 1.152 | 1.152 | 1 |
| program_by_id | logical_write_bytes | bytes | 26221 | 26221 | 26221 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 20 | 20 | 20 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 3356.72 | 3356.72 | 3356.72 | 1 |
| programs_all | cpu_ms | ms | 1160 | 1160 | 1160 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 69.602 | 69.602 | 69.602 | 1 |
| programs_all | latency p50 | ms | 54.195 | 54.195 | 54.195 | 1 |
| programs_all | latency p95 | ms | 65.414 | 65.414 | 65.414 | 1 |
| programs_all | latency p99 | ms | 69.602 | 69.602 | 69.602 | 1 |
| programs_all | logical_write_bytes | bytes | 410636156 | 410636156 | 410636156 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 20 | 20 | 20 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 17.416 | 17.416 | 17.416 | 1 |
| programs_by_service | cpu_ms | ms | 10 | 10 | 10 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.297 | 1.297 | 1.297 | 1 |
| programs_by_service | latency p50 | ms | 0.763 | 0.763 | 0.763 | 1 |
| programs_by_service | latency p95 | ms | 0.945 | 0.945 | 0.945 | 1 |
| programs_by_service | latency p99 | ms | 1.297 | 1.297 | 1.297 | 1 |
| programs_by_service | logical_write_bytes | bytes | 6199774 | 6199774 | 6199774 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 20 | 20 | 20 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 1223.431 | 1223.431 | 1223.431 | 1 |
| record_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.71 | 0.71 | 0.71 | 1 |
| record_by_id | latency p50 | ms | 0.286 | 0.286 | 0.286 | 1 |
| record_by_id | latency p95 | ms | 0.404 | 0.404 | 0.404 | 1 |
| record_by_id | latency p99 | ms | 0.71 | 0.71 | 0.71 | 1 |
| record_by_id | logical_write_bytes | bytes | 29041 | 29041 | 29041 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 20 | 20 | 20 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 20 | 20 | 20 | 1 |
| record_by_id | syscall_operations | operations | 20 | 20 | 20 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 56 | 56 | 56 | 1 |
| record_by_id | throughput | requests/s | 3071.889 | 3071.889 | 3071.889 | 1 |
| records_list | cpu_ms | ms | 8930 | 8930 | 8930 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 438.825 | 438.825 | 438.825 | 1 |
| records_list | latency p50 | ms | 416.099 | 416.099 | 416.099 | 1 |
| records_list | latency p95 | ms | 438.495 | 438.495 | 438.495 | 1 |
| records_list | latency p99 | ms | 438.825 | 438.825 | 438.825 | 1 |
| records_list | logical_write_bytes | bytes | 257076392 | 257076392 | 257076392 | 1 |
| records_list | physical_write_bytes | bytes | 606208 | 606208 | 606208 | 1 |
| records_list | requests | requests | 20 | 20 | 20 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 200020 | 200020 | 200020 | 1 |
| records_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 777120 | 777120 | 777120 | 1 |
| records_list | throughput | requests/s | 2.41 | 2.41 | 2.41 | 1 |
| schedule_add | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 33127120 | 33127120 | 33127120 | 1 |
| schedule_add | latency max | ms | 13.764 | 13.764 | 13.764 | 1 |
| schedule_add | latency p50 | ms | 6.995 | 6.995 | 6.995 | 1 |
| schedule_add | latency p95 | ms | 9.861 | 9.861 | 9.861 | 1 |
| schedule_add | latency p99 | ms | 13.764 | 13.764 | 13.764 | 1 |
| schedule_add | logical_write_bytes | bytes | 33162834 | 33162834 | 33162834 | 1 |
| schedule_add | physical_write_bytes | bytes | 33173504 | 33173504 | 33173504 | 1 |
| schedule_add | requests | requests | 20 | 20 | 20 | 1 |
| schedule_add | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_open | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_add | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 158.573 | 158.573 | 158.573 | 1 |
| schedule_delete | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 33093739 | 33093739 | 33093739 | 1 |
| schedule_delete | latency max | ms | 9.824 | 9.824 | 9.824 | 1 |
| schedule_delete | latency p50 | ms | 6.886 | 6.886 | 6.886 | 1 |
| schedule_delete | latency p95 | ms | 9.796 | 9.796 | 9.796 | 1 |
| schedule_delete | latency p99 | ms | 9.824 | 9.824 | 9.824 | 1 |
| schedule_delete | logical_write_bytes | bytes | 33098663 | 33098663 | 33098663 | 1 |
| schedule_delete | physical_write_bytes | bytes | 33140736 | 33140736 | 33140736 | 1 |
| schedule_delete | requests | requests | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_fsync | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_open | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_rename | calls | 20 | 20 | 20 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 171.829 | 171.829 | 171.829 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.129 | 4.129 | 4.129 | 1 |
| schedules_list | latency p50 | ms | 2.94 | 2.94 | 2.94 | 1 |
| schedules_list | latency p95 | ms | 3.175 | 3.175 | 3.175 | 1 |
| schedules_list | latency p99 | ms | 4.129 | 4.129 | 4.129 | 1 |
| schedules_list | logical_write_bytes | bytes | 26393640 | 26393640 | 26393640 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 20 | 20 | 20 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 20 | 20 | 20 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 330.742 | 330.742 | 330.742 | 1 |
| startup | data_ready | ms | 2920.248 | 2920.248 | 2920.248 | 1 |
| startup | file_write_bytes | bytes | 241996849 | 241996849 | 241996849 | 1 |
| startup | http_ready | ms | 16.089 | 16.089 | 16.089 | 1 |
| startup | syscall_fsync | calls | 236 | 236 | 236 | 1 |
| startup | syscall_open | calls | 10442 | 10442 | 10442 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 236 | 236 | 236 | 1 |
| startup | syscall_stat | calls | 39164 | 39164 | 39164 | 1 |
| whole_run | cgroup_peak | bytes | 289570816 | 289570816 | 289570816 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 230 | 230 | 230 | 1 |
| whole_run | cpu_ms | ms | 13210 | 13210 | 13210 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 250122240 | 250122240 | 250122240 | 1 |
