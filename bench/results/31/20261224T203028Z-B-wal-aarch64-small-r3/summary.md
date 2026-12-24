# B-wal (aarch64-small-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:30:28+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2928640 | 2928640 | 2928640 | 1 |
| idle | cgroup_current | bytes | 170106880 | 170106880 | 170106880 | 1 |
| idle | pss | bytes | 115459072 | 115459072 | 115459072 | 1 |
| idle | rss | bytes | 117186560 | 117186560 | 117186560 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.482 | 0.482 | 0.482 | 1 |
| program_by_id | latency p50 | ms | 0.316 | 0.316 | 0.316 | 1 |
| program_by_id | latency p95 | ms | 0.351 | 0.351 | 0.351 | 1 |
| program_by_id | latency p99 | ms | 0.37 | 0.37 | 0.37 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393408 | 1393408 | 1393408 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2934.69 | 2934.69 | 2934.69 | 1 |
| programs_all | cpu_ms | ms | 54650 | 54650 | 54650 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 73.505 | 73.505 | 73.505 | 1 |
| programs_all | latency p50 | ms | 52.031 | 52.031 | 52.031 | 1 |
| programs_all | latency p95 | ms | 58.383 | 58.383 | 58.383 | 1 |
| programs_all | latency p99 | ms | 60.613 | 60.613 | 60.613 | 1 |
| programs_all | logical_write_bytes | bytes | 20531747600 | 20531747600 | 20531747600 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.051 | 19.051 | 19.051 | 1 |
| programs_by_service | cpu_ms | ms | 860 | 860 | 860 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.118 | 2.118 | 2.118 | 1 |
| programs_by_service | latency p50 | ms | 1.055 | 1.055 | 1.055 | 1 |
| programs_by_service | latency p95 | ms | 1.213 | 1.213 | 1.213 | 1 |
| programs_by_service | latency p99 | ms | 1.259 | 1.259 | 1.259 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310853652 | 310853652 | 310853652 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 906.542 | 906.542 | 906.542 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.561 | 0.561 | 0.561 | 1 |
| record_by_id | latency p50 | ms | 0.392 | 0.392 | 0.392 | 1 |
| record_by_id | latency p95 | ms | 0.458 | 0.458 | 0.458 | 1 |
| record_by_id | latency p99 | ms | 0.503 | 0.503 | 0.503 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480466 | 1480466 | 1480466 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2367.271 | 2367.271 | 2367.271 | 1 |
| records_list | cpu_ms | ms | 1200 | 1200 | 1200 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.569 | 1.569 | 1.569 | 1 |
| records_list | latency p50 | ms | 1.396 | 1.396 | 1.396 | 1 |
| records_list | latency p95 | ms | 1.491 | 1.491 | 1.491 | 1 |
| records_list | latency p99 | ms | 1.522 | 1.522 | 1.522 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 700.094 | 700.094 | 700.094 | 1 |
| schedule_add | cpu_ms | ms | 520 | 520 | 520 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.384 | 5.384 | 5.384 | 1 |
| schedule_add | latency p50 | ms | 0.911 | 0.911 | 0.911 | 1 |
| schedule_add | latency p95 | ms | 1.075 | 1.075 | 1.075 | 1 |
| schedule_add | latency p99 | ms | 2.009 | 2.009 | 2.009 | 1 |
| schedule_add | logical_write_bytes | bytes | 46615749 | 46615749 | 46615749 | 1 |
| schedule_add | physical_write_bytes | bytes | 49307648 | 49307648 | 49307648 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1030.137 | 1030.137 | 1030.137 | 1 |
| schedule_delete | cpu_ms | ms | 460 | 460 | 460 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.544 | 4.544 | 4.544 | 1 |
| schedule_delete | latency p50 | ms | 0.779 | 0.779 | 0.779 | 1 |
| schedule_delete | latency p95 | ms | 0.942 | 0.942 | 0.942 | 1 |
| schedule_delete | latency p99 | ms | 1.323 | 1.323 | 1.323 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39912676 | 39912676 | 39912676 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44290048 | 44290048 | 44290048 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1213.258 | 1213.258 | 1213.258 | 1 |
| schedules_list | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.569 | 0.569 | 0.569 | 1 |
| schedules_list | latency p50 | ms | 0.363 | 0.363 | 0.363 | 1 |
| schedules_list | latency p95 | ms | 0.401 | 0.401 | 0.401 | 1 |
| schedules_list | latency p99 | ms | 0.415 | 0.415 | 0.415 | 1 |
| schedules_list | logical_write_bytes | bytes | 12426000 | 12426000 | 12426000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2569.321 | 2569.321 | 2569.321 | 1 |
| startup | data_ready max | ms | 1410.653 | 1410.653 | 1410.653 | 1 |
| startup | data_ready p50 | ms | 761.145 | 761.145 | 761.145 | 1 |
| startup | http_ready max | ms | 740.253 | 740.253 | 740.253 | 1 |
| startup | http_ready p50 | ms | 132.78 | 132.78 | 132.78 | 1 |
| whole_run | cgroup_peak | bytes | 288444416 | 288444416 | 288444416 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 64510 | 64510 | 64510 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 230440960 | 230440960 | 230440960 | 1 |
