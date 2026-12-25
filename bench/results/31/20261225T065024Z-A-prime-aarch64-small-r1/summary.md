# A-prime (aarch64-small-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T06:50:24+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15379 | 15379 | 15379 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 163123200 | 163123200 | 163123200 | 1 |
| idle | pss | bytes | 108243968 | 108243968 | 108243968 | 1 |
| idle | rss | bytes | 109920256 | 109920256 | 109920256 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.309 | 0.309 | 0.309 | 1 |
| program_by_id | latency p50 | ms | 0.079 | 0.079 | 0.079 | 1 |
| program_by_id | latency p95 | ms | 0.087 | 0.087 | 0.087 | 1 |
| program_by_id | latency p99 | ms | 0.102 | 0.102 | 0.102 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377243 | 1377243 | 1377243 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11750.628 | 11750.628 | 11750.628 | 1 |
| programs_all | cpu_ms | ms | 46510 | 46510 | 46510 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 90.827 | 90.827 | 90.827 | 1 |
| programs_all | latency p50 | ms | 42.099 | 42.099 | 42.099 | 1 |
| programs_all | latency p95 | ms | 56.326 | 56.326 | 56.326 | 1 |
| programs_all | latency p99 | ms | 58.321 | 58.321 | 58.321 | 1 |
| programs_all | logical_write_bytes | bytes | 20531715296 | 20531715296 | 20531715296 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.826 | 21.826 | 21.826 | 1 |
| programs_by_service | cpu_ms | ms | 520 | 520 | 520 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.11 | 1.11 | 1.11 | 1 |
| programs_by_service | latency p50 | ms | 0.564 | 0.564 | 0.564 | 1 |
| programs_by_service | latency p95 | ms | 0.674 | 0.674 | 0.674 | 1 |
| programs_by_service | latency p99 | ms | 0.784 | 0.784 | 0.784 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310734442 | 310734442 | 310734442 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1718.417 | 1718.417 | 1718.417 | 1 |
| record_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.299 | 0.299 | 0.299 | 1 |
| record_by_id | latency p50 | ms | 0.118 | 0.118 | 0.118 | 1 |
| record_by_id | latency p95 | ms | 0.134 | 0.134 | 0.134 | 1 |
| record_by_id | latency p99 | ms | 0.192 | 0.192 | 0.192 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485190 | 1485190 | 1485190 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 7931.103 | 7931.103 | 7931.103 | 1 |
| records_list | cpu_ms | ms | 1170 | 1170 | 1170 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.499 | 2.499 | 2.499 | 1 |
| records_list | latency p50 | ms | 1.227 | 1.227 | 1.227 | 1 |
| records_list | latency p95 | ms | 1.299 | 1.299 | 1.299 | 1 |
| records_list | latency p99 | ms | 1.413 | 1.413 | 1.413 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 807.429 | 807.429 | 807.429 | 1 |
| schedule_add | cpu_ms | ms | 1320 | 1320 | 1320 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 75.798 | 75.798 | 75.798 | 1 |
| schedule_add | latency p50 | ms | 2.267 | 2.267 | 2.267 | 1 |
| schedule_add | latency p95 | ms | 7.187 | 7.187 | 7.187 | 1 |
| schedule_add | latency p99 | ms | 7.988 | 7.988 | 7.988 | 1 |
| schedule_add | logical_write_bytes | bytes | 1015908165 | 1015908165 | 1015908165 | 1 |
| schedule_add | physical_write_bytes | bytes | 1016377344 | 1016377344 | 1016377344 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 320.226 | 320.226 | 320.226 | 1 |
| schedule_delete | cpu_ms | ms | 1280 | 1280 | 1280 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 11.804 | 11.804 | 11.804 | 1 |
| schedule_delete | latency p50 | ms | 2.199 | 2.199 | 2.199 | 1 |
| schedule_delete | latency p95 | ms | 7.31 | 7.31 | 7.31 | 1 |
| schedule_delete | latency p99 | ms | 8.186 | 8.186 | 8.186 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1022436278 | 1022436278 | 1022436278 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1024528384 | 1024528384 | 1024528384 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 354.214 | 354.214 | 354.214 | 1 |
| schedules_list | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.35 | 0.35 | 0.35 | 1 |
| schedules_list | latency p50 | ms | 0.099 | 0.099 | 0.099 | 1 |
| schedules_list | latency p95 | ms | 0.109 | 0.109 | 0.109 | 1 |
| schedules_list | latency p99 | ms | 0.123 | 0.123 | 0.123 | 1 |
| schedules_list | logical_write_bytes | bytes | 12809000 | 12809000 | 12809000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9476.901 | 9476.901 | 9476.901 | 1 |
| startup | data_ready max | ms | 779.056 | 779.056 | 779.056 | 1 |
| startup | data_ready p50 | ms | 408.697 | 408.697 | 408.697 | 1 |
| startup | http_ready max | ms | 276.072 | 276.072 | 276.072 | 1 |
| startup | http_ready p50 | ms | 58.482 | 58.482 | 58.482 | 1 |
| whole_run | cgroup_peak | bytes | 263045120 | 263045120 | 263045120 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 150 | 150 | 150 | 1 |
| whole_run | cpu_ms | ms | 56280 | 56280 | 56280 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 204636160 | 204636160 | 204636160 | 1 |
