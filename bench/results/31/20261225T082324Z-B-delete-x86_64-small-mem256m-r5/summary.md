# B-delete (x86_64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:23:25+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2969600 | 2969600 | 2969600 | 1 |
| idle | cgroup_current | bytes | 172376064 | 172376064 | 172376064 | 1 |
| idle | pss | bytes | 117206016 | 117206016 | 117206016 | 1 |
| idle | rss | bytes | 119701504 | 119701504 | 119701504 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.42 | 0.42 | 0.42 | 1 |
| program_by_id | latency p50 | ms | 0.142 | 0.142 | 0.142 | 1 |
| program_by_id | latency p95 | ms | 0.215 | 0.215 | 0.215 | 1 |
| program_by_id | latency p99 | ms | 0.245 | 0.245 | 0.245 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364495 | 1364495 | 1364495 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6105.548 | 6105.548 | 6105.548 | 1 |
| programs_all | cpu_ms | ms | 65290 | 65290 | 65290 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 85.414 | 85.414 | 85.414 | 1 |
| programs_all | latency p50 | ms | 60.922 | 60.922 | 60.922 | 1 |
| programs_all | latency p95 | ms | 76.595 | 76.595 | 76.595 | 1 |
| programs_all | latency p99 | ms | 80.707 | 80.707 | 80.707 | 1 |
| programs_all | logical_write_bytes | bytes | 20531859056 | 20531859056 | 20531859056 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.134 | 15.134 | 15.134 | 1 |
| programs_by_service | cpu_ms | ms | 780 | 780 | 780 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.933 | 1.933 | 1.933 | 1 |
| programs_by_service | latency p50 | ms | 0.919 | 0.919 | 0.919 | 1 |
| programs_by_service | latency p95 | ms | 1.109 | 1.109 | 1.109 | 1 |
| programs_by_service | latency p99 | ms | 1.183 | 1.183 | 1.183 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068411 | 311068411 | 311068411 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1048.435 | 1048.435 | 1048.435 | 1 |
| record_by_id | cpu_ms | ms | 150 | 150 | 150 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.431 | 0.431 | 0.431 | 1 |
| record_by_id | latency p50 | ms | 0.282 | 0.282 | 0.282 | 1 |
| record_by_id | latency p95 | ms | 0.337 | 0.337 | 0.337 | 1 |
| record_by_id | latency p99 | ms | 0.379 | 0.379 | 0.379 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484048 | 1484048 | 1484048 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3358.302 | 3358.302 | 3358.302 | 1 |
| records_list | cpu_ms | ms | 1060 | 1060 | 1060 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.668 | 1.668 | 1.668 | 1 |
| records_list | latency p50 | ms | 1.242 | 1.242 | 1.242 | 1 |
| records_list | latency p95 | ms | 1.335 | 1.335 | 1.335 | 1 |
| records_list | latency p99 | ms | 1.382 | 1.382 | 1.382 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 780.961 | 780.961 | 780.961 | 1 |
| schedule_add | cpu_ms | ms | 740 | 740 | 740 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.834 | 5.834 | 5.834 | 1 |
| schedule_add | latency p50 | ms | 2.155 | 2.155 | 2.155 | 1 |
| schedule_add | latency p95 | ms | 2.451 | 2.451 | 2.451 | 1 |
| schedule_add | latency p99 | ms | 3.915 | 3.915 | 3.915 | 1 |
| schedule_add | logical_write_bytes | bytes | 76280750 | 76280750 | 76280750 | 1 |
| schedule_add | physical_write_bytes | bytes | 82329600 | 82329600 | 82329600 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 447.4 | 447.4 | 447.4 | 1 |
| schedule_delete | cpu_ms | ms | 680 | 680 | 680 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.203 | 5.203 | 5.203 | 1 |
| schedule_delete | latency p50 | ms | 1.993 | 1.993 | 1.993 | 1 |
| schedule_delete | latency p95 | ms | 2.3 | 2.3 | 2.3 | 1 |
| schedule_delete | latency p99 | ms | 3.701 | 3.701 | 3.701 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70379588 | 70379588 | 70379588 | 1 |
| schedule_delete | physical_write_bytes | bytes | 78565376 | 78565376 | 78565376 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 480.516 | 480.516 | 480.516 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.356 | 0.356 | 0.356 | 1 |
| schedules_list | latency p50 | ms | 0.17 | 0.17 | 0.17 | 1 |
| schedules_list | latency p95 | ms | 0.195 | 0.195 | 0.195 | 1 |
| schedules_list | latency p99 | ms | 0.21 | 0.21 | 0.21 | 1 |
| schedules_list | logical_write_bytes | bytes | 15399000 | 15399000 | 15399000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 5439.9 | 5439.9 | 5439.9 | 1 |
| startup | data_ready max | ms | 1690.604 | 1690.604 | 1690.604 | 1 |
| startup | data_ready p50 | ms | 1468.96 | 1468.96 | 1468.96 | 1 |
| startup | http_ready max | ms | 1127.648 | 1127.648 | 1127.648 | 1 |
| startup | http_ready p50 | ms | 811.521 | 811.521 | 811.521 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 76330 | 76330 | 76330 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 214986752 | 214986752 | 214986752 | 1 |
