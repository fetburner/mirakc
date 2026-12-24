# A-prime (x86_64-small-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T13:41:13+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 18159 | 18159 | 18159 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 164999168 | 164999168 | 164999168 | 1 |
| idle | pss | bytes | 109601792 | 109601792 | 109601792 | 1 |
| idle | rss | bytes | 112087040 | 112087040 | 112087040 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.253 | 0.253 | 0.253 | 1 |
| program_by_id | latency p50 | ms | 0.108 | 0.108 | 0.108 | 1 |
| program_by_id | latency p95 | ms | 0.133 | 0.133 | 0.133 | 1 |
| program_by_id | latency p99 | ms | 0.151 | 0.151 | 0.151 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8317.397 | 8317.397 | 8317.397 | 1 |
| programs_all | cpu_ms | ms | 44980 | 44980 | 44980 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 59.115 | 59.115 | 59.115 | 1 |
| programs_all | latency p50 | ms | 46.07 | 46.07 | 46.07 | 1 |
| programs_all | latency p95 | ms | 49.112 | 49.112 | 49.112 | 1 |
| programs_all | latency p99 | ms | 52.658 | 52.658 | 52.658 | 1 |
| programs_all | logical_write_bytes | bytes | 20531872088 | 20531872088 | 20531872088 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.732 | 21.732 | 21.732 | 1 |
| programs_by_service | cpu_ms | ms | 580 | 580 | 580 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 4.806 | 4.806 | 4.806 | 1 |
| programs_by_service | latency p50 | ms | 0.723 | 0.723 | 0.723 | 1 |
| programs_by_service | latency p95 | ms | 0.784 | 0.784 | 0.784 | 1 |
| programs_by_service | latency p99 | ms | 0.828 | 0.828 | 0.828 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890571 | 310890571 | 310890571 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1340.81 | 1340.81 | 1340.81 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.325 | 0.325 | 0.325 | 1 |
| record_by_id | latency p50 | ms | 0.167 | 0.167 | 0.167 | 1 |
| record_by_id | latency p95 | ms | 0.204 | 0.204 | 0.204 | 1 |
| record_by_id | latency p99 | ms | 0.216 | 0.216 | 0.216 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5548.898 | 5548.898 | 5548.898 | 1 |
| records_list | cpu_ms | ms | 1190 | 1190 | 1190 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.663 | 1.663 | 1.663 | 1 |
| records_list | latency p50 | ms | 1.271 | 1.271 | 1.271 | 1 |
| records_list | latency p95 | ms | 1.444 | 1.444 | 1.444 | 1 |
| records_list | latency p99 | ms | 1.481 | 1.481 | 1.481 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 761.975 | 761.975 | 761.975 | 1 |
| schedule_add | cpu_ms | ms | 1450 | 1450 | 1450 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.356 | 9.356 | 9.356 | 1 |
| schedule_add | latency p50 | ms | 1.805 | 1.805 | 1.805 | 1 |
| schedule_add | latency p95 | ms | 8.172 | 8.172 | 8.172 | 1 |
| schedule_add | latency p99 | ms | 8.471 | 8.471 | 8.471 | 1 |
| schedule_add | logical_write_bytes | bytes | 1020235167 | 1020235167 | 1020235167 | 1 |
| schedule_add | physical_write_bytes | bytes | 1020764160 | 1020764160 | 1020764160 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 256.972 | 256.972 | 256.972 | 1 |
| schedule_delete | cpu_ms | ms | 1400 | 1400 | 1400 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 7.215 | 7.215 | 7.215 | 1 |
| schedule_delete | latency p50 | ms | 3.142 | 3.142 | 3.142 | 1 |
| schedule_delete | latency p95 | ms | 6.763 | 6.763 | 6.763 | 1 |
| schedule_delete | latency p99 | ms | 7.112 | 7.112 | 7.112 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1027213873 | 1027213873 | 1027213873 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1029357568 | 1029357568 | 1029357568 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 277.347 | 277.347 | 277.347 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.323 | 0.323 | 0.323 | 1 |
| schedules_list | latency p50 | ms | 0.144 | 0.144 | 0.144 | 1 |
| schedules_list | latency p95 | ms | 0.182 | 0.182 | 0.182 | 1 |
| schedules_list | latency p99 | ms | 0.197 | 0.197 | 0.197 | 1 |
| schedules_list | logical_write_bytes | bytes | 15654000 | 15654000 | 15654000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6172.36 | 6172.36 | 6172.36 | 1 |
| startup | data_ready max | ms | 432.93 | 432.93 | 432.93 | 1 |
| startup | data_ready p50 | ms | 421.897 | 421.897 | 421.897 | 1 |
| startup | http_ready max | ms | 62.384 | 62.384 | 62.384 | 1 |
| startup | http_ready p50 | ms | 51.006 | 51.006 | 51.006 | 1 |
| whole_run | cgroup_peak | bytes | 283795456 | 283795456 | 283795456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 55150 | 55150 | 55150 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 225406976 | 225406976 | 225406976 | 1 |
