# B-delete (x86_64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:34:16+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2899968 | 2899968 | 2899968 | 1 |
| idle | cgroup_current | bytes | 170426368 | 170426368 | 170426368 | 1 |
| idle | pss | bytes | 115144704 | 115144704 | 115144704 | 1 |
| idle | rss | bytes | 117727232 | 117727232 | 117727232 | 1 |
| program_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.335 | 0.335 | 0.335 | 1 |
| program_by_id | latency p50 | ms | 0.148 | 0.148 | 0.148 | 1 |
| program_by_id | latency p95 | ms | 0.232 | 0.232 | 0.232 | 1 |
| program_by_id | latency p99 | ms | 0.253 | 0.253 | 0.253 | 1 |
| program_by_id | logical_write_bytes | bytes | 1383568 | 1383568 | 1383568 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 5497.126 | 5497.126 | 5497.126 | 1 |
| programs_all | cpu_ms | ms | 64930 | 64930 | 64930 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 81.764 | 81.764 | 81.764 | 1 |
| programs_all | latency p50 | ms | 61.317 | 61.317 | 61.317 | 1 |
| programs_all | latency p95 | ms | 76.318 | 76.318 | 76.318 | 1 |
| programs_all | latency p99 | ms | 78.997 | 78.997 | 78.997 | 1 |
| programs_all | logical_write_bytes | bytes | 20531859136 | 20531859136 | 20531859136 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.188 | 15.188 | 15.188 | 1 |
| programs_by_service | cpu_ms | ms | 770 | 770 | 770 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.245 | 1.245 | 1.245 | 1 |
| programs_by_service | latency p50 | ms | 0.932 | 0.932 | 0.932 | 1 |
| programs_by_service | latency p95 | ms | 1.094 | 1.094 | 1.094 | 1 |
| programs_by_service | latency p99 | ms | 1.133 | 1.133 | 1.133 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310808280 | 310808280 | 310808280 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1036.07 | 1036.07 | 1036.07 | 1 |
| record_by_id | cpu_ms | ms | 170 | 170 | 170 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.449 | 0.449 | 0.449 | 1 |
| record_by_id | latency p50 | ms | 0.308 | 0.308 | 0.308 | 1 |
| record_by_id | latency p95 | ms | 0.383 | 0.383 | 0.383 | 1 |
| record_by_id | latency p99 | ms | 0.414 | 0.414 | 0.414 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483367 | 1483367 | 1483367 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2996.789 | 2996.789 | 2996.789 | 1 |
| records_list | cpu_ms | ms | 1050 | 1050 | 1050 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.554 | 1.554 | 1.554 | 1 |
| records_list | latency p50 | ms | 1.214 | 1.214 | 1.214 | 1 |
| records_list | latency p95 | ms | 1.343 | 1.343 | 1.343 | 1 |
| records_list | latency p99 | ms | 1.378 | 1.378 | 1.378 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 794.798 | 794.798 | 794.798 | 1 |
| schedule_add | cpu_ms | ms | 720 | 720 | 720 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.254 | 5.254 | 5.254 | 1 |
| schedule_add | latency p50 | ms | 2.116 | 2.116 | 2.116 | 1 |
| schedule_add | latency p95 | ms | 2.382 | 2.382 | 2.382 | 1 |
| schedule_add | latency p99 | ms | 3.58 | 3.58 | 3.58 | 1 |
| schedule_add | logical_write_bytes | bytes | 76203781 | 76203781 | 76203781 | 1 |
| schedule_add | physical_write_bytes | bytes | 82292736 | 82292736 | 82292736 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 456.517 | 456.517 | 456.517 | 1 |
| schedule_delete | cpu_ms | ms | 660 | 660 | 660 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.646 | 5.646 | 5.646 | 1 |
| schedule_delete | latency p50 | ms | 1.971 | 1.971 | 1.971 | 1 |
| schedule_delete | latency p95 | ms | 2.192 | 2.192 | 2.192 | 1 |
| schedule_delete | latency p99 | ms | 3.584 | 3.584 | 3.584 | 1 |
| schedule_delete | logical_write_bytes | bytes | 71060236 | 71060236 | 71060236 | 1 |
| schedule_delete | physical_write_bytes | bytes | 79245312 | 79245312 | 79245312 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 488.203 | 488.203 | 488.203 | 1 |
| schedules_list | cpu_ms | ms | 90 | 90 | 90 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.43 | 0.43 | 0.43 | 1 |
| schedules_list | latency p50 | ms | 0.174 | 0.174 | 0.174 | 1 |
| schedules_list | latency p95 | ms | 0.301 | 0.301 | 0.301 | 1 |
| schedules_list | latency p99 | ms | 0.318 | 0.318 | 0.318 | 1 |
| schedules_list | logical_write_bytes | bytes | 15120000 | 15120000 | 15120000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4444.942 | 4444.942 | 4444.942 | 1 |
| startup | data_ready max | ms | 566.046 | 566.046 | 566.046 | 1 |
| startup | data_ready p50 | ms | 550.127 | 550.127 | 550.127 | 1 |
| startup | http_ready max | ms | 82.779 | 82.779 | 82.779 | 1 |
| startup | http_ready p50 | ms | 75.124 | 75.124 | 75.124 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 75840 | 75840 | 75840 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 212959232 | 212959232 | 212959232 | 1 |
