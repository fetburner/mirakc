# A-prime (x86_64-large-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T13:10:47+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1603662 | 1603662 | 1603662 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 287461376 | 287461376 | 287461376 | 1 |
| idle | pss | bytes | 145329152 | 145329152 | 145329152 | 1 |
| idle | rss | bytes | 147656704 | 147656704 | 147656704 | 1 |
| program_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 4.933 | 4.933 | 4.933 | 1 |
| program_by_id | latency p50 | ms | 0.303 | 0.303 | 0.303 | 1 |
| program_by_id | latency p95 | ms | 0.348 | 0.348 | 0.348 | 1 |
| program_by_id | latency p99 | ms | 0.391 | 0.391 | 0.391 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387419 | 1387419 | 1387419 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3101.032 | 3101.032 | 3101.032 | 1 |
| programs_all | cpu_ms | ms | 65450 | 65450 | 65450 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 93.533 | 93.533 | 93.533 | 1 |
| programs_all | latency p50 | ms | 61.791 | 61.791 | 61.791 | 1 |
| programs_all | latency p95 | ms | 76.043 | 76.043 | 76.043 | 1 |
| programs_all | latency p99 | ms | 79.683 | 79.683 | 79.683 | 1 |
| programs_all | logical_write_bytes | bytes | 20531846288 | 20531846288 | 20531846288 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.303 | 15.303 | 15.303 | 1 |
| programs_by_service | cpu_ms | ms | 850 | 850 | 850 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 5.019 | 5.019 | 5.019 | 1 |
| programs_by_service | latency p50 | ms | 1.063 | 1.063 | 1.063 | 1 |
| programs_by_service | latency p95 | ms | 1.196 | 1.196 | 1.196 | 1 |
| programs_by_service | latency p99 | ms | 1.323 | 1.323 | 1.323 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310806065 | 310806065 | 310806065 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 911.137 | 911.137 | 911.137 | 1 |
| record_by_id | cpu_ms | ms | 200 | 200 | 200 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.476 | 0.476 | 0.476 | 1 |
| record_by_id | latency p50 | ms | 0.353 | 0.353 | 0.353 | 1 |
| record_by_id | latency p95 | ms | 0.406 | 0.406 | 0.406 | 1 |
| record_by_id | latency p99 | ms | 0.452 | 0.452 | 0.452 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474057 | 1474057 | 1474057 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2651.089 | 2651.089 | 2651.089 | 1 |
| records_list | cpu_ms | ms | 222300 | 222300 | 222300 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 284.214 | 284.214 | 284.214 | 1 |
| records_list | latency p50 | ms | 222.628 | 222.628 | 222.628 | 1 |
| records_list | latency p95 | ms | 229.688 | 229.688 | 229.688 | 1 |
| records_list | latency p99 | ms | 233.972 | 233.972 | 233.972 | 1 |
| records_list | logical_write_bytes | bytes | 12773830000 | 12773830000 | 12773830000 | 1 |
| records_list | physical_write_bytes | bytes | 30216192 | 30216192 | 30216192 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 4.482 | 4.482 | 4.482 | 1 |
| schedule_add | cpu_ms | ms | 4180 | 4180 | 4180 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 35.431 | 35.431 | 35.431 | 1 |
| schedule_add | latency p50 | ms | 5.536 | 5.536 | 5.536 | 1 |
| schedule_add | latency p95 | ms | 12.13 | 12.13 | 12.13 | 1 |
| schedule_add | latency p99 | ms | 26.116 | 26.116 | 26.116 | 1 |
| schedule_add | logical_write_bytes | bytes | 2584372887 | 2584372887 | 2584372887 | 1 |
| schedule_add | physical_write_bytes | bytes | 2584846336 | 2584846336 | 2584846336 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 160.391 | 160.391 | 160.391 | 1 |
| schedule_delete | cpu_ms | ms | 4290 | 4290 | 4290 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 33.601 | 33.601 | 33.601 | 1 |
| schedule_delete | latency p50 | ms | 5.235 | 5.235 | 5.235 | 1 |
| schedule_delete | latency p95 | ms | 11.81 | 11.81 | 11.81 | 1 |
| schedule_delete | latency p99 | ms | 26.577 | 26.577 | 26.577 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2749776314 | 2749776314 | 2749776314 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2751856640 | 2751856640 | 2751856640 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 165.718 | 165.718 | 165.718 | 1 |
| schedules_list | cpu_ms | ms | 3780 | 3780 | 3780 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 7.439 | 7.439 | 7.439 | 1 |
| schedules_list | latency p50 | ms | 4.084 | 4.084 | 4.084 | 1 |
| schedules_list | latency p95 | ms | 4.506 | 4.506 | 4.506 | 1 |
| schedules_list | latency p99 | ms | 4.845 | 4.845 | 4.845 | 1 |
| schedules_list | logical_write_bytes | bytes | 1284287000 | 1284287000 | 1284287000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 240.107 | 240.107 | 240.107 | 1 |
| startup | data_ready max | ms | 4464.774 | 4464.774 | 4464.774 | 1 |
| startup | data_ready p50 | ms | 4399.236 | 4399.236 | 4399.236 | 1 |
| startup | http_ready max | ms | 66.841 | 66.841 | 66.841 | 1 |
| startup | http_ready p50 | ms | 61.688 | 61.688 | 61.688 | 1 |
| whole_run | cgroup_peak | bytes | 404881408 | 404881408 | 404881408 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 334180 | 334180 | 334180 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 240443392 | 240443392 | 240443392 | 1 |
