# A-prime (x86_64-large-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T19:48:37+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1623528 | 1623528 | 1623528 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 295661568 | 295661568 | 295661568 | 1 |
| idle | pss | bytes | 153639936 | 153639936 | 153639936 | 1 |
| idle | rss | bytes | 156020736 | 156020736 | 156020736 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 1.061 | 1.061 | 1.061 | 1 |
| program_by_id | latency p50 | ms | 0.26 | 0.26 | 0.26 | 1 |
| program_by_id | latency p95 | ms | 0.323 | 0.323 | 0.323 | 1 |
| program_by_id | latency p99 | ms | 0.338 | 0.338 | 0.338 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373218 | 1373218 | 1373218 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3438.47 | 3438.47 | 3438.47 | 1 |
| programs_all | cpu_ms | ms | 60040 | 60040 | 60040 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 80.413 | 80.413 | 80.413 | 1 |
| programs_all | latency p50 | ms | 60.242 | 60.242 | 60.242 | 1 |
| programs_all | latency p95 | ms | 63.433 | 63.433 | 63.433 | 1 |
| programs_all | latency p99 | ms | 74.936 | 74.936 | 74.936 | 1 |
| programs_all | logical_write_bytes | bytes | 20531868624 | 20531868624 | 20531868624 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 16.474 | 16.474 | 16.474 | 1 |
| programs_by_service | cpu_ms | ms | 820 | 820 | 820 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.465 | 1.465 | 1.465 | 1 |
| programs_by_service | latency p50 | ms | 0.995 | 0.995 | 0.995 | 1 |
| programs_by_service | latency p95 | ms | 1.125 | 1.125 | 1.125 | 1 |
| programs_by_service | latency p99 | ms | 1.179 | 1.179 | 1.179 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310922568 | 310922568 | 310922568 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 973.692 | 973.692 | 973.692 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 4.508 | 4.508 | 4.508 | 1 |
| record_by_id | latency p50 | ms | 0.366 | 0.366 | 0.366 | 1 |
| record_by_id | latency p95 | ms | 0.408 | 0.408 | 0.408 | 1 |
| record_by_id | latency p99 | ms | 0.506 | 0.506 | 0.506 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473548 | 1473548 | 1473548 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2535.007 | 2535.007 | 2535.007 | 1 |
| records_list | cpu_ms | ms | 220600 | 220600 | 220600 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 240.287 | 240.287 | 240.287 | 1 |
| records_list | latency p50 | ms | 220.775 | 220.775 | 220.775 | 1 |
| records_list | latency p95 | ms | 226.423 | 226.423 | 226.423 | 1 |
| records_list | latency p99 | ms | 230.209 | 230.209 | 230.209 | 1 |
| records_list | logical_write_bytes | bytes | 12773830000 | 12773830000 | 12773830000 | 1 |
| records_list | physical_write_bytes | bytes | 30216192 | 30216192 | 30216192 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 4.52 | 4.52 | 4.52 | 1 |
| schedule_add | cpu_ms | ms | 4500 | 4500 | 4500 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 29.702 | 29.702 | 29.702 | 1 |
| schedule_add | latency p50 | ms | 5.788 | 5.788 | 5.788 | 1 |
| schedule_add | latency p95 | ms | 8.976 | 8.976 | 8.976 | 1 |
| schedule_add | latency p99 | ms | 21.324 | 21.324 | 21.324 | 1 |
| schedule_add | logical_write_bytes | bytes | 2606414275 | 2606414275 | 2606414275 | 1 |
| schedule_add | physical_write_bytes | bytes | 2606891008 | 2606891008 | 2606891008 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 159.182 | 159.182 | 159.182 | 1 |
| schedule_delete | cpu_ms | ms | 4590 | 4590 | 4590 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 33.354 | 33.354 | 33.354 | 1 |
| schedule_delete | latency p50 | ms | 5.682 | 5.682 | 5.682 | 1 |
| schedule_delete | latency p95 | ms | 9.217 | 9.217 | 9.217 | 1 |
| schedule_delete | latency p99 | ms | 22.731 | 22.731 | 22.731 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2773686508 | 2773686508 | 2773686508 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2775748608 | 2775748608 | 2775748608 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 164.315 | 164.315 | 164.315 | 1 |
| schedules_list | cpu_ms | ms | 3380 | 3380 | 3380 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 5.216 | 5.216 | 5.216 | 1 |
| schedules_list | latency p50 | ms | 3.76 | 3.76 | 3.76 | 1 |
| schedules_list | latency p95 | ms | 4.035 | 4.035 | 4.035 | 1 |
| schedules_list | latency p99 | ms | 4.338 | 4.338 | 4.338 | 1 |
| schedules_list | logical_write_bytes | bytes | 1304026000 | 1304026000 | 1304026000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 263.663 | 263.663 | 263.663 | 1 |
| startup | data_ready max | ms | 4493.793 | 4493.793 | 4493.793 | 1 |
| startup | data_ready p50 | ms | 4442.169 | 4442.169 | 4442.169 | 1 |
| startup | http_ready max | ms | 88.082 | 88.082 | 88.082 | 1 |
| startup | http_ready p50 | ms | 74.773 | 74.773 | 74.773 | 1 |
| whole_run | cgroup_peak | bytes | 398348288 | 398348288 | 398348288 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 300 | 300 | 300 | 1 |
| whole_run | cpu_ms | ms | 326160 | 326160 | 326160 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 252870656 | 252870656 | 252870656 | 1 |
