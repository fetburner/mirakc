# B-delete (x86_64-small-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:22:50+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2949120 | 2949120 | 2949120 | 1 |
| idle | cgroup_current | bytes | 175665152 | 175665152 | 175665152 | 1 |
| idle | pss | bytes | 120382464 | 120382464 | 120382464 | 1 |
| idle | rss | bytes | 122941440 | 122941440 | 122941440 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.522 | 0.522 | 0.522 | 1 |
| program_by_id | latency p50 | ms | 0.11 | 0.11 | 0.11 | 1 |
| program_by_id | latency p95 | ms | 0.143 | 0.143 | 0.143 | 1 |
| program_by_id | latency p99 | ms | 0.165 | 0.165 | 0.165 | 1 |
| program_by_id | logical_write_bytes | bytes | 1391074 | 1391074 | 1391074 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8062.679 | 8062.679 | 8062.679 | 1 |
| programs_all | cpu_ms | ms | 54110 | 54110 | 54110 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 70.656 | 70.656 | 70.656 | 1 |
| programs_all | latency p50 | ms | 51.874 | 51.874 | 51.874 | 1 |
| programs_all | latency p95 | ms | 64.664 | 64.664 | 64.664 | 1 |
| programs_all | latency p99 | ms | 67.029 | 67.029 | 67.029 | 1 |
| programs_all | logical_write_bytes | bytes | 20531869824 | 20531869824 | 20531869824 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.125 | 18.125 | 18.125 | 1 |
| programs_by_service | cpu_ms | ms | 610 | 610 | 610 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 9.327 | 9.327 | 9.327 | 1 |
| programs_by_service | latency p50 | ms | 0.725 | 0.725 | 0.725 | 1 |
| programs_by_service | latency p95 | ms | 0.836 | 0.836 | 0.836 | 1 |
| programs_by_service | latency p99 | ms | 0.881 | 0.881 | 0.881 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310885240 | 310885240 | 310885240 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1320.119 | 1320.119 | 1320.119 | 1 |
| record_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.463 | 0.463 | 0.463 | 1 |
| record_by_id | latency p50 | ms | 0.179 | 0.179 | 0.179 | 1 |
| record_by_id | latency p95 | ms | 0.23 | 0.23 | 0.23 | 1 |
| record_by_id | latency p99 | ms | 0.278 | 0.278 | 0.278 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480271 | 1480271 | 1480271 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5196.372 | 5196.372 | 5196.372 | 1 |
| records_list | cpu_ms | ms | 850 | 850 | 850 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.281 | 1.281 | 1.281 | 1 |
| records_list | latency p50 | ms | 1.015 | 1.015 | 1.015 | 1 |
| records_list | latency p95 | ms | 1.056 | 1.056 | 1.056 | 1 |
| records_list | latency p99 | ms | 1.1 | 1.1 | 1.1 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 979.399 | 979.399 | 979.399 | 1 |
| schedule_add | cpu_ms | ms | 510 | 510 | 510 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.791 | 2.791 | 2.791 | 1 |
| schedule_add | latency p50 | ms | 1.174 | 1.174 | 1.174 | 1 |
| schedule_add | latency p95 | ms | 1.418 | 1.418 | 1.418 | 1 |
| schedule_add | latency p99 | ms | 1.497 | 1.497 | 1.497 | 1 |
| schedule_add | logical_write_bytes | bytes | 76549006 | 76549006 | 76549006 | 1 |
| schedule_add | physical_write_bytes | bytes | 85344256 | 85344256 | 85344256 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 824.886 | 824.886 | 824.886 | 1 |
| schedule_delete | cpu_ms | ms | 470 | 470 | 470 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 2.447 | 2.447 | 2.447 | 1 |
| schedule_delete | latency p50 | ms | 0.896 | 0.896 | 0.896 | 1 |
| schedule_delete | latency p95 | ms | 1.025 | 1.025 | 1.025 | 1 |
| schedule_delete | latency p99 | ms | 1.083 | 1.083 | 1.083 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70601004 | 70601004 | 70601004 | 1 |
| schedule_delete | physical_write_bytes | bytes | 81092608 | 81092608 | 81092608 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1088.785 | 1088.785 | 1088.785 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.327 | 0.327 | 0.327 | 1 |
| schedules_list | latency p50 | ms | 0.135 | 0.135 | 0.135 | 1 |
| schedules_list | latency p95 | ms | 0.163 | 0.163 | 0.163 | 1 |
| schedules_list | latency p99 | ms | 0.183 | 0.183 | 0.183 | 1 |
| schedules_list | logical_write_bytes | bytes | 15172000 | 15172000 | 15172000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6840.974 | 6840.974 | 6840.974 | 1 |
| startup | data_ready max | ms | 443.773 | 443.773 | 443.773 | 1 |
| startup | data_ready p50 | ms | 438.585 | 438.585 | 438.585 | 1 |
| startup | http_ready max | ms | 78.25 | 78.25 | 78.25 | 1 |
| startup | http_ready p50 | ms | 67.412 | 67.412 | 67.412 | 1 |
| whole_run | cgroup_peak | bytes | 267083776 | 267083776 | 267083776 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 62650 | 62650 | 62650 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 209219584 | 209219584 | 209219584 | 1 |
