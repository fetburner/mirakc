# B-delete (x86_64-large-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T22:07:42+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 27353088 | 27353088 | 27353088 | 1 |
| idle | cgroup_current | bytes | 241987584 | 241987584 | 241987584 | 1 |
| idle | pss | bytes | 182973440 | 182973440 | 182973440 | 1 |
| idle | rss | bytes | 185348096 | 185348096 | 185348096 | 1 |
| program_by_id | cpu_ms | ms | 140 | 140 | 140 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.371 | 0.371 | 0.371 | 1 |
| program_by_id | latency p50 | ms | 0.299 | 0.299 | 0.299 | 1 |
| program_by_id | latency p95 | ms | 0.332 | 0.332 | 0.332 | 1 |
| program_by_id | latency p99 | ms | 0.345 | 0.345 | 0.345 | 1 |
| program_by_id | logical_write_bytes | bytes | 1372255 | 1372255 | 1372255 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3074.094 | 3074.094 | 3074.094 | 1 |
| programs_all | cpu_ms | ms | 63540 | 63540 | 63540 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 85.364 | 85.364 | 85.364 | 1 |
| programs_all | latency p50 | ms | 59.397 | 59.397 | 59.397 | 1 |
| programs_all | latency p95 | ms | 73.308 | 73.308 | 73.308 | 1 |
| programs_all | latency p99 | ms | 76.014 | 76.014 | 76.014 | 1 |
| programs_all | logical_write_bytes | bytes | 20531836000 | 20531836000 | 20531836000 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.743 | 15.743 | 15.743 | 1 |
| programs_by_service | cpu_ms | ms | 780 | 780 | 780 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.873 | 2.873 | 2.873 | 1 |
| programs_by_service | latency p50 | ms | 0.982 | 0.982 | 0.982 | 1 |
| programs_by_service | latency p95 | ms | 1.079 | 1.079 | 1.079 | 1 |
| programs_by_service | latency p99 | ms | 1.204 | 1.204 | 1.204 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310805554 | 310805554 | 310805554 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 989.512 | 989.512 | 989.512 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 2.907 | 2.907 | 2.907 | 1 |
| record_by_id | latency p50 | ms | 0.393 | 0.393 | 0.393 | 1 |
| record_by_id | latency p95 | ms | 0.559 | 0.559 | 0.559 | 1 |
| record_by_id | latency p99 | ms | 0.642 | 0.642 | 0.642 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474074 | 1474074 | 1474074 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2174.814 | 2174.814 | 2174.814 | 1 |
| records_list | cpu_ms | ms | 139830 | 139830 | 139830 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 175.903 | 175.903 | 175.903 | 1 |
| records_list | latency p50 | ms | 149.279 | 149.279 | 149.279 | 1 |
| records_list | latency p95 | ms | 153.639 | 153.639 | 153.639 | 1 |
| records_list | latency p99 | ms | 156.306 | 156.306 | 156.306 | 1 |
| records_list | logical_write_bytes | bytes | 12743643000 | 12743643000 | 12743643000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 6.686 | 6.686 | 6.686 | 1 |
| schedule_add | cpu_ms | ms | 760 | 760 | 760 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 4.53 | 4.53 | 4.53 | 1 |
| schedule_add | latency p50 | ms | 1.591 | 1.591 | 1.591 | 1 |
| schedule_add | latency p95 | ms | 1.874 | 1.874 | 1.874 | 1 |
| schedule_add | latency p99 | ms | 2.464 | 2.464 | 2.464 | 1 |
| schedule_add | logical_write_bytes | bytes | 79487063 | 79487063 | 79487063 | 1 |
| schedule_add | physical_write_bytes | bytes | 85692416 | 85692416 | 85692416 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 607.538 | 607.538 | 607.538 | 1 |
| schedule_delete | cpu_ms | ms | 720 | 720 | 720 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.241 | 4.241 | 4.241 | 1 |
| schedule_delete | latency p50 | ms | 1.43 | 1.43 | 1.43 | 1 |
| schedule_delete | latency p95 | ms | 1.682 | 1.682 | 1.682 | 1 |
| schedule_delete | latency p99 | ms | 2.456 | 2.456 | 2.456 | 1 |
| schedule_delete | logical_write_bytes | bytes | 69354724 | 69354724 | 69354724 | 1 |
| schedule_delete | physical_write_bytes | bytes | 77721600 | 77721600 | 77721600 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 669.056 | 669.056 | 669.056 | 1 |
| schedules_list | cpu_ms | ms | 3220 | 3220 | 3220 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 5.123 | 5.123 | 5.123 | 1 |
| schedules_list | latency p50 | ms | 3.579 | 3.579 | 3.579 | 1 |
| schedules_list | latency p95 | ms | 3.774 | 3.774 | 3.774 | 1 |
| schedules_list | latency p99 | ms | 3.998 | 3.998 | 3.998 | 1 |
| schedules_list | logical_write_bytes | bytes | 1285758000 | 1285758000 | 1285758000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 276.513 | 276.513 | 276.513 | 1 |
| startup | data_ready max | ms | 1020.998 | 1020.998 | 1020.998 | 1 |
| startup | data_ready p50 | ms | 979.614 | 979.614 | 979.614 | 1 |
| startup | http_ready max | ms | 64.489 | 64.489 | 64.489 | 1 |
| startup | http_ready p50 | ms | 61.371 | 61.371 | 61.371 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 330 | 330 | 330 | 1 |
| whole_run | cpu_ms | ms | 231740 | 231740 | 231740 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 259276800 | 259276800 | 259276800 | 1 |
