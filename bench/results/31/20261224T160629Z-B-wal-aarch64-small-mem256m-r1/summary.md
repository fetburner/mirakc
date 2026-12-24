# B-wal (aarch64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T16:06:29+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2957312 | 2957312 | 2957312 | 1 |
| idle | cgroup_current | bytes | 171638784 | 171638784 | 171638784 | 1 |
| idle | pss | bytes | 116322304 | 116322304 | 116322304 | 1 |
| idle | rss | bytes | 118046720 | 118046720 | 118046720 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.414 | 0.414 | 0.414 | 1 |
| program_by_id | latency p50 | ms | 0.314 | 0.314 | 0.314 | 1 |
| program_by_id | latency p95 | ms | 0.353 | 0.353 | 0.353 | 1 |
| program_by_id | latency p99 | ms | 0.373 | 0.373 | 0.373 | 1 |
| program_by_id | logical_write_bytes | bytes | 1386239 | 1386239 | 1386239 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2943.1 | 2943.1 | 2943.1 | 1 |
| programs_all | cpu_ms | ms | 55920 | 55920 | 55920 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 63.459 | 63.459 | 63.459 | 1 |
| programs_all | latency p50 | ms | 53.393 | 53.393 | 53.393 | 1 |
| programs_all | latency p95 | ms | 58.779 | 58.779 | 58.779 | 1 |
| programs_all | latency p99 | ms | 60.376 | 60.376 | 60.376 | 1 |
| programs_all | logical_write_bytes | bytes | 20531736168 | 20531736168 | 20531736168 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.651 | 18.651 | 18.651 | 1 |
| programs_by_service | cpu_ms | ms | 930 | 930 | 930 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.439 | 1.439 | 1.439 | 1 |
| programs_by_service | latency p50 | ms | 1.142 | 1.142 | 1.142 | 1 |
| programs_by_service | latency p95 | ms | 1.288 | 1.288 | 1.288 | 1 |
| programs_by_service | latency p99 | ms | 1.349 | 1.349 | 1.349 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311200793 | 311200793 | 311200793 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 863.326 | 863.326 | 863.326 | 1 |
| record_by_id | cpu_ms | ms | 200 | 200 | 200 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.538 | 0.538 | 0.538 | 1 |
| record_by_id | latency p50 | ms | 0.362 | 0.362 | 0.362 | 1 |
| record_by_id | latency p95 | ms | 0.45 | 0.45 | 0.45 | 1 |
| record_by_id | latency p99 | ms | 0.481 | 0.481 | 0.481 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477493 | 1477493 | 1477493 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2551.16 | 2551.16 | 2551.16 | 1 |
| records_list | cpu_ms | ms | 1130 | 1130 | 1130 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2 | 2 | 2 | 1 |
| records_list | latency p50 | ms | 1.305 | 1.305 | 1.305 | 1 |
| records_list | latency p95 | ms | 1.412 | 1.412 | 1.412 | 1 |
| records_list | latency p99 | ms | 1.457 | 1.457 | 1.457 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 742.215 | 742.215 | 742.215 | 1 |
| schedule_add | cpu_ms | ms | 520 | 520 | 520 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 3.557 | 3.557 | 3.557 | 1 |
| schedule_add | latency p50 | ms | 0.907 | 0.907 | 0.907 | 1 |
| schedule_add | latency p95 | ms | 1.114 | 1.114 | 1.114 | 1 |
| schedule_add | latency p99 | ms | 1.465 | 1.465 | 1.465 | 1 |
| schedule_add | logical_write_bytes | bytes | 46775234 | 46775234 | 46775234 | 1 |
| schedule_add | physical_write_bytes | bytes | 49319936 | 49319936 | 49319936 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1031.125 | 1031.125 | 1031.125 | 1 |
| schedule_delete | cpu_ms | ms | 470 | 470 | 470 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 7.246 | 7.246 | 7.246 | 1 |
| schedule_delete | latency p50 | ms | 0.79 | 0.79 | 0.79 | 1 |
| schedule_delete | latency p95 | ms | 0.967 | 0.967 | 0.967 | 1 |
| schedule_delete | latency p99 | ms | 1.415 | 1.415 | 1.415 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39844188 | 39844188 | 39844188 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44163072 | 44163072 | 44163072 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1189.315 | 1189.315 | 1189.315 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.46 | 0.46 | 0.46 | 1 |
| schedules_list | latency p50 | ms | 0.351 | 0.351 | 0.351 | 1 |
| schedules_list | latency p95 | ms | 0.38 | 0.38 | 0.38 | 1 |
| schedules_list | latency p99 | ms | 0.392 | 0.392 | 0.392 | 1 |
| schedules_list | logical_write_bytes | bytes | 11379000 | 11379000 | 11379000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2678.417 | 2678.417 | 2678.417 | 1 |
| startup | data_ready max | ms | 485.54 | 485.54 | 485.54 | 1 |
| startup | data_ready p50 | ms | 477.16 | 477.16 | 477.16 | 1 |
| startup | http_ready max | ms | 67.165 | 67.165 | 67.165 | 1 |
| startup | http_ready p50 | ms | 59.493 | 59.493 | 59.493 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 65950 | 65950 | 65950 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 219123712 | 219123712 | 219123712 | 1 |
