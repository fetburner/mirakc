# B-wal (aarch64-small-r5)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:18:47+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2965504 | 2965504 | 2965504 | 1 |
| idle | cgroup_current | bytes | 160161792 | 160161792 | 160161792 | 1 |
| idle | pss | bytes | 105042944 | 105042944 | 105042944 | 1 |
| idle | rss | bytes | 106782720 | 106782720 | 106782720 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.234 | 0.234 | 0.234 | 1 |
| program_by_id | latency p50 | ms | 0.079 | 0.079 | 0.079 | 1 |
| program_by_id | latency p95 | ms | 0.088 | 0.088 | 0.088 | 1 |
| program_by_id | latency p99 | ms | 0.101 | 0.101 | 0.101 | 1 |
| program_by_id | logical_write_bytes | bytes | 1391074 | 1391074 | 1391074 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11695.827 | 11695.827 | 11695.827 | 1 |
| programs_all | cpu_ms | ms | 47620 | 47620 | 47620 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 140.917 | 140.917 | 140.917 | 1 |
| programs_all | latency p50 | ms | 42.542 | 42.542 | 42.542 | 1 |
| programs_all | latency p95 | ms | 56.599 | 56.599 | 56.599 | 1 |
| programs_all | latency p99 | ms | 59.704 | 59.704 | 59.704 | 1 |
| programs_all | logical_write_bytes | bytes | 20531717688 | 20531717688 | 20531717688 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.305 | 21.305 | 21.305 | 1 |
| programs_by_service | cpu_ms | ms | 500 | 500 | 500 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.426 | 1.426 | 1.426 | 1 |
| programs_by_service | latency p50 | ms | 0.551 | 0.551 | 0.551 | 1 |
| programs_by_service | latency p95 | ms | 0.675 | 0.675 | 0.675 | 1 |
| programs_by_service | latency p99 | ms | 0.747 | 0.747 | 0.747 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310885200 | 310885200 | 310885200 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1755.249 | 1755.249 | 1755.249 | 1 |
| record_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.302 | 0.302 | 0.302 | 1 |
| record_by_id | latency p50 | ms | 0.121 | 0.121 | 0.121 | 1 |
| record_by_id | latency p95 | ms | 0.131 | 0.131 | 0.131 | 1 |
| record_by_id | latency p99 | ms | 0.157 | 0.157 | 0.157 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480271 | 1480271 | 1480271 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 7899.567 | 7899.567 | 7899.567 | 1 |
| records_list | cpu_ms | ms | 810 | 810 | 810 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.152 | 1.152 | 1.152 | 1 |
| records_list | latency p50 | ms | 0.862 | 0.862 | 0.862 | 1 |
| records_list | latency p95 | ms | 0.907 | 0.907 | 0.907 | 1 |
| records_list | latency p99 | ms | 1.002 | 1.002 | 1.002 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1135.846 | 1135.846 | 1135.846 | 1 |
| schedule_add | cpu_ms | ms | 190 | 190 | 190 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 1.819 | 1.819 | 1.819 | 1 |
| schedule_add | latency p50 | ms | 0.322 | 0.322 | 0.322 | 1 |
| schedule_add | latency p95 | ms | 0.469 | 0.469 | 0.469 | 1 |
| schedule_add | latency p99 | ms | 0.709 | 0.709 | 0.709 | 1 |
| schedule_add | logical_write_bytes | bytes | 46534627 | 46534627 | 46534627 | 1 |
| schedule_add | physical_write_bytes | bytes | 49278976 | 49278976 | 49278976 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 2704.802 | 2704.802 | 2704.802 | 1 |
| schedule_delete | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 2.244 | 2.244 | 2.244 | 1 |
| schedule_delete | latency p50 | ms | 0.276 | 0.276 | 0.276 | 1 |
| schedule_delete | latency p95 | ms | 0.419 | 0.419 | 0.419 | 1 |
| schedule_delete | latency p99 | ms | 0.582 | 0.582 | 0.582 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39731772 | 39731772 | 39731772 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44146688 | 44146688 | 44146688 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 3086.757 | 3086.757 | 3086.757 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.206 | 0.206 | 0.206 | 1 |
| schedules_list | latency p50 | ms | 0.102 | 0.102 | 0.102 | 1 |
| schedules_list | latency p95 | ms | 0.109 | 0.109 | 0.109 | 1 |
| schedules_list | latency p99 | ms | 0.117 | 0.117 | 0.117 | 1 |
| schedules_list | logical_write_bytes | bytes | 16484000 | 16484000 | 16484000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9267.776 | 9267.776 | 9267.776 | 1 |
| startup | data_ready max | ms | 362.153 | 362.153 | 362.153 | 1 |
| startup | data_ready p50 | ms | 354.667 | 354.667 | 354.667 | 1 |
| startup | http_ready max | ms | 49.772 | 49.772 | 49.772 | 1 |
| startup | http_ready p50 | ms | 43.644 | 43.644 | 43.644 | 1 |
| whole_run | cgroup_peak | bytes | 260263936 | 260263936 | 260263936 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 150 | 150 | 150 | 1 |
| whole_run | cpu_ms | ms | 54760 | 54760 | 54760 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 201842688 | 201842688 | 201842688 | 1 |
