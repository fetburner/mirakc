# A-prime (x86_64-small-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:26:57+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 18348 | 18348 | 18348 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 173096960 | 173096960 | 173096960 | 1 |
| idle | pss | bytes | 117292032 | 117292032 | 117292032 | 1 |
| idle | rss | bytes | 119750656 | 119750656 | 119750656 | 1 |
| program_by_id | cpu_ms | ms | 80 | 80 | 80 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.369 | 0.369 | 0.369 | 1 |
| program_by_id | latency p50 | ms | 0.192 | 0.192 | 0.192 | 1 |
| program_by_id | latency p95 | ms | 0.231 | 0.231 | 0.231 | 1 |
| program_by_id | latency p99 | ms | 0.248 | 0.248 | 0.248 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393184 | 1393184 | 1393184 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 4994.658 | 4994.658 | 4994.658 | 1 |
| programs_all | cpu_ms | ms | 57200 | 57200 | 57200 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 70.88 | 70.88 | 70.88 | 1 |
| programs_all | latency p50 | ms | 57.707 | 57.707 | 57.707 | 1 |
| programs_all | latency p95 | ms | 63.208 | 63.208 | 63.208 | 1 |
| programs_all | latency p99 | ms | 67.308 | 67.308 | 67.308 | 1 |
| programs_all | logical_write_bytes | bytes | 20531856112 | 20531856112 | 20531856112 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.132 | 17.132 | 17.132 | 1 |
| programs_by_service | cpu_ms | ms | 720 | 720 | 720 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 6.654 | 6.654 | 6.654 | 1 |
| programs_by_service | latency p50 | ms | 0.85 | 0.85 | 0.85 | 1 |
| programs_by_service | latency p95 | ms | 0.996 | 0.996 | 0.996 | 1 |
| programs_by_service | latency p99 | ms | 1.033 | 1.033 | 1.033 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310827684 | 310827684 | 310827684 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1113.866 | 1113.866 | 1113.866 | 1 |
| record_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.482 | 0.482 | 0.482 | 1 |
| record_by_id | latency p50 | ms | 0.227 | 0.227 | 0.227 | 1 |
| record_by_id | latency p95 | ms | 0.31 | 0.31 | 0.31 | 1 |
| record_by_id | latency p99 | ms | 0.344 | 0.344 | 0.344 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480282 | 1480282 | 1480282 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3984.19 | 3984.19 | 3984.19 | 1 |
| records_list | cpu_ms | ms | 1560 | 1560 | 1560 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.702 | 2.702 | 2.702 | 1 |
| records_list | latency p50 | ms | 1.729 | 1.729 | 1.729 | 1 |
| records_list | latency p95 | ms | 1.829 | 1.829 | 1.829 | 1 |
| records_list | latency p99 | ms | 1.874 | 1.874 | 1.874 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 569.085 | 569.085 | 569.085 | 1 |
| schedule_add | cpu_ms | ms | 1910 | 1910 | 1910 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 12.914 | 12.914 | 12.914 | 1 |
| schedule_add | latency p50 | ms | 3.575 | 3.575 | 3.575 | 1 |
| schedule_add | latency p95 | ms | 9.832 | 9.832 | 9.832 | 1 |
| schedule_add | latency p99 | ms | 10.035 | 10.035 | 10.035 | 1 |
| schedule_add | logical_write_bytes | bytes | 1016919625 | 1016919625 | 1016919625 | 1 |
| schedule_add | physical_write_bytes | bytes | 1017430016 | 1017430016 | 1017430016 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 223.721 | 223.721 | 223.721 | 1 |
| schedule_delete | cpu_ms | ms | 2000 | 2000 | 2000 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 12.197 | 12.197 | 12.197 | 1 |
| schedule_delete | latency p50 | ms | 3.336 | 3.336 | 3.336 | 1 |
| schedule_delete | latency p95 | ms | 9.817 | 9.817 | 9.817 | 1 |
| schedule_delete | latency p99 | ms | 10.049 | 10.049 | 10.049 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1024071372 | 1024071372 | 1024071372 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1026170880 | 1026170880 | 1026170880 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 239.391 | 239.391 | 239.391 | 1 |
| schedules_list | cpu_ms | ms | 90 | 90 | 90 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.42 | 0.42 | 0.42 | 1 |
| schedules_list | latency p50 | ms | 0.23 | 0.23 | 0.23 | 1 |
| schedules_list | latency p95 | ms | 0.278 | 0.278 | 0.278 | 1 |
| schedules_list | latency p99 | ms | 0.299 | 0.299 | 0.299 | 1 |
| schedules_list | logical_write_bytes | bytes | 15745000 | 15745000 | 15745000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4384.936 | 4384.936 | 4384.936 | 1 |
| startup | data_ready max | ms | 581.786 | 581.786 | 581.786 | 1 |
| startup | data_ready p50 | ms | 569.3 | 569.3 | 569.3 | 1 |
| startup | http_ready max | ms | 72.623 | 72.623 | 72.623 | 1 |
| startup | http_ready p50 | ms | 64.718 | 64.718 | 64.718 | 1 |
| whole_run | cgroup_peak | bytes | 286502912 | 286502912 | 286502912 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 70440 | 70440 | 70440 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 227958784 | 227958784 | 227958784 | 1 |
