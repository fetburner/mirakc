# A-prime (x86_64-small-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T13:58:43+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 13944 | 13944 | 13944 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 172707840 | 172707840 | 172707840 | 1 |
| idle | pss | bytes | 116886528 | 116886528 | 116886528 | 1 |
| idle | rss | bytes | 119205888 | 119205888 | 119205888 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.32 | 0.32 | 0.32 | 1 |
| program_by_id | latency p50 | ms | 0.247 | 0.247 | 0.247 | 1 |
| program_by_id | latency p95 | ms | 0.279 | 0.279 | 0.279 | 1 |
| program_by_id | latency p99 | ms | 0.287 | 0.287 | 0.287 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3685.253 | 3685.253 | 3685.253 | 1 |
| programs_all | cpu_ms | ms | 66220 | 66220 | 66220 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 83.812 | 83.812 | 83.812 | 1 |
| programs_all | latency p50 | ms | 62.735 | 62.735 | 62.735 | 1 |
| programs_all | latency p95 | ms | 76.506 | 76.506 | 76.506 | 1 |
| programs_all | latency p99 | ms | 79.403 | 79.403 | 79.403 | 1 |
| programs_all | logical_write_bytes | bytes | 20531849960 | 20531849960 | 20531849960 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.13 | 15.13 | 15.13 | 1 |
| programs_by_service | cpu_ms | ms | 820 | 820 | 820 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.521 | 1.521 | 1.521 | 1 |
| programs_by_service | latency p50 | ms | 1.01 | 1.01 | 1.01 | 1 |
| programs_by_service | latency p95 | ms | 1.147 | 1.147 | 1.147 | 1 |
| programs_by_service | latency p99 | ms | 1.185 | 1.185 | 1.185 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890571 | 310890571 | 310890571 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 968.141 | 968.141 | 968.141 | 1 |
| record_by_id | cpu_ms | ms | 200 | 200 | 200 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.463 | 0.463 | 0.463 | 1 |
| record_by_id | latency p50 | ms | 0.357 | 0.357 | 0.357 | 1 |
| record_by_id | latency p95 | ms | 0.402 | 0.402 | 0.402 | 1 |
| record_by_id | latency p99 | ms | 0.419 | 0.419 | 0.419 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2641.063 | 2641.063 | 2641.063 | 1 |
| records_list | cpu_ms | ms | 2390 | 2390 | 2390 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 3.498 | 3.498 | 3.498 | 1 |
| records_list | latency p50 | ms | 2.547 | 2.547 | 2.547 | 1 |
| records_list | latency p95 | ms | 2.632 | 2.632 | 2.632 | 1 |
| records_list | latency p99 | ms | 2.743 | 2.743 | 2.743 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 387.932 | 387.932 | 387.932 | 1 |
| schedule_add | cpu_ms | ms | 1920 | 1920 | 1920 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.915 | 5.915 | 5.915 | 1 |
| schedule_add | latency p50 | ms | 2.74 | 2.74 | 2.74 | 1 |
| schedule_add | latency p95 | ms | 4.331 | 4.331 | 4.331 | 1 |
| schedule_add | latency p99 | ms | 4.843 | 4.843 | 4.843 | 1 |
| schedule_add | logical_write_bytes | bytes | 994689980 | 994689980 | 994689980 | 1 |
| schedule_add | physical_write_bytes | bytes | 995209216 | 995209216 | 995209216 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 356.498 | 356.498 | 356.498 | 1 |
| schedule_delete | cpu_ms | ms | 1860 | 1860 | 1860 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 6.547 | 6.547 | 6.547 | 1 |
| schedule_delete | latency p50 | ms | 2.68 | 2.68 | 2.68 | 1 |
| schedule_delete | latency p95 | ms | 3.931 | 3.931 | 3.931 | 1 |
| schedule_delete | latency p99 | ms | 4.486 | 4.486 | 4.486 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1000950806 | 1000950806 | 1000950806 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1003048960 | 1003048960 | 1003048960 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 396.248 | 396.248 | 396.248 | 1 |
| schedules_list | cpu_ms | ms | 130 | 130 | 130 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.413 | 0.413 | 0.413 | 1 |
| schedules_list | latency p50 | ms | 0.287 | 0.287 | 0.287 | 1 |
| schedules_list | latency p95 | ms | 0.323 | 0.323 | 0.323 | 1 |
| schedules_list | latency p99 | ms | 0.346 | 0.346 | 0.346 | 1 |
| schedules_list | logical_write_bytes | bytes | 11328000 | 11328000 | 11328000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3209.751 | 3209.751 | 3209.751 | 1 |
| startup | data_ready max | ms | 699.063 | 699.063 | 699.063 | 1 |
| startup | data_ready p50 | ms | 686.89 | 686.89 | 686.89 | 1 |
| startup | http_ready max | ms | 66.569 | 66.569 | 66.569 | 1 |
| startup | http_ready p50 | ms | 63.661 | 63.661 | 63.661 | 1 |
| whole_run | cgroup_peak | bytes | 296722432 | 296722432 | 296722432 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 81700 | 81700 | 81700 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 238047232 | 238047232 | 238047232 | 1 |
