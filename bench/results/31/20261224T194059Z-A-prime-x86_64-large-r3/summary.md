# A-prime (x86_64-large-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T19:41:00+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1623528 | 1623528 | 1623528 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 295641088 | 295641088 | 295641088 | 1 |
| idle | pss | bytes | 153765888 | 153765888 | 153765888 | 1 |
| idle | rss | bytes | 156262400 | 156262400 | 156262400 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.821 | 0.821 | 0.821 | 1 |
| program_by_id | latency p50 | ms | 0.106 | 0.106 | 0.106 | 1 |
| program_by_id | latency p95 | ms | 0.142 | 0.142 | 0.142 | 1 |
| program_by_id | latency p99 | ms | 0.167 | 0.167 | 0.167 | 1 |
| program_by_id | logical_write_bytes | bytes | 1372525 | 1372525 | 1372525 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8223.131 | 8223.131 | 8223.131 | 1 |
| programs_all | cpu_ms | ms | 48650 | 48650 | 48650 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 66.959 | 66.959 | 66.959 | 1 |
| programs_all | latency p50 | ms | 47.808 | 47.808 | 47.808 | 1 |
| programs_all | latency p95 | ms | 62.002 | 62.002 | 62.002 | 1 |
| programs_all | latency p99 | ms | 64.196 | 64.196 | 64.196 | 1 |
| programs_all | logical_write_bytes | bytes | 20531872704 | 20531872704 | 20531872704 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.782 | 19.782 | 19.782 | 1 |
| programs_by_service | cpu_ms | ms | 570 | 570 | 570 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.758 | 2.758 | 2.758 | 1 |
| programs_by_service | latency p50 | ms | 0.696 | 0.696 | 0.696 | 1 |
| programs_by_service | latency p95 | ms | 0.773 | 0.773 | 0.773 | 1 |
| programs_by_service | latency p99 | ms | 0.801 | 0.801 | 0.801 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310889401 | 310889401 | 310889401 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1396.16 | 1396.16 | 1396.16 | 1 |
| record_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.395 | 0.395 | 0.395 | 1 |
| record_by_id | latency p50 | ms | 0.165 | 0.165 | 0.165 | 1 |
| record_by_id | latency p95 | ms | 0.21 | 0.21 | 0.21 | 1 |
| record_by_id | latency p99 | ms | 0.238 | 0.238 | 0.238 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473572 | 1473572 | 1473572 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5525.924 | 5525.924 | 5525.924 | 1 |
| records_list | cpu_ms | ms | 114920 | 114920 | 114920 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 124.624 | 124.624 | 124.624 | 1 |
| records_list | latency p50 | ms | 116.129 | 116.129 | 116.129 | 1 |
| records_list | latency p95 | ms | 122.38 | 122.38 | 122.38 | 1 |
| records_list | latency p99 | ms | 123.467 | 123.467 | 123.467 | 1 |
| records_list | logical_write_bytes | bytes | 12773830000 | 12773830000 | 12773830000 | 1 |
| records_list | physical_write_bytes | bytes | 30199808 | 30199808 | 30199808 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 8.593 | 8.593 | 8.593 | 1 |
| schedule_add | cpu_ms | ms | 3310 | 3310 | 3310 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 16.233 | 16.233 | 16.233 | 1 |
| schedule_add | latency p50 | ms | 11.858 | 11.858 | 11.858 | 1 |
| schedule_add | latency p95 | ms | 15.258 | 15.258 | 15.258 | 1 |
| schedule_add | latency p99 | ms | 15.746 | 15.746 | 15.746 | 1 |
| schedule_add | logical_write_bytes | bytes | 2606015196 | 2606015196 | 2606015196 | 1 |
| schedule_add | physical_write_bytes | bytes | 2606534656 | 2606534656 | 2606534656 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 90.626 | 90.626 | 90.626 | 1 |
| schedule_delete | cpu_ms | ms | 3440 | 3440 | 3440 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 15.482 | 15.482 | 15.482 | 1 |
| schedule_delete | latency p50 | ms | 10.833 | 10.833 | 10.833 | 1 |
| schedule_delete | latency p95 | ms | 14.52 | 14.52 | 14.52 | 1 |
| schedule_delete | latency p99 | ms | 14.858 | 14.858 | 14.858 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2773653950 | 2773653950 | 2773653950 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2775773184 | 2775773184 | 2775773184 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 93.912 | 93.912 | 93.912 | 1 |
| schedules_list | cpu_ms | ms | 2630 | 2630 | 2630 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 3.955 | 3.955 | 3.955 | 1 |
| schedules_list | latency p50 | ms | 3.027 | 3.027 | 3.027 | 1 |
| schedules_list | latency p95 | ms | 3.082 | 3.082 | 3.082 | 1 |
| schedules_list | latency p99 | ms | 3.132 | 3.132 | 3.132 | 1 |
| schedules_list | logical_write_bytes | bytes | 1304026000 | 1304026000 | 1304026000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 327.745 | 327.745 | 327.745 | 1 |
| startup | data_ready max | ms | 1858.705 | 1858.705 | 1858.705 | 1 |
| startup | data_ready p50 | ms | 1796.116 | 1796.116 | 1796.116 | 1 |
| startup | http_ready max | ms | 57.132 | 57.132 | 57.132 | 1 |
| startup | http_ready p50 | ms | 51.001 | 51.001 | 51.001 | 1 |
| whole_run | cgroup_peak | bytes | 417808384 | 417808384 | 417808384 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 192380 | 192380 | 192380 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 272830464 | 272830464 | 272830464 | 1 |
