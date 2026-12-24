# B-wal (aarch64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:49:40+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2985984 | 2985984 | 2985984 | 1 |
| idle | cgroup_current | bytes | 176357376 | 176357376 | 176357376 | 1 |
| idle | pss | bytes | 121199616 | 121199616 | 121199616 | 1 |
| idle | rss | bytes | 122941440 | 122941440 | 122941440 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.371 | 0.371 | 0.371 | 1 |
| program_by_id | latency p50 | ms | 0.276 | 0.276 | 0.276 | 1 |
| program_by_id | latency p95 | ms | 0.304 | 0.304 | 0.304 | 1 |
| program_by_id | latency p99 | ms | 0.322 | 0.322 | 0.322 | 1 |
| program_by_id | logical_write_bytes | bytes | 1385868 | 1385868 | 1385868 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3346.702 | 3346.702 | 3346.702 | 1 |
| programs_all | cpu_ms | ms | 54410 | 54410 | 54410 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 66.487 | 66.487 | 66.487 | 1 |
| programs_all | latency p50 | ms | 51.262 | 51.262 | 51.262 | 1 |
| programs_all | latency p95 | ms | 60.53 | 60.53 | 60.53 | 1 |
| programs_all | latency p99 | ms | 63.397 | 63.397 | 63.397 | 1 |
| programs_all | logical_write_bytes | bytes | 20531730488 | 20531730488 | 20531730488 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.18 | 19.18 | 19.18 | 1 |
| programs_by_service | cpu_ms | ms | 960 | 960 | 960 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.596 | 1.596 | 1.596 | 1 |
| programs_by_service | latency p50 | ms | 1.045 | 1.045 | 1.045 | 1 |
| programs_by_service | latency p95 | ms | 1.413 | 1.413 | 1.413 | 1 |
| programs_by_service | latency p99 | ms | 1.447 | 1.447 | 1.447 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311216824 | 311216824 | 311216824 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 847.982 | 847.982 | 847.982 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.517 | 0.517 | 0.517 | 1 |
| record_by_id | latency p50 | ms | 0.383 | 0.383 | 0.383 | 1 |
| record_by_id | latency p95 | ms | 0.489 | 0.489 | 0.489 | 1 |
| record_by_id | latency p99 | ms | 0.506 | 0.506 | 0.506 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477959 | 1477959 | 1477959 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2345.781 | 2345.781 | 2345.781 | 1 |
| records_list | cpu_ms | ms | 1280 | 1280 | 1280 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.662 | 1.662 | 1.662 | 1 |
| records_list | latency p50 | ms | 1.478 | 1.478 | 1.478 | 1 |
| records_list | latency p95 | ms | 1.535 | 1.535 | 1.535 | 1 |
| records_list | latency p99 | ms | 1.574 | 1.574 | 1.574 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 668.09 | 668.09 | 668.09 | 1 |
| schedule_add | cpu_ms | ms | 520 | 520 | 520 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 4.027 | 4.027 | 4.027 | 1 |
| schedule_add | latency p50 | ms | 0.886 | 0.886 | 0.886 | 1 |
| schedule_add | latency p95 | ms | 1.053 | 1.053 | 1.053 | 1 |
| schedule_add | latency p99 | ms | 1.694 | 1.694 | 1.694 | 1 |
| schedule_add | logical_write_bytes | bytes | 46976125 | 46976125 | 46976125 | 1 |
| schedule_add | physical_write_bytes | bytes | 49487872 | 49487872 | 49487872 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1057.117 | 1057.117 | 1057.117 | 1 |
| schedule_delete | cpu_ms | ms | 450 | 450 | 450 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 3.307 | 3.307 | 3.307 | 1 |
| schedule_delete | latency p50 | ms | 0.759 | 0.759 | 0.759 | 1 |
| schedule_delete | latency p95 | ms | 0.924 | 0.924 | 0.924 | 1 |
| schedule_delete | latency p99 | ms | 1.094 | 1.094 | 1.094 | 1 |
| schedule_delete | logical_write_bytes | bytes | 40111652 | 40111652 | 40111652 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44429312 | 44429312 | 44429312 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1250.411 | 1250.411 | 1250.411 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.437 | 0.437 | 0.437 | 1 |
| schedules_list | latency p50 | ms | 0.337 | 0.337 | 0.337 | 1 |
| schedules_list | latency p95 | ms | 0.367 | 0.367 | 0.367 | 1 |
| schedules_list | latency p99 | ms | 0.382 | 0.382 | 0.382 | 1 |
| schedules_list | logical_write_bytes | bytes | 12765000 | 12765000 | 12765000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2774.971 | 2774.971 | 2774.971 | 1 |
| startup | data_ready max | ms | 471.953 | 471.953 | 471.953 | 1 |
| startup | data_ready p50 | ms | 465.111 | 465.111 | 465.111 | 1 |
| startup | http_ready max | ms | 59.071 | 59.071 | 59.071 | 1 |
| startup | http_ready p50 | ms | 52.013 | 52.013 | 52.013 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 64260 | 64260 | 64260 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 248979456 | 248979456 | 248979456 | 1 |
