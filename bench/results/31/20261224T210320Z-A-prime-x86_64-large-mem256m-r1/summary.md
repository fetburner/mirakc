# A-prime (x86_64-large-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T21:03:20+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1590939 | 1590939 | 1590939 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 242442240 | 242442240 | 242442240 | 1 |
| idle | pss | bytes | 150292480 | 150292480 | 150292480 | 1 |
| idle | rss | bytes | 152748032 | 152748032 | 152748032 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.61 | 0.61 | 0.61 | 1 |
| program_by_id | latency p50 | ms | 0.132 | 0.132 | 0.132 | 1 |
| program_by_id | latency p95 | ms | 0.188 | 0.188 | 0.188 | 1 |
| program_by_id | latency p99 | ms | 0.213 | 0.213 | 0.213 | 1 |
| program_by_id | logical_write_bytes | bytes | 1369116 | 1369116 | 1369116 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6653.962 | 6653.962 | 6653.962 | 1 |
| programs_all | cpu_ms | ms | 52180 | 52180 | 52180 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 70.75 | 70.75 | 70.75 | 1 |
| programs_all | latency p50 | ms | 51.158 | 51.158 | 51.158 | 1 |
| programs_all | latency p95 | ms | 55.431 | 55.431 | 55.431 | 1 |
| programs_all | latency p99 | ms | 59.824 | 59.824 | 59.824 | 1 |
| programs_all | logical_write_bytes | bytes | 20531676224 | 20531676224 | 20531676224 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.457 | 19.457 | 19.457 | 1 |
| programs_by_service | cpu_ms | ms | 560 | 560 | 560 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.137 | 1.137 | 1.137 | 1 |
| programs_by_service | latency p50 | ms | 0.687 | 0.687 | 0.687 | 1 |
| programs_by_service | latency p95 | ms | 0.771 | 0.771 | 0.771 | 1 |
| programs_by_service | latency p99 | ms | 0.809 | 0.809 | 0.809 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310998253 | 310998253 | 310998253 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1423.173 | 1423.173 | 1423.173 | 1 |
| record_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 3.41 | 3.41 | 3.41 | 1 |
| record_by_id | latency p50 | ms | 0.334 | 0.334 | 0.334 | 1 |
| record_by_id | latency p95 | ms | 0.416 | 0.416 | 0.416 | 1 |
| record_by_id | latency p99 | ms | 0.453 | 0.453 | 0.453 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474635 | 1474635 | 1474635 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3125.433 | 3125.433 | 3125.433 | 1 |
| records_list | cpu_ms | ms | 262750 | 262750 | 262750 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1720.883 | 1720.883 | 1720.883 | 1 |
| records_list | latency p50 | ms | 1349.129 | 1349.129 | 1349.129 | 1 |
| records_list | latency p95 | ms | 1448.29 | 1448.29 | 1448.29 | 1 |
| records_list | latency p99 | ms | 1529.816 | 1529.816 | 1529.816 | 1 |
| records_list | logical_write_bytes | bytes | 12773830000 | 12773830000 | 12773830000 | 1 |
| records_list | physical_write_bytes | bytes | 30941184 | 30941184 | 30941184 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 0.738 | 0.738 | 0.738 | 1 |
| schedule_add | cpu_ms | ms | 4950 | 4950 | 4950 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 67.334 | 67.334 | 67.334 | 1 |
| schedule_add | latency p50 | ms | 14.137 | 14.137 | 14.137 | 1 |
| schedule_add | latency p95 | ms | 18.903 | 18.903 | 18.903 | 1 |
| schedule_add | latency p99 | ms | 22.454 | 22.454 | 22.454 | 1 |
| schedule_add | logical_write_bytes | bytes | 2567035293 | 2567035293 | 2567035293 | 1 |
| schedule_add | physical_write_bytes | bytes | 2567573504 | 2567573504 | 2567573504 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 68.138 | 68.138 | 68.138 | 1 |
| schedule_delete | cpu_ms | ms | 5490 | 5490 | 5490 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 36.942 | 36.942 | 36.942 | 1 |
| schedule_delete | latency p50 | ms | 14.537 | 14.537 | 14.537 | 1 |
| schedule_delete | latency p95 | ms | 18.612 | 18.612 | 18.612 | 1 |
| schedule_delete | latency p99 | ms | 20.284 | 20.284 | 20.284 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2731079967 | 2731079967 | 2731079967 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2733211648 | 2733211648 | 2733211648 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 70.002 | 70.002 | 70.002 | 1 |
| schedules_list | cpu_ms | ms | 2370 | 2370 | 2370 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 5.336 | 5.336 | 5.336 | 1 |
| schedules_list | latency p50 | ms | 2.467 | 2.467 | 2.467 | 1 |
| schedules_list | latency p95 | ms | 3.497 | 3.497 | 3.497 | 1 |
| schedules_list | latency p99 | ms | 4.146 | 4.146 | 4.146 | 1 |
| schedules_list | logical_write_bytes | bytes | 1271061000 | 1271061000 | 1271061000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 376.352 | 376.352 | 376.352 | 1 |
| startup | data_ready max | ms | 4277.465 | 4277.465 | 4277.465 | 1 |
| startup | data_ready p50 | ms | 4144.375 | 4144.375 | 4144.375 | 1 |
| startup | http_ready max | ms | 63.158 | 63.158 | 63.158 | 1 |
| startup | http_ready p50 | ms | 60.268 | 60.268 | 60.268 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 362790 | 362790 | 362790 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 247996416 | 247996416 | 247996416 | 1 |
