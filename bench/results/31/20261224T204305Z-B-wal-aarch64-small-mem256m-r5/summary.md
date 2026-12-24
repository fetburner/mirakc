# B-wal (aarch64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:43:05+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2920448 | 2920448 | 2920448 | 1 |
| idle | cgroup_current | bytes | 169521152 | 169521152 | 169521152 | 1 |
| idle | pss | bytes | 115037184 | 115037184 | 115037184 | 1 |
| idle | rss | bytes | 116776960 | 116776960 | 116776960 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.297 | 0.297 | 0.297 | 1 |
| program_by_id | latency p50 | ms | 0.079 | 0.079 | 0.079 | 1 |
| program_by_id | latency p95 | ms | 0.086 | 0.086 | 0.086 | 1 |
| program_by_id | latency p99 | ms | 0.1 | 0.1 | 0.1 | 1 |
| program_by_id | logical_write_bytes | bytes | 1388304 | 1388304 | 1388304 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11694.056 | 11694.056 | 11694.056 | 1 |
| programs_all | cpu_ms | ms | 47130 | 47130 | 47130 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 91.402 | 91.402 | 91.402 | 1 |
| programs_all | latency p50 | ms | 42.177 | 42.177 | 42.177 | 1 |
| programs_all | latency p95 | ms | 56.241 | 56.241 | 56.241 | 1 |
| programs_all | latency p99 | ms | 57.117 | 57.117 | 57.117 | 1 |
| programs_all | logical_write_bytes | bytes | 20531719032 | 20531719032 | 20531719032 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.557 | 21.557 | 21.557 | 1 |
| programs_by_service | cpu_ms | ms | 520 | 520 | 520 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.967 | 0.967 | 0.967 | 1 |
| programs_by_service | latency p50 | ms | 0.569 | 0.569 | 0.569 | 1 |
| programs_by_service | latency p95 | ms | 0.638 | 0.638 | 0.638 | 1 |
| programs_by_service | latency p99 | ms | 0.731 | 0.731 | 0.731 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310910924 | 310910924 | 310910924 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1722.51 | 1722.51 | 1722.51 | 1 |
| record_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.347 | 0.347 | 0.347 | 1 |
| record_by_id | latency p50 | ms | 0.12 | 0.12 | 0.12 | 1 |
| record_by_id | latency p95 | ms | 0.131 | 0.131 | 0.131 | 1 |
| record_by_id | latency p99 | ms | 0.159 | 0.159 | 0.159 | 1 |
| record_by_id | logical_write_bytes | bytes | 1481960 | 1481960 | 1481960 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 7976.183 | 7976.183 | 7976.183 | 1 |
| records_list | cpu_ms | ms | 810 | 810 | 810 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.2 | 1.2 | 1.2 | 1 |
| records_list | latency p50 | ms | 0.886 | 0.886 | 0.886 | 1 |
| records_list | latency p95 | ms | 0.902 | 0.902 | 0.902 | 1 |
| records_list | latency p99 | ms | 0.978 | 0.978 | 0.978 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1117.123 | 1117.123 | 1117.123 | 1 |
| schedule_add | cpu_ms | ms | 190 | 190 | 190 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.1 | 2.1 | 2.1 | 1 |
| schedule_add | latency p50 | ms | 0.33 | 0.33 | 0.33 | 1 |
| schedule_add | latency p95 | ms | 0.483 | 0.483 | 0.483 | 1 |
| schedule_add | latency p99 | ms | 0.752 | 0.752 | 0.752 | 1 |
| schedule_add | logical_write_bytes | bytes | 46763528 | 46763528 | 46763528 | 1 |
| schedule_add | physical_write_bytes | bytes | 49446912 | 49446912 | 49446912 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 2632.788 | 2632.788 | 2632.788 | 1 |
| schedule_delete | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.784 | 1.784 | 1.784 | 1 |
| schedule_delete | latency p50 | ms | 0.273 | 0.273 | 0.273 | 1 |
| schedule_delete | latency p95 | ms | 0.396 | 0.396 | 0.396 | 1 |
| schedule_delete | latency p99 | ms | 0.573 | 0.573 | 0.573 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39753148 | 39753148 | 39753148 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44118016 | 44118016 | 44118016 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 3153.912 | 3153.912 | 3153.912 | 1 |
| schedules_list | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.372 | 0.372 | 0.372 | 1 |
| schedules_list | latency p50 | ms | 0.098 | 0.098 | 0.098 | 1 |
| schedules_list | latency p95 | ms | 0.105 | 0.105 | 0.105 | 1 |
| schedules_list | latency p99 | ms | 0.115 | 0.115 | 0.115 | 1 |
| schedules_list | logical_write_bytes | bytes | 12291000 | 12291000 | 12291000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9623.192 | 9623.192 | 9623.192 | 1 |
| startup | data_ready max | ms | 357.927 | 357.927 | 357.927 | 1 |
| startup | data_ready p50 | ms | 354.78 | 354.78 | 354.78 | 1 |
| startup | http_ready max | ms | 49.288 | 49.288 | 49.288 | 1 |
| startup | http_ready p50 | ms | 45.486 | 45.486 | 45.486 | 1 |
| whole_run | cgroup_peak | bytes | 256376832 | 256376832 | 256376832 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 140 | 140 | 140 | 1 |
| whole_run | cpu_ms | ms | 54220 | 54220 | 54220 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 198381568 | 198381568 | 198381568 | 1 |
