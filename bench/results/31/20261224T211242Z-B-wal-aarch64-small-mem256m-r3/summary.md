# B-wal (aarch64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:12:42+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2953216 | 2953216 | 2953216 | 1 |
| idle | cgroup_current | bytes | 172204032 | 172204032 | 172204032 | 1 |
| idle | pss | bytes | 117588992 | 117588992 | 117588992 | 1 |
| idle | rss | bytes | 119324672 | 119324672 | 119324672 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.503 | 0.503 | 0.503 | 1 |
| program_by_id | latency p50 | ms | 0.306 | 0.306 | 0.306 | 1 |
| program_by_id | latency p95 | ms | 0.336 | 0.336 | 0.336 | 1 |
| program_by_id | latency p99 | ms | 0.353 | 0.353 | 0.353 | 1 |
| program_by_id | logical_write_bytes | bytes | 1384457 | 1384457 | 1384457 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3041.919 | 3041.919 | 3041.919 | 1 |
| programs_all | cpu_ms | ms | 57500 | 57500 | 57500 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 66.76 | 66.76 | 66.76 | 1 |
| programs_all | latency p50 | ms | 55.371 | 55.371 | 55.371 | 1 |
| programs_all | latency p95 | ms | 60.822 | 60.822 | 60.822 | 1 |
| programs_all | latency p99 | ms | 63.501 | 63.501 | 63.501 | 1 |
| programs_all | logical_write_bytes | bytes | 20531758872 | 20531758872 | 20531758872 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.016 | 18.016 | 18.016 | 1 |
| programs_by_service | cpu_ms | ms | 910 | 910 | 910 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.363 | 1.363 | 1.363 | 1 |
| programs_by_service | latency p50 | ms | 1.119 | 1.119 | 1.119 | 1 |
| programs_by_service | latency p95 | ms | 1.246 | 1.246 | 1.246 | 1 |
| programs_by_service | latency p99 | ms | 1.303 | 1.303 | 1.303 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310998809 | 310998809 | 310998809 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 871.748 | 871.748 | 871.748 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.63 | 0.63 | 0.63 | 1 |
| record_by_id | latency p50 | ms | 0.402 | 0.402 | 0.402 | 1 |
| record_by_id | latency p95 | ms | 0.514 | 0.514 | 0.514 | 1 |
| record_by_id | latency p99 | ms | 0.539 | 0.539 | 0.539 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482923 | 1482923 | 1482923 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2260.158 | 2260.158 | 2260.158 | 1 |
| records_list | cpu_ms | ms | 1250 | 1250 | 1250 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.832 | 1.832 | 1.832 | 1 |
| records_list | latency p50 | ms | 1.49 | 1.49 | 1.49 | 1 |
| records_list | latency p95 | ms | 1.537 | 1.537 | 1.537 | 1 |
| records_list | latency p99 | ms | 1.57 | 1.57 | 1.57 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 662.186 | 662.186 | 662.186 | 1 |
| schedule_add | cpu_ms | ms | 590 | 590 | 590 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.884 | 5.884 | 5.884 | 1 |
| schedule_add | latency p50 | ms | 1.01 | 1.01 | 1.01 | 1 |
| schedule_add | latency p95 | ms | 1.213 | 1.213 | 1.213 | 1 |
| schedule_add | latency p99 | ms | 1.483 | 1.483 | 1.483 | 1 |
| schedule_add | logical_write_bytes | bytes | 46850467 | 46850467 | 46850467 | 1 |
| schedule_add | physical_write_bytes | bytes | 49389568 | 49389568 | 49389568 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 913.76 | 913.76 | 913.76 | 1 |
| schedule_delete | cpu_ms | ms | 520 | 520 | 520 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.229 | 5.229 | 5.229 | 1 |
| schedule_delete | latency p50 | ms | 0.848 | 0.848 | 0.848 | 1 |
| schedule_delete | latency p95 | ms | 1.041 | 1.041 | 1.041 | 1 |
| schedule_delete | latency p99 | ms | 1.595 | 1.595 | 1.595 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39839244 | 39839244 | 39839244 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44150784 | 44150784 | 44150784 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1102.482 | 1102.482 | 1102.482 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.551 | 0.551 | 0.551 | 1 |
| schedules_list | latency p50 | ms | 0.355 | 0.355 | 0.355 | 1 |
| schedules_list | latency p95 | ms | 0.393 | 0.393 | 0.393 | 1 |
| schedules_list | latency p99 | ms | 0.408 | 0.408 | 0.408 | 1 |
| schedules_list | logical_write_bytes | bytes | 14307000 | 14307000 | 14307000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2640.556 | 2640.556 | 2640.556 | 1 |
| startup | data_ready max | ms | 1283.705 | 1283.705 | 1283.705 | 1 |
| startup | data_ready p50 | ms | 922.572 | 922.572 | 922.572 | 1 |
| startup | http_ready max | ms | 458.425 | 458.425 | 458.425 | 1 |
| startup | http_ready p50 | ms | 98.159 | 98.159 | 98.159 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 67880 | 67880 | 67880 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 225501184 | 225501184 | 225501184 | 1 |
