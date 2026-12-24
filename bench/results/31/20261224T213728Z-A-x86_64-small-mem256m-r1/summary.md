# A (x86_64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T21:37:28+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17633 | 17633 | 17633 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 169074688 | 169074688 | 169074688 | 1 |
| idle | pss | bytes | 113448960 | 113448960 | 113448960 | 1 |
| idle | rss | bytes | 115871744 | 115871744 | 115871744 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.21 | 0.21 | 0.21 | 1 |
| program_by_id | latency p50 | ms | 0.121 | 0.121 | 0.121 | 1 |
| program_by_id | latency p95 | ms | 0.145 | 0.145 | 0.145 | 1 |
| program_by_id | latency p99 | ms | 0.163 | 0.163 | 0.163 | 1 |
| program_by_id | logical_write_bytes | bytes | 1383568 | 1383568 | 1383568 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 7616.306 | 7616.306 | 7616.306 | 1 |
| programs_all | cpu_ms | ms | 58170 | 58170 | 58170 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 85.48 | 85.48 | 85.48 | 1 |
| programs_all | latency p50 | ms | 52.485 | 52.485 | 52.485 | 1 |
| programs_all | latency p95 | ms | 69.369 | 69.369 | 69.369 | 1 |
| programs_all | latency p99 | ms | 73.194 | 73.194 | 73.194 | 1 |
| programs_all | logical_write_bytes | bytes | 20531733816 | 20531733816 | 20531733816 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.638 | 17.638 | 17.638 | 1 |
| programs_by_service | cpu_ms | ms | 560 | 560 | 560 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.08 | 1.08 | 1.08 | 1 |
| programs_by_service | latency p50 | ms | 0.656 | 0.656 | 0.656 | 1 |
| programs_by_service | latency p95 | ms | 0.769 | 0.769 | 0.769 | 1 |
| programs_by_service | latency p99 | ms | 0.811 | 0.811 | 0.811 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310808280 | 310808280 | 310808280 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1481.018 | 1481.018 | 1481.018 | 1 |
| record_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.343 | 0.343 | 0.343 | 1 |
| record_by_id | latency p50 | ms | 0.197 | 0.197 | 0.197 | 1 |
| record_by_id | latency p95 | ms | 0.281 | 0.281 | 0.281 | 1 |
| record_by_id | latency p99 | ms | 0.307 | 0.307 | 0.307 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483351 | 1483351 | 1483351 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4536.533 | 4536.533 | 4536.533 | 1 |
| records_list | cpu_ms | ms | 4840 | 4840 | 4840 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 7.346 | 7.346 | 7.346 | 1 |
| records_list | latency p50 | ms | 4.654 | 4.654 | 4.654 | 1 |
| records_list | latency p95 | ms | 5.533 | 5.533 | 5.533 | 1 |
| records_list | latency p99 | ms | 6.296 | 6.296 | 6.296 | 1 |
| records_list | logical_write_bytes | bytes | 129038960 | 129038960 | 129038960 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 209.92 | 209.92 | 209.92 | 1 |
| schedule_add | cpu_ms | ms | 1690 | 1690 | 1690 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 14.956 | 14.956 | 14.956 | 1 |
| schedule_add | latency p50 | ms | 5.485 | 5.485 | 5.485 | 1 |
| schedule_add | latency p95 | ms | 9.313 | 9.313 | 9.313 | 1 |
| schedule_add | latency p99 | ms | 11.26 | 11.26 | 11.26 | 1 |
| schedule_add | logical_write_bytes | bytes | 1014942391 | 1014942391 | 1014942391 | 1 |
| schedule_add | physical_write_bytes | bytes | 1015365632 | 1015365632 | 1015365632 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 176.568 | 176.568 | 176.568 | 1 |
| schedule_delete | cpu_ms | ms | 1300 | 1300 | 1300 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 67.91 | 67.91 | 67.91 | 1 |
| schedule_delete | latency p50 | ms | 4.734 | 4.734 | 4.734 | 1 |
| schedule_delete | latency p95 | ms | 8.807 | 8.807 | 8.807 | 1 |
| schedule_delete | latency p99 | ms | 10.288 | 10.288 | 10.288 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1021673492 | 1021673492 | 1021673492 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1023725568 | 1023725568 | 1023725568 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 204.229 | 204.229 | 204.229 | 1 |
| schedules_list | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.352 | 0.352 | 0.352 | 1 |
| schedules_list | latency p50 | ms | 0.147 | 0.147 | 0.147 | 1 |
| schedules_list | latency p95 | ms | 0.215 | 0.215 | 0.215 | 1 |
| schedules_list | latency p99 | ms | 0.237 | 0.237 | 0.237 | 1 |
| schedules_list | logical_write_bytes | bytes | 15056000 | 15056000 | 15056000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 5809.934 | 5809.934 | 5809.934 | 1 |
| startup | data_ready max | ms | 544.857 | 544.857 | 544.857 | 1 |
| startup | data_ready p50 | ms | 488.923 | 488.923 | 488.923 | 1 |
| startup | http_ready max | ms | 61.69 | 61.69 | 61.69 | 1 |
| startup | http_ready p50 | ms | 50.433 | 50.433 | 50.433 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 73300 | 73300 | 73300 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 234655744 | 234655744 | 234655744 | 1 |
