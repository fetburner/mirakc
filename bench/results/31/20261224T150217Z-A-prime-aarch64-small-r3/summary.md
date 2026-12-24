# A-prime (aarch64-small-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:02:18+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17434 | 17434 | 17434 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 170856448 | 170856448 | 170856448 | 1 |
| idle | pss | bytes | 116026368 | 116026368 | 116026368 | 1 |
| idle | rss | bytes | 117702656 | 117702656 | 117702656 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.42 | 0.42 | 0.42 | 1 |
| program_by_id | latency p50 | ms | 0.293 | 0.293 | 0.293 | 1 |
| program_by_id | latency p95 | ms | 0.322 | 0.322 | 0.322 | 1 |
| program_by_id | latency p99 | ms | 0.335 | 0.335 | 0.335 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387667 | 1387667 | 1387667 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3161.691 | 3161.691 | 3161.691 | 1 |
| programs_all | cpu_ms | ms | 56520 | 56520 | 56520 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 67.671 | 67.671 | 67.671 | 1 |
| programs_all | latency p50 | ms | 53.869 | 53.869 | 53.869 | 1 |
| programs_all | latency p95 | ms | 61.517 | 61.517 | 61.517 | 1 |
| programs_all | latency p99 | ms | 63.369 | 63.369 | 63.369 | 1 |
| programs_all | logical_write_bytes | bytes | 20531747280 | 20531747280 | 20531747280 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.435 | 18.435 | 18.435 | 1 |
| programs_by_service | cpu_ms | ms | 890 | 890 | 890 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.426 | 1.426 | 1.426 | 1 |
| programs_by_service | latency p50 | ms | 1.126 | 1.126 | 1.126 | 1 |
| programs_by_service | latency p95 | ms | 1.329 | 1.329 | 1.329 | 1 |
| programs_by_service | latency p99 | ms | 1.388 | 1.388 | 1.388 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311004065 | 311004065 | 311004065 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 886.146 | 886.146 | 886.146 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.544 | 0.544 | 0.544 | 1 |
| record_by_id | latency p50 | ms | 0.392 | 0.392 | 0.392 | 1 |
| record_by_id | latency p95 | ms | 0.463 | 0.463 | 0.463 | 1 |
| record_by_id | latency p99 | ms | 0.483 | 0.483 | 0.483 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477101 | 1477101 | 1477101 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2345.692 | 2345.692 | 2345.692 | 1 |
| records_list | cpu_ms | ms | 1720 | 1720 | 1720 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.139 | 2.139 | 2.139 | 1 |
| records_list | latency p50 | ms | 1.939 | 1.939 | 1.939 | 1 |
| records_list | latency p95 | ms | 2.007 | 2.007 | 2.007 | 1 |
| records_list | latency p99 | ms | 2.035 | 2.035 | 2.035 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 513.08 | 513.08 | 513.08 | 1 |
| schedule_add | cpu_ms | ms | 2060 | 2060 | 2060 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.146 | 9.146 | 9.146 | 1 |
| schedule_add | latency p50 | ms | 4.153 | 4.153 | 4.153 | 1 |
| schedule_add | latency p95 | ms | 7.849 | 7.849 | 7.849 | 1 |
| schedule_add | latency p99 | ms | 8.373 | 8.373 | 8.373 | 1 |
| schedule_add | logical_write_bytes | bytes | 1001079417 | 1001079417 | 1001079417 | 1 |
| schedule_add | physical_write_bytes | bytes | 1001553920 | 1001553920 | 1001553920 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 216.54 | 216.54 | 216.54 | 1 |
| schedule_delete | cpu_ms | ms | 2080 | 2080 | 2080 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.307 | 10.307 | 10.307 | 1 |
| schedule_delete | latency p50 | ms | 3.993 | 3.993 | 3.993 | 1 |
| schedule_delete | latency p95 | ms | 7.89 | 7.89 | 7.89 | 1 |
| schedule_delete | latency p99 | ms | 8.273 | 8.273 | 8.273 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1008110561 | 1008110561 | 1008110561 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1010176000 | 1010176000 | 1010176000 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 233.938 | 233.938 | 233.938 | 1 |
| schedules_list | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.539 | 0.539 | 0.539 | 1 |
| schedules_list | latency p50 | ms | 0.37 | 0.37 | 0.37 | 1 |
| schedules_list | latency p95 | ms | 0.395 | 0.395 | 0.395 | 1 |
| schedules_list | latency p99 | ms | 0.408 | 0.408 | 0.408 | 1 |
| schedules_list | logical_write_bytes | bytes | 14839000 | 14839000 | 14839000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2534.816 | 2534.816 | 2534.816 | 1 |
| startup | data_ready max | ms | 1166.699 | 1166.699 | 1166.699 | 1 |
| startup | data_ready p50 | ms | 741.185 | 741.185 | 741.185 | 1 |
| startup | http_ready max | ms | 344.884 | 344.884 | 344.884 | 1 |
| startup | http_ready p50 | ms | 70.471 | 70.471 | 70.471 | 1 |
| whole_run | cgroup_peak | bytes | 300273664 | 300273664 | 300273664 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 70300 | 70300 | 70300 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 241901568 | 241901568 | 241901568 | 1 |
