# A-prime (aarch64-small-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:01:35+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 24858022 | 24858022 | 24858022 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16835 | 16835 | 16835 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 169316352 | 169316352 | 169316352 | 1 |
| idle | pss | bytes | 113658880 | 113658880 | 113658880 | 1 |
| idle | rss | bytes | 115335168 | 115335168 | 115335168 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.37 | 0.37 | 0.37 | 1 |
| program_by_id | latency p50 | ms | 0.303 | 0.303 | 0.303 | 1 |
| program_by_id | latency p95 | ms | 0.332 | 0.332 | 0.332 | 1 |
| program_by_id | latency p99 | ms | 0.342 | 0.342 | 0.342 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393834 | 1393834 | 1393834 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3043.361 | 3043.361 | 3043.361 | 1 |
| programs_all | cpu_ms | ms | 51030 | 51030 | 51030 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 67.056 | 67.056 | 67.056 | 1 |
| programs_all | latency p50 | ms | 48.523 | 48.523 | 48.523 | 1 |
| programs_all | latency p95 | ms | 53.719 | 53.719 | 53.719 | 1 |
| programs_all | latency p99 | ms | 56.391 | 56.391 | 56.391 | 1 |
| programs_all | logical_write_bytes | bytes | 18313587448 | 18313587448 | 18313587448 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 20.473 | 20.473 | 20.473 | 1 |
| programs_by_service | cpu_ms | ms | 860 | 860 | 860 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.356 | 1.356 | 1.356 | 1 |
| programs_by_service | latency p50 | ms | 1.072 | 1.072 | 1.072 | 1 |
| programs_by_service | latency p95 | ms | 1.211 | 1.211 | 1.211 | 1 |
| programs_by_service | latency p99 | ms | 1.266 | 1.266 | 1.266 | 1 |
| programs_by_service | logical_write_bytes | bytes | 277582543 | 277582543 | 277582543 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 900.458 | 900.458 | 900.458 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.59 | 0.59 | 0.59 | 1 |
| record_by_id | latency p50 | ms | 0.4 | 0.4 | 0.4 | 1 |
| record_by_id | latency p95 | ms | 0.434 | 0.434 | 0.434 | 1 |
| record_by_id | latency p99 | ms | 0.466 | 0.466 | 0.466 | 1 |
| record_by_id | logical_write_bytes | bytes | 1476386 | 1476386 | 1476386 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2340.668 | 2340.668 | 2340.668 | 1 |
| records_list | cpu_ms | ms | 1750 | 1750 | 1750 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.238 | 2.238 | 2.238 | 1 |
| records_list | latency p50 | ms | 1.989 | 1.989 | 1.989 | 1 |
| records_list | latency p95 | ms | 2.067 | 2.067 | 2.067 | 1 |
| records_list | latency p99 | ms | 2.111 | 2.111 | 2.111 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 502.236 | 502.236 | 502.236 | 1 |
| schedule_add | cpu_ms | ms | 2220 | 2220 | 2220 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.174 | 9.174 | 9.174 | 1 |
| schedule_add | latency p50 | ms | 4.131 | 4.131 | 4.131 | 1 |
| schedule_add | latency p95 | ms | 8.034 | 8.034 | 8.034 | 1 |
| schedule_add | latency p99 | ms | 8.913 | 8.913 | 8.913 | 1 |
| schedule_add | logical_write_bytes | bytes | 1003207966 | 1003207966 | 1003207966 | 1 |
| schedule_add | physical_write_bytes | bytes | 1003732992 | 1003732992 | 1003732992 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 203.485 | 203.485 | 203.485 | 1 |
| schedule_delete | cpu_ms | ms | 2270 | 2270 | 2270 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.115 | 10.115 | 10.115 | 1 |
| schedule_delete | latency p50 | ms | 4.019 | 4.019 | 4.019 | 1 |
| schedule_delete | latency p95 | ms | 7.993 | 7.993 | 7.993 | 1 |
| schedule_delete | latency p99 | ms | 8.746 | 8.746 | 8.746 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1010036287 | 1010036287 | 1010036287 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1012146176 | 1012146176 | 1012146176 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 219.678 | 219.678 | 219.678 | 1 |
| schedules_list | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.532 | 0.532 | 0.532 | 1 |
| schedules_list | latency p50 | ms | 0.37 | 0.37 | 0.37 | 1 |
| schedules_list | latency p95 | ms | 0.401 | 0.401 | 0.401 | 1 |
| schedules_list | latency p99 | ms | 0.421 | 0.421 | 0.421 | 1 |
| schedules_list | logical_write_bytes | bytes | 14196000 | 14196000 | 14196000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2527.051 | 2527.051 | 2527.051 | 1 |
| startup | data_ready max | ms | 719.869 | 719.869 | 719.869 | 1 |
| startup | data_ready p50 | ms | 596.199 | 596.199 | 596.199 | 1 |
| startup | http_ready max | ms | 125.772 | 125.772 | 125.772 | 1 |
| startup | http_ready p50 | ms | 63.305 | 63.305 | 63.305 | 1 |
| whole_run | cgroup_peak | bytes | 255836160 | 255836160 | 255836160 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 290 | 290 | 290 | 1 |
| whole_run | cpu_ms | ms | 64660 | 64660 | 64660 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 197025792 | 197025792 | 197025792 | 1 |
