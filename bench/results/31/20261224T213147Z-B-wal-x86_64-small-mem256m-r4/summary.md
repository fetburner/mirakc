# B-wal (x86_64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:31:47+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2920448 | 2920448 | 2920448 | 1 |
| idle | cgroup_current | bytes | 163930112 | 163930112 | 163930112 | 1 |
| idle | pss | bytes | 108344320 | 108344320 | 108344320 | 1 |
| idle | rss | bytes | 110845952 | 110845952 | 110845952 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.502 | 0.502 | 0.502 | 1 |
| program_by_id | latency p50 | ms | 0.14 | 0.14 | 0.14 | 1 |
| program_by_id | latency p95 | ms | 0.216 | 0.216 | 0.216 | 1 |
| program_by_id | latency p99 | ms | 0.252 | 0.252 | 0.252 | 1 |
| program_by_id | logical_write_bytes | bytes | 1383568 | 1383568 | 1383568 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6101.047 | 6101.047 | 6101.047 | 1 |
| programs_all | cpu_ms | ms | 65260 | 65260 | 65260 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 83.847 | 83.847 | 83.847 | 1 |
| programs_all | latency p50 | ms | 61.04 | 61.04 | 61.04 | 1 |
| programs_all | latency p95 | ms | 76.76 | 76.76 | 76.76 | 1 |
| programs_all | latency p99 | ms | 80.865 | 80.865 | 80.865 | 1 |
| programs_all | logical_write_bytes | bytes | 20531857552 | 20531857552 | 20531857552 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.145 | 15.145 | 15.145 | 1 |
| programs_by_service | cpu_ms | ms | 780 | 780 | 780 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.117 | 1.117 | 1.117 | 1 |
| programs_by_service | latency p50 | ms | 0.941 | 0.941 | 0.941 | 1 |
| programs_by_service | latency p95 | ms | 1.047 | 1.047 | 1.047 | 1 |
| programs_by_service | latency p99 | ms | 1.085 | 1.085 | 1.085 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310808280 | 310808280 | 310808280 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1038.574 | 1038.574 | 1038.574 | 1 |
| record_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.511 | 0.511 | 0.511 | 1 |
| record_by_id | latency p50 | ms | 0.238 | 0.238 | 0.238 | 1 |
| record_by_id | latency p95 | ms | 0.351 | 0.351 | 0.351 | 1 |
| record_by_id | latency p99 | ms | 0.391 | 0.391 | 0.391 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483359 | 1483359 | 1483359 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3713.21 | 3713.21 | 3713.21 | 1 |
| records_list | cpu_ms | ms | 1050 | 1050 | 1050 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.682 | 1.682 | 1.682 | 1 |
| records_list | latency p50 | ms | 1.214 | 1.214 | 1.214 | 1 |
| records_list | latency p95 | ms | 1.335 | 1.335 | 1.335 | 1 |
| records_list | latency p99 | ms | 1.389 | 1.389 | 1.389 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 795.01 | 795.01 | 795.01 | 1 |
| schedule_add | cpu_ms | ms | 480 | 480 | 480 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 3.543 | 3.543 | 3.543 | 1 |
| schedule_add | latency p50 | ms | 0.96 | 0.96 | 0.96 | 1 |
| schedule_add | latency p95 | ms | 1.093 | 1.093 | 1.093 | 1 |
| schedule_add | latency p99 | ms | 1.497 | 1.497 | 1.497 | 1 |
| schedule_add | logical_write_bytes | bytes | 47080873 | 47080873 | 47080873 | 1 |
| schedule_add | physical_write_bytes | bytes | 49786880 | 49786880 | 49786880 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 999.025 | 999.025 | 999.025 | 1 |
| schedule_delete | cpu_ms | ms | 430 | 430 | 430 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 3.763 | 3.763 | 3.763 | 1 |
| schedule_delete | latency p50 | ms | 0.838 | 0.838 | 0.838 | 1 |
| schedule_delete | latency p95 | ms | 0.969 | 0.969 | 0.969 | 1 |
| schedule_delete | latency p99 | ms | 1.326 | 1.326 | 1.326 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39833788 | 39833788 | 39833788 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44224512 | 44224512 | 44224512 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1149.766 | 1149.766 | 1149.766 | 1 |
| schedules_list | cpu_ms | ms | 120 | 120 | 120 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.428 | 0.428 | 0.428 | 1 |
| schedules_list | latency p50 | ms | 0.259 | 0.259 | 0.259 | 1 |
| schedules_list | latency p95 | ms | 0.295 | 0.295 | 0.295 | 1 |
| schedules_list | latency p99 | ms | 0.311 | 0.311 | 0.311 | 1 |
| schedules_list | logical_write_bytes | bytes | 15120000 | 15120000 | 15120000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3575.216 | 3575.216 | 3575.216 | 1 |
| startup | data_ready max | ms | 548.984 | 548.984 | 548.984 | 1 |
| startup | data_ready p50 | ms | 544.054 | 544.054 | 544.054 | 1 |
| startup | http_ready max | ms | 84.29 | 84.29 | 84.29 | 1 |
| startup | http_ready p50 | ms | 75.353 | 75.353 | 75.353 | 1 |
| whole_run | cgroup_peak | bytes | 260370432 | 260370432 | 260370432 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 75750 | 75750 | 75750 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 201977856 | 201977856 | 201977856 | 1 |
