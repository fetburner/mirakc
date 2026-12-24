# B-wal (aarch64-small-r2)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:33:10+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2928640 | 2928640 | 2928640 | 1 |
| idle | cgroup_current | bytes | 169771008 | 169771008 | 169771008 | 1 |
| idle | pss | bytes | 115151872 | 115151872 | 115151872 | 1 |
| idle | rss | bytes | 116891648 | 116891648 | 116891648 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.511 | 0.511 | 0.511 | 1 |
| program_by_id | latency p50 | ms | 0.308 | 0.308 | 0.308 | 1 |
| program_by_id | latency p95 | ms | 0.34 | 0.34 | 0.34 | 1 |
| program_by_id | latency p99 | ms | 0.362 | 0.362 | 0.362 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393408 | 1393408 | 1393408 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3007.827 | 3007.827 | 3007.827 | 1 |
| programs_all | cpu_ms | ms | 58230 | 58230 | 58230 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 70.751 | 70.751 | 70.751 | 1 |
| programs_all | latency p50 | ms | 55.519 | 55.519 | 55.519 | 1 |
| programs_all | latency p95 | ms | 62.694 | 62.694 | 62.694 | 1 |
| programs_all | latency p99 | ms | 65.489 | 65.489 | 65.489 | 1 |
| programs_all | logical_write_bytes | bytes | 20531724016 | 20531724016 | 20531724016 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.923 | 17.923 | 17.923 | 1 |
| programs_by_service | cpu_ms | ms | 890 | 890 | 890 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.443 | 3.443 | 3.443 | 1 |
| programs_by_service | latency p50 | ms | 1.019 | 1.019 | 1.019 | 1 |
| programs_by_service | latency p95 | ms | 1.352 | 1.352 | 1.352 | 1 |
| programs_by_service | latency p99 | ms | 1.416 | 1.416 | 1.416 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310853660 | 310853660 | 310853660 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 893.777 | 893.777 | 893.777 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.916 | 0.916 | 0.916 | 1 |
| record_by_id | latency p50 | ms | 0.413 | 0.413 | 0.413 | 1 |
| record_by_id | latency p95 | ms | 0.515 | 0.515 | 0.515 | 1 |
| record_by_id | latency p99 | ms | 0.538 | 0.538 | 0.538 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480466 | 1480466 | 1480466 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2220.582 | 2220.582 | 2220.582 | 1 |
| records_list | cpu_ms | ms | 1220 | 1220 | 1220 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.633 | 1.633 | 1.633 | 1 |
| records_list | latency p50 | ms | 1.38 | 1.38 | 1.38 | 1 |
| records_list | latency p95 | ms | 1.515 | 1.515 | 1.515 | 1 |
| records_list | latency p99 | ms | 1.559 | 1.559 | 1.559 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 698.509 | 698.509 | 698.509 | 1 |
| schedule_add | cpu_ms | ms | 600 | 600 | 600 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.729 | 5.729 | 5.729 | 1 |
| schedule_add | latency p50 | ms | 1.007 | 1.007 | 1.007 | 1 |
| schedule_add | latency p95 | ms | 1.235 | 1.235 | 1.235 | 1 |
| schedule_add | latency p99 | ms | 2.195 | 2.195 | 2.195 | 1 |
| schedule_add | logical_write_bytes | bytes | 46615909 | 46615909 | 46615909 | 1 |
| schedule_add | physical_write_bytes | bytes | 49307648 | 49307648 | 49307648 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 913.271 | 913.271 | 913.271 | 1 |
| schedule_delete | cpu_ms | ms | 530 | 530 | 530 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.745 | 4.745 | 4.745 | 1 |
| schedule_delete | latency p50 | ms | 0.937 | 0.937 | 0.937 | 1 |
| schedule_delete | latency p95 | ms | 1.123 | 1.123 | 1.123 | 1 |
| schedule_delete | latency p99 | ms | 1.714 | 1.714 | 1.714 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39912796 | 39912796 | 39912796 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44290048 | 44290048 | 44290048 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 993.706 | 993.706 | 993.706 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.522 | 0.522 | 0.522 | 1 |
| schedules_list | latency p50 | ms | 0.342 | 0.342 | 0.342 | 1 |
| schedules_list | latency p95 | ms | 0.376 | 0.376 | 0.376 | 1 |
| schedules_list | latency p99 | ms | 0.389 | 0.389 | 0.389 | 1 |
| schedules_list | logical_write_bytes | bytes | 12426000 | 12426000 | 12426000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2734.961 | 2734.961 | 2734.961 | 1 |
| startup | data_ready max | ms | 1274.287 | 1274.287 | 1274.287 | 1 |
| startup | data_ready p50 | ms | 868.797 | 868.797 | 868.797 | 1 |
| startup | http_ready max | ms | 473.391 | 473.391 | 473.391 | 1 |
| startup | http_ready p50 | ms | 208.357 | 208.357 | 208.357 | 1 |
| whole_run | cgroup_peak | bytes | 300036096 | 300036096 | 300036096 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 290 | 290 | 290 | 1 |
| whole_run | cpu_ms | ms | 68660 | 68660 | 68660 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 241795072 | 241795072 | 241795072 | 1 |
