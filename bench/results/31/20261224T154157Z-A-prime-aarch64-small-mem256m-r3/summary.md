# A-prime (aarch64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:41:57+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15972 | 15972 | 15972 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 165879808 | 165879808 | 165879808 | 1 |
| idle | pss | bytes | 110803968 | 110803968 | 110803968 | 1 |
| idle | rss | bytes | 112480256 | 112480256 | 112480256 | 1 |
| program_by_id | cpu_ms | ms | 80 | 80 | 80 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.413 | 0.413 | 0.413 | 1 |
| program_by_id | latency p50 | ms | 0.3 | 0.3 | 0.3 | 1 |
| program_by_id | latency p95 | ms | 0.337 | 0.337 | 0.337 | 1 |
| program_by_id | latency p99 | ms | 0.354 | 0.354 | 0.354 | 1 |
| program_by_id | logical_write_bytes | bytes | 1385161 | 1385161 | 1385161 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3079.355 | 3079.355 | 3079.355 | 1 |
| programs_all | cpu_ms | ms | 55190 | 55190 | 55190 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 66.489 | 66.489 | 66.489 | 1 |
| programs_all | latency p50 | ms | 52.652 | 52.652 | 52.652 | 1 |
| programs_all | latency p95 | ms | 59.194 | 59.194 | 59.194 | 1 |
| programs_all | latency p99 | ms | 61.962 | 61.962 | 61.962 | 1 |
| programs_all | logical_write_bytes | bytes | 20531743400 | 20531743400 | 20531743400 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.815 | 18.815 | 18.815 | 1 |
| programs_by_service | cpu_ms | ms | 830 | 830 | 830 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.311 | 1.311 | 1.311 | 1 |
| programs_by_service | latency p50 | ms | 1.021 | 1.021 | 1.021 | 1 |
| programs_by_service | latency p95 | ms | 1.136 | 1.136 | 1.136 | 1 |
| programs_by_service | latency p99 | ms | 1.227 | 1.227 | 1.227 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311229675 | 311229675 | 311229675 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 944.385 | 944.385 | 944.385 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.511 | 0.511 | 0.511 | 1 |
| record_by_id | latency p50 | ms | 0.397 | 0.397 | 0.397 | 1 |
| record_by_id | latency p95 | ms | 0.435 | 0.435 | 0.435 | 1 |
| record_by_id | latency p99 | ms | 0.469 | 0.469 | 0.469 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477487 | 1477487 | 1477487 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2358.246 | 2358.246 | 2358.246 | 1 |
| records_list | cpu_ms | ms | 1710 | 1710 | 1710 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.202 | 2.202 | 2.202 | 1 |
| records_list | latency p50 | ms | 1.94 | 1.94 | 1.94 | 1 |
| records_list | latency p95 | ms | 2.094 | 2.094 | 2.094 | 1 |
| records_list | latency p99 | ms | 2.157 | 2.157 | 2.157 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 508.929 | 508.929 | 508.929 | 1 |
| schedule_add | cpu_ms | ms | 2140 | 2140 | 2140 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 11.666 | 11.666 | 11.666 | 1 |
| schedule_add | latency p50 | ms | 4.45 | 4.45 | 4.45 | 1 |
| schedule_add | latency p95 | ms | 8.011 | 8.011 | 8.011 | 1 |
| schedule_add | latency p99 | ms | 8.983 | 8.983 | 8.983 | 1 |
| schedule_add | logical_write_bytes | bytes | 1004693095 | 1004693095 | 1004693095 | 1 |
| schedule_add | physical_write_bytes | bytes | 1005191168 | 1005191168 | 1005191168 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 207 | 207 | 207 | 1 |
| schedule_delete | cpu_ms | ms | 2220 | 2220 | 2220 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.436 | 10.436 | 10.436 | 1 |
| schedule_delete | latency p50 | ms | 4.04 | 4.04 | 4.04 | 1 |
| schedule_delete | latency p95 | ms | 8.109 | 8.109 | 8.109 | 1 |
| schedule_delete | latency p99 | ms | 9.032 | 9.032 | 9.032 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1010845004 | 1010845004 | 1010845004 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1012944896 | 1012944896 | 1012944896 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 220.881 | 220.881 | 220.881 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.495 | 0.495 | 0.495 | 1 |
| schedules_list | latency p50 | ms | 0.348 | 0.348 | 0.348 | 1 |
| schedules_list | latency p95 | ms | 0.387 | 0.387 | 0.387 | 1 |
| schedules_list | latency p99 | ms | 0.41 | 0.41 | 0.41 | 1 |
| schedules_list | logical_write_bytes | bytes | 13331000 | 13331000 | 13331000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2683.497 | 2683.497 | 2683.497 | 1 |
| startup | data_ready max | ms | 1387.076 | 1387.076 | 1387.076 | 1 |
| startup | data_ready p50 | ms | 654.089 | 654.089 | 654.089 | 1 |
| startup | http_ready max | ms | 707.424 | 707.424 | 707.424 | 1 |
| startup | http_ready p50 | ms | 96.243 | 96.243 | 96.243 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 68970 | 68970 | 68970 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 228044800 | 228044800 | 228044800 | 1 |
