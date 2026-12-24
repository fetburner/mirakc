# A-prime (x86_64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T22:19:57+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16671 | 16671 | 16671 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 168116224 | 168116224 | 168116224 | 1 |
| idle | pss | bytes | 112220160 | 112220160 | 112220160 | 1 |
| idle | rss | bytes | 114610176 | 114610176 | 114610176 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.384 | 0.384 | 0.384 | 1 |
| program_by_id | latency p50 | ms | 0.258 | 0.258 | 0.258 | 1 |
| program_by_id | latency p95 | ms | 0.324 | 0.324 | 0.324 | 1 |
| program_by_id | latency p99 | ms | 0.336 | 0.336 | 0.336 | 1 |
| program_by_id | logical_write_bytes | bytes | 1382072 | 1382072 | 1382072 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3453.511 | 3453.511 | 3453.511 | 1 |
| programs_all | cpu_ms | ms | 63120 | 63120 | 63120 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 77.994 | 77.994 | 77.994 | 1 |
| programs_all | latency p50 | ms | 60.271 | 60.271 | 60.271 | 1 |
| programs_all | latency p95 | ms | 70.807 | 70.807 | 70.807 | 1 |
| programs_all | latency p99 | ms | 73.03 | 73.03 | 73.03 | 1 |
| programs_all | logical_write_bytes | bytes | 20531844608 | 20531844608 | 20531844608 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.929 | 15.929 | 15.929 | 1 |
| programs_by_service | cpu_ms | ms | 810 | 810 | 810 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.553 | 1.553 | 1.553 | 1 |
| programs_by_service | latency p50 | ms | 1.005 | 1.005 | 1.005 | 1 |
| programs_by_service | latency p95 | ms | 1.092 | 1.092 | 1.092 | 1 |
| programs_by_service | latency p99 | ms | 1.163 | 1.163 | 1.163 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310824884 | 310824884 | 310824884 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 973.327 | 973.327 | 973.327 | 1 |
| record_by_id | cpu_ms | ms | 200 | 200 | 200 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.449 | 0.449 | 0.449 | 1 |
| record_by_id | latency p50 | ms | 0.349 | 0.349 | 0.349 | 1 |
| record_by_id | latency p95 | ms | 0.396 | 0.396 | 0.396 | 1 |
| record_by_id | latency p99 | ms | 0.415 | 0.415 | 0.415 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482843 | 1482843 | 1482843 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2683.491 | 2683.491 | 2683.491 | 1 |
| records_list | cpu_ms | ms | 2350 | 2350 | 2350 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 3.152 | 3.152 | 3.152 | 1 |
| records_list | latency p50 | ms | 2.51 | 2.51 | 2.51 | 1 |
| records_list | latency p95 | ms | 2.577 | 2.577 | 2.577 | 1 |
| records_list | latency p99 | ms | 2.658 | 2.658 | 2.658 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 393.94 | 393.94 | 393.94 | 1 |
| schedule_add | cpu_ms | ms | 1800 | 1800 | 1800 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 6.199 | 6.199 | 6.199 | 1 |
| schedule_add | latency p50 | ms | 2.535 | 2.535 | 2.535 | 1 |
| schedule_add | latency p95 | ms | 3.899 | 3.899 | 3.899 | 1 |
| schedule_add | latency p99 | ms | 4.213 | 4.213 | 4.213 | 1 |
| schedule_add | logical_write_bytes | bytes | 998434540 | 998434540 | 998434540 | 1 |
| schedule_add | physical_write_bytes | bytes | 998928384 | 998928384 | 998928384 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 381.242 | 381.242 | 381.242 | 1 |
| schedule_delete | cpu_ms | ms | 1850 | 1850 | 1850 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 6.071 | 6.071 | 6.071 | 1 |
| schedule_delete | latency p50 | ms | 2.396 | 2.396 | 2.396 | 1 |
| schedule_delete | latency p95 | ms | 3.977 | 3.977 | 3.977 | 1 |
| schedule_delete | latency p99 | ms | 4.365 | 4.365 | 4.365 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1004713608 | 1004713608 | 1004713608 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1006809088 | 1006809088 | 1006809088 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 404.897 | 404.897 | 404.897 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.394 | 0.394 | 0.394 | 1 |
| schedules_list | latency p50 | ms | 0.318 | 0.318 | 0.318 | 1 |
| schedules_list | latency p95 | ms | 0.365 | 0.365 | 0.365 | 1 |
| schedules_list | latency p99 | ms | 0.373 | 0.373 | 0.373 | 1 |
| schedules_list | logical_write_bytes | bytes | 14086000 | 14086000 | 14086000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2968.342 | 2968.342 | 2968.342 | 1 |
| startup | data_ready max | ms | 673.081 | 673.081 | 673.081 | 1 |
| startup | data_ready p50 | ms | 660.264 | 660.264 | 660.264 | 1 |
| startup | http_ready max | ms | 60.934 | 60.934 | 60.934 | 1 |
| startup | http_ready p50 | ms | 55.183 | 55.183 | 55.183 | 1 |
| whole_run | cgroup_peak | bytes | 255635456 | 255635456 | 255635456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 300 | 300 | 300 | 1 |
| whole_run | cpu_ms | ms | 77870 | 77870 | 77870 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 197079040 | 197079040 | 197079040 | 1 |
