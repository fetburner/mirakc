# A (x86_64-small-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T13:56:18+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 13947 | 13947 | 13947 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 168992768 | 168992768 | 168992768 | 1 |
| idle | pss | bytes | 113341440 | 113341440 | 113341440 | 1 |
| idle | rss | bytes | 115748864 | 115748864 | 115748864 | 1 |
| program_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.353 | 0.353 | 0.353 | 1 |
| program_by_id | latency p50 | ms | 0.299 | 0.299 | 0.299 | 1 |
| program_by_id | latency p95 | ms | 0.328 | 0.328 | 0.328 | 1 |
| program_by_id | latency p99 | ms | 0.336 | 0.336 | 0.336 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3135.183 | 3135.183 | 3135.183 | 1 |
| programs_all | cpu_ms | ms | 67950 | 67950 | 67950 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 85.154 | 85.154 | 85.154 | 1 |
| programs_all | latency p50 | ms | 64.954 | 64.954 | 64.954 | 1 |
| programs_all | latency p95 | ms | 77.493 | 77.493 | 77.493 | 1 |
| programs_all | latency p99 | ms | 80.893 | 80.893 | 80.893 | 1 |
| programs_all | logical_write_bytes | bytes | 20531847280 | 20531847280 | 20531847280 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.771 | 14.771 | 14.771 | 1 |
| programs_by_service | cpu_ms | ms | 880 | 880 | 880 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.586 | 1.586 | 1.586 | 1 |
| programs_by_service | latency p50 | ms | 1.055 | 1.055 | 1.055 | 1 |
| programs_by_service | latency p95 | ms | 1.184 | 1.184 | 1.184 | 1 |
| programs_by_service | latency p99 | ms | 1.259 | 1.259 | 1.259 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890571 | 310890571 | 310890571 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 925.408 | 925.408 | 925.408 | 1 |
| record_by_id | cpu_ms | ms | 200 | 200 | 200 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.438 | 0.438 | 0.438 | 1 |
| record_by_id | latency p50 | ms | 0.358 | 0.358 | 0.358 | 1 |
| record_by_id | latency p95 | ms | 0.401 | 0.401 | 0.401 | 1 |
| record_by_id | latency p99 | ms | 0.411 | 0.411 | 0.411 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2636.769 | 2636.769 | 2636.769 | 1 |
| records_list | cpu_ms | ms | 6320 | 6320 | 6320 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 7.745 | 7.745 | 7.745 | 1 |
| records_list | latency p50 | ms | 6.324 | 6.324 | 6.324 | 1 |
| records_list | latency p95 | ms | 6.796 | 6.796 | 6.796 | 1 |
| records_list | latency p99 | ms | 7.258 | 7.258 | 7.258 | 1 |
| records_list | logical_write_bytes | bytes | 129047976 | 129047976 | 129047976 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 161.996 | 161.996 | 161.996 | 1 |
| schedule_add | cpu_ms | ms | 1880 | 1880 | 1880 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.129 | 5.129 | 5.129 | 1 |
| schedule_add | latency p50 | ms | 2.424 | 2.424 | 2.424 | 1 |
| schedule_add | latency p95 | ms | 4.255 | 4.255 | 4.255 | 1 |
| schedule_add | latency p99 | ms | 4.595 | 4.595 | 4.595 | 1 |
| schedule_add | logical_write_bytes | bytes | 994693380 | 994693380 | 994693380 | 1 |
| schedule_add | physical_write_bytes | bytes | 995213312 | 995213312 | 995213312 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 384.369 | 384.369 | 384.369 | 1 |
| schedule_delete | cpu_ms | ms | 1750 | 1750 | 1750 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 6.089 | 6.089 | 6.089 | 1 |
| schedule_delete | latency p50 | ms | 2.175 | 2.175 | 2.175 | 1 |
| schedule_delete | latency p95 | ms | 3.661 | 3.661 | 3.661 | 1 |
| schedule_delete | latency p99 | ms | 4.191 | 4.191 | 4.191 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1000953978 | 1000953978 | 1000953978 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1003053056 | 1003053056 | 1003053056 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 437.434 | 437.434 | 437.434 | 1 |
| schedules_list | cpu_ms | ms | 120 | 120 | 120 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.422 | 0.422 | 0.422 | 1 |
| schedules_list | latency p50 | ms | 0.286 | 0.286 | 0.286 | 1 |
| schedules_list | latency p95 | ms | 0.319 | 0.319 | 0.319 | 1 |
| schedules_list | latency p99 | ms | 0.337 | 0.337 | 0.337 | 1 |
| schedules_list | logical_write_bytes | bytes | 11331000 | 11331000 | 11331000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3231.851 | 3231.851 | 3231.851 | 1 |
| startup | data_ready max | ms | 719.58 | 719.58 | 719.58 | 1 |
| startup | data_ready p50 | ms | 708.078 | 708.078 | 708.078 | 1 |
| startup | http_ready max | ms | 66.66 | 66.66 | 66.66 | 1 |
| startup | http_ready p50 | ms | 61.884 | 61.884 | 61.884 | 1 |
| whole_run | cgroup_peak | bytes | 267395072 | 267395072 | 267395072 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 87680 | 87680 | 87680 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 208822272 | 208822272 | 208822272 | 1 |
