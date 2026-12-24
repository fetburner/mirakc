# A (x86_64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T14:12:08+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 13716 | 13716 | 13716 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 171683840 | 171683840 | 171683840 | 1 |
| idle | pss | bytes | 116164608 | 116164608 | 116164608 | 1 |
| idle | rss | bytes | 118595584 | 118595584 | 118595584 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.331 | 0.331 | 0.331 | 1 |
| program_by_id | latency p50 | ms | 0.107 | 0.107 | 0.107 | 1 |
| program_by_id | latency p95 | ms | 0.129 | 0.129 | 0.129 | 1 |
| program_by_id | latency p99 | ms | 0.14 | 0.14 | 0.14 | 1 |
| program_by_id | logical_write_bytes | bytes | 1379111 | 1379111 | 1379111 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8476.882 | 8476.882 | 8476.882 | 1 |
| programs_all | cpu_ms | ms | 45500 | 45500 | 45500 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 62.895 | 62.895 | 62.895 | 1 |
| programs_all | latency p50 | ms | 45.888 | 45.888 | 45.888 | 1 |
| programs_all | latency p95 | ms | 51.105 | 51.105 | 51.105 | 1 |
| programs_all | latency p99 | ms | 56.026 | 56.026 | 56.026 | 1 |
| programs_all | logical_write_bytes | bytes | 20531872112 | 20531872112 | 20531872112 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.519 | 21.519 | 21.519 | 1 |
| programs_by_service | cpu_ms | ms | 610 | 610 | 610 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 10.766 | 10.766 | 10.766 | 1 |
| programs_by_service | latency p50 | ms | 0.75 | 0.75 | 0.75 | 1 |
| programs_by_service | latency p95 | ms | 0.851 | 0.851 | 0.851 | 1 |
| programs_by_service | latency p99 | ms | 0.907 | 0.907 | 0.907 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310969644 | 310969644 | 310969644 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1286.269 | 1286.269 | 1286.269 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.367 | 0.367 | 0.367 | 1 |
| record_by_id | latency p50 | ms | 0.175 | 0.175 | 0.175 | 1 |
| record_by_id | latency p95 | ms | 0.208 | 0.208 | 0.208 | 1 |
| record_by_id | latency p99 | ms | 0.222 | 0.222 | 0.222 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485426 | 1485426 | 1485426 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5366.371 | 5366.371 | 5366.371 | 1 |
| records_list | cpu_ms | ms | 4340 | 4340 | 4340 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 4.913 | 4.913 | 4.913 | 1 |
| records_list | latency p50 | ms | 3.979 | 3.979 | 3.979 | 1 |
| records_list | latency p95 | ms | 4.484 | 4.484 | 4.484 | 1 |
| records_list | latency p99 | ms | 4.556 | 4.556 | 4.556 | 1 |
| records_list | logical_write_bytes | bytes | 129046032 | 129046032 | 129046032 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 253.113 | 253.113 | 253.113 | 1 |
| schedule_add | cpu_ms | ms | 1380 | 1380 | 1380 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.427 | 8.427 | 8.427 | 1 |
| schedule_add | latency p50 | ms | 1.731 | 1.731 | 1.731 | 1 |
| schedule_add | latency p95 | ms | 7.865 | 7.865 | 7.865 | 1 |
| schedule_add | latency p99 | ms | 8.176 | 8.176 | 8.176 | 1 |
| schedule_add | logical_write_bytes | bytes | 992391325 | 992391325 | 992391325 | 1 |
| schedule_add | physical_write_bytes | bytes | 992923648 | 992923648 | 992923648 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 277.227 | 277.227 | 277.227 | 1 |
| schedule_delete | cpu_ms | ms | 1320 | 1320 | 1320 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 6.863 | 6.863 | 6.863 | 1 |
| schedule_delete | latency p50 | ms | 2.832 | 2.832 | 2.832 | 1 |
| schedule_delete | latency p95 | ms | 6.416 | 6.416 | 6.416 | 1 |
| schedule_delete | latency p99 | ms | 6.77 | 6.77 | 6.77 | 1 |
| schedule_delete | logical_write_bytes | bytes | 998153376 | 998153376 | 998153376 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1000271872 | 1000271872 | 1000271872 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 299.698 | 299.698 | 299.698 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.398 | 0.398 | 0.398 | 1 |
| schedules_list | latency p50 | ms | 0.129 | 0.129 | 0.129 | 1 |
| schedules_list | latency p95 | ms | 0.158 | 0.158 | 0.158 | 1 |
| schedules_list | latency p99 | ms | 0.177 | 0.177 | 0.177 | 1 |
| schedules_list | logical_write_bytes | bytes | 11159000 | 11159000 | 11159000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 7060.834 | 7060.834 | 7060.834 | 1 |
| startup | data_ready max | ms | 425.961 | 425.961 | 425.961 | 1 |
| startup | data_ready p50 | ms | 414.54 | 414.54 | 414.54 | 1 |
| startup | http_ready max | ms | 56.098 | 56.098 | 56.098 | 1 |
| startup | http_ready p50 | ms | 49.806 | 49.806 | 49.806 | 1 |
| whole_run | cgroup_peak | bytes | 255447040 | 255447040 | 255447040 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 180 | 180 | 180 | 1 |
| whole_run | cpu_ms | ms | 58940 | 58940 | 58940 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 196993024 | 196993024 | 196993024 | 1 |
