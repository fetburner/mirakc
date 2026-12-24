# A-prime (aarch64-small-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:21:25+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17767 | 17767 | 17767 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 166076416 | 166076416 | 166076416 | 1 |
| idle | pss | bytes | 111488000 | 111488000 | 111488000 | 1 |
| idle | rss | bytes | 113147904 | 113147904 | 113147904 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.188 | 0.188 | 0.188 | 1 |
| program_by_id | latency p50 | ms | 0.078 | 0.078 | 0.078 | 1 |
| program_by_id | latency p95 | ms | 0.084 | 0.084 | 0.084 | 1 |
| program_by_id | latency p99 | ms | 0.097 | 0.097 | 0.097 | 1 |
| program_by_id | logical_write_bytes | bytes | 1391074 | 1391074 | 1391074 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11925.177 | 11925.177 | 11925.177 | 1 |
| programs_all | cpu_ms | ms | 47120 | 47120 | 47120 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 103.44 | 103.44 | 103.44 | 1 |
| programs_all | latency p50 | ms | 42.475 | 42.475 | 42.475 | 1 |
| programs_all | latency p95 | ms | 55.176 | 55.176 | 55.176 | 1 |
| programs_all | latency p99 | ms | 65.058 | 65.058 | 65.058 | 1 |
| programs_all | logical_write_bytes | bytes | 20531719304 | 20531719304 | 20531719304 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.556 | 21.556 | 21.556 | 1 |
| programs_by_service | cpu_ms | ms | 510 | 510 | 510 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.942 | 0.942 | 0.942 | 1 |
| programs_by_service | latency p50 | ms | 0.558 | 0.558 | 0.558 | 1 |
| programs_by_service | latency p95 | ms | 0.655 | 0.655 | 0.655 | 1 |
| programs_by_service | latency p99 | ms | 0.72 | 0.72 | 0.72 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310885200 | 310885200 | 310885200 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1751.6 | 1751.6 | 1751.6 | 1 |
| record_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.298 | 0.298 | 0.298 | 1 |
| record_by_id | latency p50 | ms | 0.116 | 0.116 | 0.116 | 1 |
| record_by_id | latency p95 | ms | 0.125 | 0.125 | 0.125 | 1 |
| record_by_id | latency p99 | ms | 0.138 | 0.138 | 0.138 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480271 | 1480271 | 1480271 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 8211.607 | 8211.607 | 8211.607 | 1 |
| records_list | cpu_ms | ms | 1160 | 1160 | 1160 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.569 | 1.569 | 1.569 | 1 |
| records_list | latency p50 | ms | 1.249 | 1.249 | 1.249 | 1 |
| records_list | latency p95 | ms | 1.282 | 1.282 | 1.282 | 1 |
| records_list | latency p99 | ms | 1.321 | 1.321 | 1.321 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 803.086 | 803.086 | 803.086 | 1 |
| schedule_add | cpu_ms | ms | 1290 | 1290 | 1290 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 23.222 | 23.222 | 23.222 | 1 |
| schedule_add | latency p50 | ms | 2.124 | 2.124 | 2.124 | 1 |
| schedule_add | latency p95 | ms | 7.285 | 7.285 | 7.285 | 1 |
| schedule_add | latency p99 | ms | 7.637 | 7.637 | 7.637 | 1 |
| schedule_add | logical_write_bytes | bytes | 1003537715 | 1003537715 | 1003537715 | 1 |
| schedule_add | physical_write_bytes | bytes | 1004077056 | 1004077056 | 1004077056 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 330.844 | 330.844 | 330.844 | 1 |
| schedule_delete | cpu_ms | ms | 1200 | 1200 | 1200 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 11.125 | 11.125 | 11.125 | 1 |
| schedule_delete | latency p50 | ms | 2.088 | 2.088 | 2.088 | 1 |
| schedule_delete | latency p95 | ms | 6.596 | 6.596 | 6.596 | 1 |
| schedule_delete | latency p99 | ms | 7.725 | 7.725 | 7.725 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1010692394 | 1010692394 | 1010692394 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1012801536 | 1012801536 | 1012801536 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 362.19 | 362.19 | 362.19 | 1 |
| schedules_list | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.303 | 0.303 | 0.303 | 1 |
| schedules_list | latency p50 | ms | 0.1 | 0.1 | 0.1 | 1 |
| schedules_list | latency p95 | ms | 0.109 | 0.109 | 0.109 | 1 |
| schedules_list | latency p99 | ms | 0.125 | 0.125 | 0.125 | 1 |
| schedules_list | logical_write_bytes | bytes | 15172000 | 15172000 | 15172000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9390.194 | 9390.194 | 9390.194 | 1 |
| startup | data_ready max | ms | 380.721 | 380.721 | 380.721 | 1 |
| startup | data_ready p50 | ms | 375.033 | 375.033 | 375.033 | 1 |
| startup | http_ready max | ms | 45.536 | 45.536 | 45.536 | 1 |
| startup | http_ready p50 | ms | 38.039 | 38.039 | 38.039 | 1 |
| whole_run | cgroup_peak | bytes | 255434752 | 255434752 | 255434752 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 150 | 150 | 150 | 1 |
| whole_run | cpu_ms | ms | 56770 | 56770 | 56770 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 197058560 | 197058560 | 197058560 | 1 |
