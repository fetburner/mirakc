# A-prime (x86_64-large-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T13:10:31+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1603662 | 1603662 | 1603662 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 279576576 | 279576576 | 279576576 | 1 |
| idle | pss | bytes | 137401344 | 137401344 | 137401344 | 1 |
| idle | rss | bytes | 139767808 | 139767808 | 139767808 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 4.827 | 4.827 | 4.827 | 1 |
| program_by_id | latency p50 | ms | 0.263 | 0.263 | 0.263 | 1 |
| program_by_id | latency p95 | ms | 0.331 | 0.331 | 0.331 | 1 |
| program_by_id | latency p99 | ms | 0.396 | 0.396 | 0.396 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387419 | 1387419 | 1387419 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3323.123 | 3323.123 | 3323.123 | 1 |
| programs_all | cpu_ms | ms | 71140 | 71140 | 71140 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 101.95 | 101.95 | 101.95 | 1 |
| programs_all | latency p50 | ms | 65.321 | 65.321 | 65.321 | 1 |
| programs_all | latency p95 | ms | 92.853 | 92.853 | 92.853 | 1 |
| programs_all | latency p99 | ms | 95.531 | 95.531 | 95.531 | 1 |
| programs_all | logical_write_bytes | bytes | 20531868744 | 20531868744 | 20531868744 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 13.836 | 13.836 | 13.836 | 1 |
| programs_by_service | cpu_ms | ms | 890 | 890 | 890 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.5 | 1.5 | 1.5 | 1 |
| programs_by_service | latency p50 | ms | 1.079 | 1.079 | 1.079 | 1 |
| programs_by_service | latency p95 | ms | 1.287 | 1.287 | 1.287 | 1 |
| programs_by_service | latency p99 | ms | 1.383 | 1.383 | 1.383 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310806065 | 310806065 | 310806065 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 892.015 | 892.015 | 892.015 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.647 | 0.647 | 0.647 | 1 |
| record_by_id | latency p50 | ms | 0.379 | 0.379 | 0.379 | 1 |
| record_by_id | latency p95 | ms | 0.421 | 0.421 | 0.421 | 1 |
| record_by_id | latency p99 | ms | 0.442 | 0.442 | 0.442 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474057 | 1474057 | 1474057 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2516.297 | 2516.297 | 2516.297 | 1 |
| records_list | cpu_ms | ms | 237910 | 237910 | 237910 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 276.776 | 276.776 | 276.776 | 1 |
| records_list | latency p50 | ms | 238.656 | 238.656 | 238.656 | 1 |
| records_list | latency p95 | ms | 248.14 | 248.14 | 248.14 | 1 |
| records_list | latency p99 | ms | 252.708 | 252.708 | 252.708 | 1 |
| records_list | logical_write_bytes | bytes | 12773830000 | 12773830000 | 12773830000 | 1 |
| records_list | physical_write_bytes | bytes | 30220288 | 30220288 | 30220288 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 4.185 | 4.185 | 4.185 | 1 |
| schedule_add | cpu_ms | ms | 6790 | 6790 | 6790 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 13.409 | 13.409 | 13.409 | 1 |
| schedule_add | latency p50 | ms | 7.904 | 7.904 | 7.904 | 1 |
| schedule_add | latency p95 | ms | 10.963 | 10.963 | 10.963 | 1 |
| schedule_add | latency p99 | ms | 11.889 | 11.889 | 11.889 | 1 |
| schedule_add | logical_write_bytes | bytes | 2584372007 | 2584372007 | 2584372007 | 1 |
| schedule_add | physical_write_bytes | bytes | 2584846336 | 2584846336 | 2584846336 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 121.123 | 121.123 | 121.123 | 1 |
| schedule_delete | cpu_ms | ms | 7580 | 7580 | 7580 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 13.346 | 13.346 | 13.346 | 1 |
| schedule_delete | latency p50 | ms | 8.128 | 8.128 | 8.128 | 1 |
| schedule_delete | latency p95 | ms | 10.879 | 10.879 | 10.879 | 1 |
| schedule_delete | latency p99 | ms | 11.49 | 11.49 | 11.49 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2749777514 | 2749777514 | 2749777514 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2751856640 | 2751856640 | 2751856640 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 119.89 | 119.89 | 119.89 | 1 |
| schedules_list | cpu_ms | ms | 4350 | 4350 | 4350 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 7.077 | 7.077 | 7.077 | 1 |
| schedules_list | latency p50 | ms | 4.851 | 4.851 | 4.851 | 1 |
| schedules_list | latency p95 | ms | 5.62 | 5.62 | 5.62 | 1 |
| schedules_list | latency p99 | ms | 6.445 | 6.445 | 6.445 | 1 |
| schedules_list | logical_write_bytes | bytes | 1284287000 | 1284287000 | 1284287000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 204.962 | 204.962 | 204.962 | 1 |
| startup | data_ready max | ms | 4373.817 | 4373.817 | 4373.817 | 1 |
| startup | data_ready p50 | ms | 4286.359 | 4286.359 | 4286.359 | 1 |
| startup | http_ready max | ms | 66.867 | 66.867 | 66.867 | 1 |
| startup | http_ready p50 | ms | 63.778 | 63.778 | 63.778 | 1 |
| whole_run | cgroup_peak | bytes | 424001536 | 424001536 | 424001536 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 300 | 300 | 300 | 1 |
| whole_run | cpu_ms | ms | 364830 | 364830 | 364830 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 258994176 | 258994176 | 258994176 | 1 |
