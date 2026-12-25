# B-wal (aarch64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:36:16+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2932736 | 2932736 | 2932736 | 1 |
| idle | cgroup_current | bytes | 165793792 | 165793792 | 165793792 | 1 |
| idle | pss | bytes | 110724096 | 110724096 | 110724096 | 1 |
| idle | rss | bytes | 112463872 | 112463872 | 112463872 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.404 | 0.404 | 0.404 | 1 |
| program_by_id | latency p50 | ms | 0.304 | 0.304 | 0.304 | 1 |
| program_by_id | latency p95 | ms | 0.337 | 0.337 | 0.337 | 1 |
| program_by_id | latency p99 | ms | 0.352 | 0.352 | 0.352 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373218 | 1373218 | 1373218 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3056.601 | 3056.601 | 3056.601 | 1 |
| programs_all | cpu_ms | ms | 55950 | 55950 | 55950 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 61.293 | 61.293 | 61.293 | 1 |
| programs_all | latency p50 | ms | 53.832 | 53.832 | 53.832 | 1 |
| programs_all | latency p95 | ms | 57.947 | 57.947 | 57.947 | 1 |
| programs_all | latency p99 | ms | 59.625 | 59.625 | 59.625 | 1 |
| programs_all | logical_write_bytes | bytes | 20531740768 | 20531740768 | 20531740768 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.553 | 18.553 | 18.553 | 1 |
| programs_by_service | cpu_ms | ms | 920 | 920 | 920 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.362 | 1.362 | 1.362 | 1 |
| programs_by_service | latency p50 | ms | 1.111 | 1.111 | 1.111 | 1 |
| programs_by_service | latency p95 | ms | 1.247 | 1.247 | 1.247 | 1 |
| programs_by_service | latency p99 | ms | 1.299 | 1.299 | 1.299 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310922568 | 310922568 | 310922568 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 881.812 | 881.812 | 881.812 | 1 |
| record_by_id | cpu_ms | ms | 200 | 200 | 200 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.567 | 0.567 | 0.567 | 1 |
| record_by_id | latency p50 | ms | 0.379 | 0.379 | 0.379 | 1 |
| record_by_id | latency p95 | ms | 0.49 | 0.49 | 0.49 | 1 |
| record_by_id | latency p99 | ms | 0.516 | 0.516 | 0.516 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484578 | 1484578 | 1484578 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2412.938 | 2412.938 | 2412.938 | 1 |
| records_list | cpu_ms | ms | 1170 | 1170 | 1170 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.212 | 2.212 | 2.212 | 1 |
| records_list | latency p50 | ms | 1.341 | 1.341 | 1.341 | 1 |
| records_list | latency p95 | ms | 1.481 | 1.481 | 1.481 | 1 |
| records_list | latency p99 | ms | 1.503 | 1.503 | 1.503 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 719.847 | 719.847 | 719.847 | 1 |
| schedule_add | cpu_ms | ms | 510 | 510 | 510 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 4.077 | 4.077 | 4.077 | 1 |
| schedule_add | latency p50 | ms | 0.891 | 0.891 | 0.891 | 1 |
| schedule_add | latency p95 | ms | 1.086 | 1.086 | 1.086 | 1 |
| schedule_add | latency p99 | ms | 2.098 | 2.098 | 2.098 | 1 |
| schedule_add | logical_write_bytes | bytes | 46750332 | 46750332 | 46750332 | 1 |
| schedule_add | physical_write_bytes | bytes | 49319936 | 49319936 | 49319936 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1052.921 | 1052.921 | 1052.921 | 1 |
| schedule_delete | cpu_ms | ms | 460 | 460 | 460 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 3.575 | 3.575 | 3.575 | 1 |
| schedule_delete | latency p50 | ms | 0.796 | 0.796 | 0.796 | 1 |
| schedule_delete | latency p95 | ms | 0.995 | 0.995 | 0.995 | 1 |
| schedule_delete | latency p99 | ms | 1.488 | 1.488 | 1.488 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39597148 | 39597148 | 39597148 | 1 |
| schedule_delete | physical_write_bytes | bytes | 43917312 | 43917312 | 43917312 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1181.803 | 1181.803 | 1181.803 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.448 | 0.448 | 0.448 | 1 |
| schedules_list | latency p50 | ms | 0.345 | 0.345 | 0.345 | 1 |
| schedules_list | latency p95 | ms | 0.377 | 0.377 | 0.377 | 1 |
| schedules_list | latency p99 | ms | 0.395 | 0.395 | 0.395 | 1 |
| schedules_list | logical_write_bytes | bytes | 11251000 | 11251000 | 11251000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2722.824 | 2722.824 | 2722.824 | 1 |
| startup | data_ready max | ms | 474.932 | 474.932 | 474.932 | 1 |
| startup | data_ready p50 | ms | 469.923 | 469.923 | 469.923 | 1 |
| startup | http_ready max | ms | 65.538 | 65.538 | 65.538 | 1 |
| startup | http_ready p50 | ms | 54.402 | 54.402 | 54.402 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 65850 | 65850 | 65850 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 222584832 | 222584832 | 222584832 | 1 |
