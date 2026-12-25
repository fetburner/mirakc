# B-wal (x86_64-small-r2)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:57:26+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2994176 | 2994176 | 2994176 | 1 |
| idle | cgroup_current | bytes | 172322816 | 172322816 | 172322816 | 1 |
| idle | pss | bytes | 116833280 | 116833280 | 116833280 | 1 |
| idle | rss | bytes | 119402496 | 119402496 | 119402496 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.181 | 0.181 | 0.181 | 1 |
| program_by_id | latency p50 | ms | 0.108 | 0.108 | 0.108 | 1 |
| program_by_id | latency p95 | ms | 0.131 | 0.131 | 0.131 | 1 |
| program_by_id | latency p99 | ms | 0.143 | 0.143 | 0.143 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377323 | 1377323 | 1377323 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8406.626 | 8406.626 | 8406.626 | 1 |
| programs_all | cpu_ms | ms | 40440 | 40440 | 40440 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 56.289 | 56.289 | 56.289 | 1 |
| programs_all | latency p50 | ms | 40.08 | 40.08 | 40.08 | 1 |
| programs_all | latency p95 | ms | 45.831 | 45.831 | 45.831 | 1 |
| programs_all | latency p99 | ms | 50.552 | 50.552 | 50.552 | 1 |
| programs_all | logical_write_bytes | bytes | 20531870888 | 20531870888 | 20531870888 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 24.226 | 24.226 | 24.226 | 1 |
| programs_by_service | cpu_ms | ms | 540 | 540 | 540 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.822 | 0.822 | 0.822 | 1 |
| programs_by_service | latency p50 | ms | 0.675 | 0.675 | 0.675 | 1 |
| programs_by_service | latency p95 | ms | 0.767 | 0.767 | 0.767 | 1 |
| programs_by_service | latency p99 | ms | 0.795 | 0.795 | 0.795 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310745848 | 310745848 | 310745848 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1432.225 | 1432.225 | 1432.225 | 1 |
| record_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.309 | 0.309 | 0.309 | 1 |
| record_by_id | latency p50 | ms | 0.184 | 0.184 | 0.184 | 1 |
| record_by_id | latency p95 | ms | 0.221 | 0.221 | 0.221 | 1 |
| record_by_id | latency p99 | ms | 0.237 | 0.237 | 0.237 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485275 | 1485275 | 1485275 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5097.346 | 5097.346 | 5097.346 | 1 |
| records_list | cpu_ms | ms | 810 | 810 | 810 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.273 | 1.273 | 1.273 | 1 |
| records_list | latency p50 | ms | 0.976 | 0.976 | 0.976 | 1 |
| records_list | latency p95 | ms | 1.007 | 1.007 | 1.007 | 1 |
| records_list | latency p99 | ms | 1.032 | 1.032 | 1.032 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1036.411 | 1036.411 | 1036.411 | 1 |
| schedule_add | cpu_ms | ms | 350 | 350 | 350 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 1.67 | 1.67 | 1.67 | 1 |
| schedule_add | latency p50 | ms | 0.507 | 0.507 | 0.507 | 1 |
| schedule_add | latency p95 | ms | 0.616 | 0.616 | 0.616 | 1 |
| schedule_add | latency p99 | ms | 0.699 | 0.699 | 0.699 | 1 |
| schedule_add | logical_write_bytes | bytes | 47084043 | 47084043 | 47084043 | 1 |
| schedule_add | physical_write_bytes | bytes | 49754112 | 49754112 | 49754112 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1898.589 | 1898.589 | 1898.589 | 1 |
| schedule_delete | cpu_ms | ms | 280 | 280 | 280 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.536 | 1.536 | 1.536 | 1 |
| schedule_delete | latency p50 | ms | 0.42 | 0.42 | 0.42 | 1 |
| schedule_delete | latency p95 | ms | 0.541 | 0.541 | 0.541 | 1 |
| schedule_delete | latency p99 | ms | 0.586 | 0.586 | 0.586 | 1 |
| schedule_delete | logical_write_bytes | bytes | 40101140 | 40101140 | 40101140 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44494848 | 44494848 | 44494848 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 2242.033 | 2242.033 | 2242.033 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.206 | 0.206 | 0.206 | 1 |
| schedules_list | latency p50 | ms | 0.13 | 0.13 | 0.13 | 1 |
| schedules_list | latency p95 | ms | 0.153 | 0.153 | 0.153 | 1 |
| schedules_list | latency p99 | ms | 0.165 | 0.165 | 0.165 | 1 |
| schedules_list | logical_write_bytes | bytes | 12659000 | 12659000 | 12659000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 7133.657 | 7133.657 | 7133.657 | 1 |
| startup | data_ready max | ms | 401.063 | 401.063 | 401.063 | 1 |
| startup | data_ready p50 | ms | 393.513 | 393.513 | 393.513 | 1 |
| startup | http_ready max | ms | 65.263 | 65.263 | 65.263 | 1 |
| startup | http_ready p50 | ms | 54.568 | 54.568 | 54.568 | 1 |
| whole_run | cgroup_peak | bytes | 260935680 | 260935680 | 260935680 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 180 | 180 | 180 | 1 |
| whole_run | cpu_ms | ms | 47350 | 47350 | 47350 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 202686464 | 202686464 | 202686464 | 1 |
