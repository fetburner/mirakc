# A-prime (aarch64-small-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:28:20+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15100 | 15100 | 15100 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 169820160 | 169820160 | 169820160 | 1 |
| idle | pss | bytes | 114572288 | 114572288 | 114572288 | 1 |
| idle | rss | bytes | 116248576 | 116248576 | 116248576 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.364 | 0.364 | 0.364 | 1 |
| program_by_id | latency p50 | ms | 0.3 | 0.3 | 0.3 | 1 |
| program_by_id | latency p95 | ms | 0.328 | 0.328 | 0.328 | 1 |
| program_by_id | latency p99 | ms | 0.341 | 0.341 | 0.341 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393184 | 1393184 | 1393184 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3081.653 | 3081.653 | 3081.653 | 1 |
| programs_all | cpu_ms | ms | 54680 | 54680 | 54680 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 66.873 | 66.873 | 66.873 | 1 |
| programs_all | latency p50 | ms | 51.631 | 51.631 | 51.631 | 1 |
| programs_all | latency p95 | ms | 58.687 | 58.687 | 58.687 | 1 |
| programs_all | latency p99 | ms | 61.8 | 61.8 | 61.8 | 1 |
| programs_all | logical_write_bytes | bytes | 20531745648 | 20531745648 | 20531745648 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.168 | 19.168 | 19.168 | 1 |
| programs_by_service | cpu_ms | ms | 800 | 800 | 800 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.257 | 1.257 | 1.257 | 1 |
| programs_by_service | latency p50 | ms | 1.013 | 1.013 | 1.013 | 1 |
| programs_by_service | latency p95 | ms | 1.149 | 1.149 | 1.149 | 1 |
| programs_by_service | latency p99 | ms | 1.208 | 1.208 | 1.208 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310827684 | 310827684 | 310827684 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 952.054 | 952.054 | 952.054 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.499 | 0.499 | 0.499 | 1 |
| record_by_id | latency p50 | ms | 0.375 | 0.375 | 0.375 | 1 |
| record_by_id | latency p95 | ms | 0.443 | 0.443 | 0.443 | 1 |
| record_by_id | latency p99 | ms | 0.46 | 0.46 | 0.46 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480298 | 1480298 | 1480298 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2444.205 | 2444.205 | 2444.205 | 1 |
| records_list | cpu_ms | ms | 1730 | 1730 | 1730 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.885 | 2.885 | 2.885 | 1 |
| records_list | latency p50 | ms | 1.923 | 1.923 | 1.923 | 1 |
| records_list | latency p95 | ms | 2.063 | 2.063 | 2.063 | 1 |
| records_list | latency p99 | ms | 2.121 | 2.121 | 2.121 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 510.06 | 510.06 | 510.06 | 1 |
| schedule_add | cpu_ms | ms | 2120 | 2120 | 2120 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.458 | 9.458 | 9.458 | 1 |
| schedule_add | latency p50 | ms | 4.416 | 4.416 | 4.416 | 1 |
| schedule_add | latency p95 | ms | 8.005 | 8.005 | 8.005 | 1 |
| schedule_add | latency p99 | ms | 8.932 | 8.932 | 8.932 | 1 |
| schedule_add | logical_write_bytes | bytes | 1005481571 | 1005481571 | 1005481571 | 1 |
| schedule_add | physical_write_bytes | bytes | 1005977600 | 1005977600 | 1005977600 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 210.512 | 210.512 | 210.512 | 1 |
| schedule_delete | cpu_ms | ms | 2120 | 2120 | 2120 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.179 | 10.179 | 10.179 | 1 |
| schedule_delete | latency p50 | ms | 4 | 4 | 4 | 1 |
| schedule_delete | latency p95 | ms | 7.97 | 7.97 | 7.97 | 1 |
| schedule_delete | latency p99 | ms | 8.917 | 8.917 | 8.917 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1012006996 | 1012006996 | 1012006996 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1014104064 | 1014104064 | 1014104064 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 227.042 | 227.042 | 227.042 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.435 | 0.435 | 0.435 | 1 |
| schedules_list | latency p50 | ms | 0.347 | 0.347 | 0.347 | 1 |
| schedules_list | latency p95 | ms | 0.377 | 0.377 | 0.377 | 1 |
| schedules_list | latency p99 | ms | 0.388 | 0.388 | 0.388 | 1 |
| schedules_list | logical_write_bytes | bytes | 12426000 | 12426000 | 12426000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2689.309 | 2689.309 | 2689.309 | 1 |
| startup | data_ready max | ms | 1327.232 | 1327.232 | 1327.232 | 1 |
| startup | data_ready p50 | ms | 673.576 | 673.576 | 673.576 | 1 |
| startup | http_ready max | ms | 518.384 | 518.384 | 518.384 | 1 |
| startup | http_ready p50 | ms | 58.321 | 58.321 | 58.321 | 1 |
| whole_run | cgroup_peak | bytes | 279408640 | 279408640 | 279408640 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 68400 | 68400 | 68400 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 223240192 | 223240192 | 223240192 | 1 |
