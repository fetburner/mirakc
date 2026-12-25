# B-delete-1m (aarch64-select)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:51:32+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 25387008 | 25387008 | 25387008 | 1 |
| idle | cgroup_current | bytes | 236343296 | 236343296 | 236343296 | 1 |
| idle | pss | bytes | 126813184 | 126813184 | 126813184 | 1 |
| idle | rss | bytes | 128544768 | 128544768 | 128544768 | 1 |
| program_by_id | cpu_ms | ms | 10 | 10 | 10 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.199 | 0.199 | 0.199 | 1 |
| program_by_id | latency p50 | ms | 0.081 | 0.081 | 0.081 | 1 |
| program_by_id | latency p95 | ms | 0.089 | 0.089 | 0.089 | 1 |
| program_by_id | latency p99 | ms | 0.097 | 0.097 | 0.097 | 1 |
| program_by_id | logical_write_bytes | bytes | 275043 | 275043 | 275043 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 200 | 200 | 200 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 200 | 200 | 200 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 11391.263 | 11391.263 | 11391.263 | 1 |
| programs_all | cpu_ms | ms | 8680 | 8680 | 8680 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 45.014 | 45.014 | 45.014 | 1 |
| programs_all | latency p50 | ms | 42.723 | 42.723 | 42.723 | 1 |
| programs_all | latency p95 | ms | 44.125 | 44.125 | 44.125 | 1 |
| programs_all | latency p99 | ms | 44.976 | 44.976 | 44.976 | 1 |
| programs_all | logical_write_bytes | bytes | 4106327384 | 4106327384 | 4106327384 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 200 | 200 | 200 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 200 | 200 | 200 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 23.453 | 23.453 | 23.453 | 1 |
| programs_by_service | cpu_ms | ms | 100 | 100 | 100 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.848 | 0.848 | 0.848 | 1 |
| programs_by_service | latency p50 | ms | 0.561 | 0.561 | 0.561 | 1 |
| programs_by_service | latency p95 | ms | 0.638 | 0.638 | 0.638 | 1 |
| programs_by_service | latency p99 | ms | 0.712 | 0.712 | 0.712 | 1 |
| programs_by_service | logical_write_bytes | bytes | 62156602 | 62156602 | 62156602 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 200 | 200 | 200 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 200 | 200 | 200 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 1742.765 | 1742.765 | 1742.765 | 1 |
| record_by_id | cpu_ms | ms | 20 | 20 | 20 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.305 | 0.305 | 0.305 | 1 |
| record_by_id | latency p50 | ms | 0.121 | 0.121 | 0.121 | 1 |
| record_by_id | latency p95 | ms | 0.132 | 0.132 | 0.132 | 1 |
| record_by_id | latency p99 | ms | 0.161 | 0.161 | 0.161 | 1 |
| record_by_id | logical_write_bytes | bytes | 294157 | 294157 | 294157 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 200 | 200 | 200 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_operations | operations | 200 | 200 | 200 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 782 | 782 | 782 | 1 |
| record_by_id | throughput | requests/s | 7731.042 | 7731.042 | 7731.042 | 1 |
| records_list | cpu_ms | ms | 16230 | 16230 | 16230 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 83.346 | 83.346 | 83.346 | 1 |
| records_list | latency p50 | ms | 81.463 | 81.463 | 81.463 | 1 |
| records_list | latency p95 | ms | 82.985 | 82.985 | 82.985 | 1 |
| records_list | latency p99 | ms | 83.188 | 83.188 | 83.188 | 1 |
| records_list | logical_write_bytes | bytes | 2548728600 | 2548728600 | 2548728600 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 200 | 200 | 200 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_operations | operations | 200 | 200 | 200 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 3770800 | 3770800 | 3770800 | 1 |
| records_list | throughput | requests/s | 12.292 | 12.292 | 12.292 | 1 |
| schedule_add | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 15155456 | 15155456 | 15155456 | 1 |
| schedule_add | latency max | ms | 3.764 | 3.764 | 3.764 | 1 |
| schedule_add | latency p50 | ms | 1.219 | 1.219 | 1.219 | 1 |
| schedule_add | latency p95 | ms | 1.386 | 1.386 | 1.386 | 1 |
| schedule_add | latency p99 | ms | 3.29 | 3.29 | 3.29 | 1 |
| schedule_add | logical_write_bytes | bytes | 15721210 | 15721210 | 15721210 | 1 |
| schedule_add | physical_write_bytes | bytes | 111304704 | 111304704 | 111304704 | 1 |
| schedule_add | requests | requests | 200 | 200 | 200 | 1 |
| schedule_add | syscall_fsync | calls | 1000 | 1000 | 1000 | 1 |
| schedule_add | syscall_open | calls | 600 | 600 | 600 | 1 |
| schedule_add | syscall_operations | operations | 200 | 200 | 200 | 1 |
| schedule_add | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_stat | calls | 800 | 800 | 800 | 1 |
| schedule_add | throughput | requests/s | 787.227 | 787.227 | 787.227 | 1 |
| schedule_delete | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 18553912 | 18553912 | 18553912 | 1 |
| schedule_delete | latency max | ms | 3.846 | 3.846 | 3.846 | 1 |
| schedule_delete | latency p50 | ms | 1.07 | 1.07 | 1.07 | 1 |
| schedule_delete | latency p95 | ms | 1.241 | 1.241 | 1.241 | 1 |
| schedule_delete | latency p99 | ms | 2.289 | 2.289 | 2.289 | 1 |
| schedule_delete | logical_write_bytes | bytes | 18601092 | 18601092 | 18601092 | 1 |
| schedule_delete | physical_write_bytes | bytes | 165978112 | 165978112 | 165978112 | 1 |
| schedule_delete | requests | requests | 300 | 300 | 300 | 1 |
| schedule_delete | syscall_fsync | calls | 1500 | 1500 | 1500 | 1 |
| schedule_delete | syscall_open | calls | 900 | 900 | 900 | 1 |
| schedule_delete | syscall_operations | operations | 300 | 300 | 300 | 1 |
| schedule_delete | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_stat | calls | 1200 | 1200 | 1200 | 1 |
| schedule_delete | throughput | requests/s | 892.651 | 892.651 | 892.651 | 1 |
| schedules_list | cpu_ms | ms | 470 | 470 | 470 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 3.015 | 3.015 | 3.015 | 1 |
| schedules_list | latency p50 | ms | 2.512 | 2.512 | 2.512 | 1 |
| schedules_list | latency p95 | ms | 2.647 | 2.647 | 2.647 | 1 |
| schedules_list | latency p99 | ms | 2.715 | 2.715 | 2.715 | 1 |
| schedules_list | logical_write_bytes | bytes | 258132400 | 258132400 | 258132400 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 200 | 200 | 200 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 200 | 200 | 200 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 392.854 | 392.854 | 392.854 | 1 |
| startup | data_ready max | ms | 535.256 | 535.256 | 535.256 | 1 |
| startup | data_ready p50 | ms | 518.49 | 518.49 | 518.49 | 1 |
| startup | file_write_bytes | bytes | 27151188 | 27151188 | 27151188 | 1 |
| startup | http_ready max | ms | 50.197 | 50.197 | 50.197 | 1 |
| startup | http_ready p50 | ms | 46.622 | 46.622 | 46.622 | 1 |
| startup | syscall_fsync | calls | 511 | 511 | 511 | 1 |
| startup | syscall_open | calls | 418 | 418 | 418 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 3 | 3 | 3 | 1 |
| startup | syscall_stat | calls | 12040 | 12040 | 12040 | 1 |
| whole_run | cgroup_peak | bytes | 380436480 | 380436480 | 380436480 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 160 | 160 | 160 | 1 |
| whole_run | cpu_ms | ms | 39210 | 39210 | 39210 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 266891264 | 266891264 | 266891264 | 1 |
