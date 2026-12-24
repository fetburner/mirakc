# B-delete (aarch64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:56:04+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2908160 | 2908160 | 2908160 | 1 |
| idle | cgroup_current | bytes | 169447424 | 169447424 | 169447424 | 1 |
| idle | pss | bytes | 114668544 | 114668544 | 114668544 | 1 |
| idle | rss | bytes | 116408320 | 116408320 | 116408320 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.425 | 0.425 | 0.425 | 1 |
| program_by_id | latency p50 | ms | 0.311 | 0.311 | 0.311 | 1 |
| program_by_id | latency p95 | ms | 0.342 | 0.342 | 0.342 | 1 |
| program_by_id | latency p99 | ms | 0.358 | 0.358 | 0.358 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387287 | 1387287 | 1387287 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2985.021 | 2985.021 | 2985.021 | 1 |
| programs_all | cpu_ms | ms | 57190 | 57190 | 57190 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 66.525 | 66.525 | 66.525 | 1 |
| programs_all | latency p50 | ms | 54.236 | 54.236 | 54.236 | 1 |
| programs_all | latency p95 | ms | 60.609 | 60.609 | 60.609 | 1 |
| programs_all | latency p99 | ms | 62.577 | 62.577 | 62.577 | 1 |
| programs_all | logical_write_bytes | bytes | 20531737440 | 20531737440 | 20531737440 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.299 | 18.299 | 18.299 | 1 |
| programs_by_service | cpu_ms | ms | 850 | 850 | 850 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.343 | 1.343 | 1.343 | 1 |
| programs_by_service | latency p50 | ms | 1.051 | 1.051 | 1.051 | 1 |
| programs_by_service | latency p95 | ms | 1.153 | 1.153 | 1.153 | 1 |
| programs_by_service | latency p99 | ms | 1.213 | 1.213 | 1.213 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311126660 | 311126660 | 311126660 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 918.822 | 918.822 | 918.822 | 1 |
| record_by_id | cpu_ms | ms | 250 | 250 | 250 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.412 | 1.412 | 1.412 | 1 |
| record_by_id | latency p50 | ms | 0.436 | 0.436 | 0.436 | 1 |
| record_by_id | latency p95 | ms | 0.558 | 0.558 | 0.558 | 1 |
| record_by_id | latency p99 | ms | 0.594 | 0.594 | 0.594 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477395 | 1477395 | 1477395 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2108.758 | 2108.758 | 2108.758 | 1 |
| records_list | cpu_ms | ms | 1230 | 1230 | 1230 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.621 | 1.621 | 1.621 | 1 |
| records_list | latency p50 | ms | 1.456 | 1.456 | 1.456 | 1 |
| records_list | latency p95 | ms | 1.519 | 1.519 | 1.519 | 1 |
| records_list | latency p99 | ms | 1.562 | 1.562 | 1.562 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 678.766 | 678.766 | 678.766 | 1 |
| schedule_add | cpu_ms | ms | 870 | 870 | 870 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 6.502 | 6.502 | 6.502 | 1 |
| schedule_add | latency p50 | ms | 1.853 | 1.853 | 1.853 | 1 |
| schedule_add | latency p95 | ms | 2.174 | 2.174 | 2.174 | 1 |
| schedule_add | latency p99 | ms | 2.358 | 2.358 | 2.358 | 1 |
| schedule_add | logical_write_bytes | bytes | 76411646 | 76411646 | 76411646 | 1 |
| schedule_add | physical_write_bytes | bytes | 82460672 | 82460672 | 82460672 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 519.835 | 519.835 | 519.835 | 1 |
| schedule_delete | cpu_ms | ms | 800 | 800 | 800 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 3.131 | 3.131 | 3.131 | 1 |
| schedule_delete | latency p50 | ms | 1.649 | 1.649 | 1.649 | 1 |
| schedule_delete | latency p95 | ms | 1.972 | 1.972 | 1.972 | 1 |
| schedule_delete | latency p99 | ms | 2.147 | 2.147 | 2.147 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70586436 | 70586436 | 70586436 | 1 |
| schedule_delete | physical_write_bytes | bytes | 78770176 | 78770176 | 78770176 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 585.155 | 585.155 | 585.155 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.44 | 0.44 | 0.44 | 1 |
| schedules_list | latency p50 | ms | 0.35 | 0.35 | 0.35 | 1 |
| schedules_list | latency p95 | ms | 0.38 | 0.38 | 0.38 | 1 |
| schedules_list | latency p99 | ms | 0.396 | 0.396 | 0.396 | 1 |
| schedules_list | logical_write_bytes | bytes | 14304000 | 14304000 | 14304000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2670.116 | 2670.116 | 2670.116 | 1 |
| startup | data_ready max | ms | 1302.478 | 1302.478 | 1302.478 | 1 |
| startup | data_ready p50 | ms | 706.297 | 706.297 | 706.297 | 1 |
| startup | http_ready max | ms | 442.557 | 442.557 | 442.557 | 1 |
| startup | http_ready p50 | ms | 81.995 | 81.995 | 81.995 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 68060 | 68060 | 68060 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 228560896 | 228560896 | 228560896 | 1 |
