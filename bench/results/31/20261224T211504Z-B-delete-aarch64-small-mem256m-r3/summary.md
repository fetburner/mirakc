# B-delete (aarch64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:15:05+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2912256 | 2912256 | 2912256 | 1 |
| idle | cgroup_current | bytes | 161345536 | 161345536 | 161345536 | 1 |
| idle | pss | bytes | 106533888 | 106533888 | 106533888 | 1 |
| idle | rss | bytes | 108261376 | 108261376 | 108261376 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.417 | 0.417 | 0.417 | 1 |
| program_by_id | latency p50 | ms | 0.313 | 0.313 | 0.313 | 1 |
| program_by_id | latency p95 | ms | 0.343 | 0.343 | 0.343 | 1 |
| program_by_id | latency p99 | ms | 0.359 | 0.359 | 0.359 | 1 |
| program_by_id | logical_write_bytes | bytes | 1382880 | 1382880 | 1382880 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2952.023 | 2952.023 | 2952.023 | 1 |
| programs_all | cpu_ms | ms | 57490 | 57490 | 57490 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 77.681 | 77.681 | 77.681 | 1 |
| programs_all | latency p50 | ms | 54.514 | 54.514 | 54.514 | 1 |
| programs_all | latency p95 | ms | 60.893 | 60.893 | 60.893 | 1 |
| programs_all | latency p99 | ms | 63.445 | 63.445 | 63.445 | 1 |
| programs_all | logical_write_bytes | bytes | 20531751944 | 20531751944 | 20531751944 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.237 | 18.237 | 18.237 | 1 |
| programs_by_service | cpu_ms | ms | 840 | 840 | 840 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.968 | 1.968 | 1.968 | 1 |
| programs_by_service | latency p50 | ms | 1.016 | 1.016 | 1.016 | 1 |
| programs_by_service | latency p95 | ms | 1.206 | 1.206 | 1.206 | 1 |
| programs_by_service | latency p99 | ms | 1.271 | 1.271 | 1.271 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310932524 | 310932524 | 310932524 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 930.39 | 930.39 | 930.39 | 1 |
| record_by_id | cpu_ms | ms | 260 | 260 | 260 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.579 | 0.579 | 0.579 | 1 |
| record_by_id | latency p50 | ms | 0.425 | 0.425 | 0.425 | 1 |
| record_by_id | latency p95 | ms | 0.496 | 0.496 | 0.496 | 1 |
| record_by_id | latency p99 | ms | 0.509 | 0.509 | 0.509 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482885 | 1482885 | 1482885 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2170.62 | 2170.62 | 2170.62 | 1 |
| records_list | cpu_ms | ms | 1250 | 1250 | 1250 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.665 | 1.665 | 1.665 | 1 |
| records_list | latency p50 | ms | 1.509 | 1.509 | 1.509 | 1 |
| records_list | latency p95 | ms | 1.569 | 1.569 | 1.569 | 1 |
| records_list | latency p99 | ms | 1.597 | 1.597 | 1.597 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 662.259 | 662.259 | 662.259 | 1 |
| schedule_add | cpu_ms | ms | 890 | 890 | 890 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.969 | 5.969 | 5.969 | 1 |
| schedule_add | latency p50 | ms | 2.071 | 2.071 | 2.071 | 1 |
| schedule_add | latency p95 | ms | 2.433 | 2.433 | 2.433 | 1 |
| schedule_add | latency p99 | ms | 3.049 | 3.049 | 3.049 | 1 |
| schedule_add | logical_write_bytes | bytes | 76602022 | 76602022 | 76602022 | 1 |
| schedule_add | physical_write_bytes | bytes | 82644992 | 82644992 | 82644992 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 467.81 | 467.81 | 467.81 | 1 |
| schedule_delete | cpu_ms | ms | 830 | 830 | 830 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.48 | 4.48 | 4.48 | 1 |
| schedule_delete | latency p50 | ms | 1.804 | 1.804 | 1.804 | 1 |
| schedule_delete | latency p95 | ms | 2.223 | 2.223 | 2.223 | 1 |
| schedule_delete | latency p99 | ms | 2.574 | 2.574 | 2.574 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70621756 | 70621756 | 70621756 | 1 |
| schedule_delete | physical_write_bytes | bytes | 78807040 | 78807040 | 78807040 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 534.203 | 534.203 | 534.203 | 1 |
| schedules_list | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.466 | 0.466 | 0.466 | 1 |
| schedules_list | latency p50 | ms | 0.366 | 0.366 | 0.366 | 1 |
| schedules_list | latency p95 | ms | 0.397 | 0.397 | 0.397 | 1 |
| schedules_list | latency p99 | ms | 0.414 | 0.414 | 0.414 | 1 |
| schedules_list | logical_write_bytes | bytes | 14307000 | 14307000 | 14307000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2551.348 | 2551.348 | 2551.348 | 1 |
| startup | data_ready max | ms | 1130.918 | 1130.918 | 1130.918 | 1 |
| startup | data_ready p50 | ms | 740.231 | 740.231 | 740.231 | 1 |
| startup | http_ready max | ms | 301.391 | 301.391 | 301.391 | 1 |
| startup | http_ready p50 | ms | 63.921 | 63.921 | 63.921 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 280 | 280 | 280 | 1 |
| whole_run | cpu_ms | ms | 68400 | 68400 | 68400 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 226189312 | 226189312 | 226189312 | 1 |
