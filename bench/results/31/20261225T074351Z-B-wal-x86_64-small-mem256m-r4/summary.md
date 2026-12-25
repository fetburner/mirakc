# B-wal (x86_64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:43:51+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2945024 | 2945024 | 2945024 | 1 |
| idle | cgroup_current | bytes | 171069440 | 171069440 | 171069440 | 1 |
| idle | pss | bytes | 115314688 | 115314688 | 115314688 | 1 |
| idle | rss | bytes | 117833728 | 117833728 | 117833728 | 1 |
| program_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.348 | 0.348 | 0.348 | 1 |
| program_by_id | latency p50 | ms | 0.174 | 0.174 | 0.174 | 1 |
| program_by_id | latency p95 | ms | 0.21 | 0.21 | 0.21 | 1 |
| program_by_id | latency p99 | ms | 0.228 | 0.228 | 0.228 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373218 | 1373218 | 1373218 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 5308.206 | 5308.206 | 5308.206 | 1 |
| programs_all | cpu_ms | ms | 50000 | 50000 | 50000 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 63.262 | 63.262 | 63.262 | 1 |
| programs_all | latency p50 | ms | 49.211 | 49.211 | 49.211 | 1 |
| programs_all | latency p95 | ms | 57.807 | 57.807 | 57.807 | 1 |
| programs_all | latency p99 | ms | 61.57 | 61.57 | 61.57 | 1 |
| programs_all | logical_write_bytes | bytes | 20531868016 | 20531868016 | 20531868016 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.744 | 19.744 | 19.744 | 1 |
| programs_by_service | cpu_ms | ms | 610 | 610 | 610 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.914 | 0.914 | 0.914 | 1 |
| programs_by_service | latency p50 | ms | 0.757 | 0.757 | 0.757 | 1 |
| programs_by_service | latency p95 | ms | 0.853 | 0.853 | 0.853 | 1 |
| programs_by_service | latency p99 | ms | 0.89 | 0.89 | 0.89 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310922568 | 310922568 | 310922568 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1281.986 | 1281.986 | 1281.986 | 1 |
| record_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.46 | 0.46 | 0.46 | 1 |
| record_by_id | latency p50 | ms | 0.24 | 0.24 | 0.24 | 1 |
| record_by_id | latency p95 | ms | 0.309 | 0.309 | 0.309 | 1 |
| record_by_id | latency p99 | ms | 0.341 | 0.341 | 0.341 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484578 | 1484578 | 1484578 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3998.443 | 3998.443 | 3998.443 | 1 |
| records_list | cpu_ms | ms | 880 | 880 | 880 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.42 | 1.42 | 1.42 | 1 |
| records_list | latency p50 | ms | 1.016 | 1.016 | 1.016 | 1 |
| records_list | latency p95 | ms | 1.063 | 1.063 | 1.063 | 1 |
| records_list | latency p99 | ms | 1.121 | 1.121 | 1.121 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 975.133 | 975.133 | 975.133 | 1 |
| schedule_add | cpu_ms | ms | 360 | 360 | 360 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.46 | 5.46 | 5.46 | 1 |
| schedule_add | latency p50 | ms | 0.781 | 0.781 | 0.781 | 1 |
| schedule_add | latency p95 | ms | 0.928 | 0.928 | 0.928 | 1 |
| schedule_add | latency p99 | ms | 1.74 | 1.74 | 1.74 | 1 |
| schedule_add | logical_write_bytes | bytes | 46992868 | 46992868 | 46992868 | 1 |
| schedule_add | physical_write_bytes | bytes | 49696768 | 49696768 | 49696768 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1220.148 | 1220.148 | 1220.148 | 1 |
| schedule_delete | cpu_ms | ms | 310 | 310 | 310 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.898 | 4.898 | 4.898 | 1 |
| schedule_delete | latency p50 | ms | 0.651 | 0.651 | 0.651 | 1 |
| schedule_delete | latency p95 | ms | 0.803 | 0.803 | 0.803 | 1 |
| schedule_delete | latency p99 | ms | 1.103 | 1.103 | 1.103 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39855532 | 39855532 | 39855532 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44240896 | 44240896 | 44240896 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1471.303 | 1471.303 | 1471.303 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.518 | 0.518 | 0.518 | 1 |
| schedules_list | latency p50 | ms | 0.14 | 0.14 | 0.14 | 1 |
| schedules_list | latency p95 | ms | 0.249 | 0.249 | 0.249 | 1 |
| schedules_list | latency p99 | ms | 0.275 | 0.275 | 0.275 | 1 |
| schedules_list | logical_write_bytes | bytes | 13782000 | 13782000 | 13782000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 5795.483 | 5795.483 | 5795.483 | 1 |
| startup | data_ready max | ms | 1744.9 | 1744.9 | 1744.9 | 1 |
| startup | data_ready p50 | ms | 1145.846 | 1145.846 | 1145.846 | 1 |
| startup | http_ready max | ms | 1076.9 | 1076.9 | 1076.9 | 1 |
| startup | http_ready p50 | ms | 342.095 | 342.095 | 342.095 | 1 |
| whole_run | cgroup_peak | bytes | 262098944 | 262098944 | 262098944 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 210 | 210 | 210 | 1 |
| whole_run | cpu_ms | ms | 58190 | 58190 | 58190 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 203808768 | 203808768 | 203808768 | 1 |
