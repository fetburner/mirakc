# A (x86_64-small-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T07:04:15+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15747 | 15747 | 15747 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 168099840 | 168099840 | 168099840 | 1 |
| idle | pss | bytes | 112449536 | 112449536 | 112449536 | 1 |
| idle | rss | bytes | 114946048 | 114946048 | 114946048 | 1 |
| program_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.412 | 0.412 | 0.412 | 1 |
| program_by_id | latency p50 | ms | 0.185 | 0.185 | 0.185 | 1 |
| program_by_id | latency p95 | ms | 0.235 | 0.235 | 0.235 | 1 |
| program_by_id | latency p99 | ms | 0.257 | 0.257 | 0.257 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377323 | 1377323 | 1377323 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 5188.853 | 5188.853 | 5188.853 | 1 |
| programs_all | cpu_ms | ms | 68430 | 68430 | 68430 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 84.482 | 84.482 | 84.482 | 1 |
| programs_all | latency p50 | ms | 66.319 | 66.319 | 66.319 | 1 |
| programs_all | latency p95 | ms | 77.026 | 77.026 | 77.026 | 1 |
| programs_all | latency p99 | ms | 80.732 | 80.732 | 80.732 | 1 |
| programs_all | logical_write_bytes | bytes | 20531861528 | 20531861528 | 20531861528 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.423 | 14.423 | 14.423 | 1 |
| programs_by_service | cpu_ms | ms | 840 | 840 | 840 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 6.62 | 6.62 | 6.62 | 1 |
| programs_by_service | latency p50 | ms | 0.976 | 0.976 | 0.976 | 1 |
| programs_by_service | latency p95 | ms | 1.115 | 1.115 | 1.115 | 1 |
| programs_by_service | latency p99 | ms | 1.168 | 1.168 | 1.168 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310745848 | 310745848 | 310745848 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 986.858 | 986.858 | 986.858 | 1 |
| record_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.216 | 1.216 | 1.216 | 1 |
| record_by_id | latency p50 | ms | 0.237 | 0.237 | 0.237 | 1 |
| record_by_id | latency p95 | ms | 0.324 | 0.324 | 0.324 | 1 |
| record_by_id | latency p99 | ms | 0.378 | 0.378 | 0.378 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485275 | 1485275 | 1485275 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3769.884 | 3769.884 | 3769.884 | 1 |
| records_list | cpu_ms | ms | 5050 | 5050 | 5050 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 8.364 | 8.364 | 8.364 | 1 |
| records_list | latency p50 | ms | 5.248 | 5.248 | 5.248 | 1 |
| records_list | latency p95 | ms | 5.917 | 5.917 | 5.917 | 1 |
| records_list | latency p99 | ms | 6.569 | 6.569 | 6.569 | 1 |
| records_list | logical_write_bytes | bytes | 129047640 | 129047640 | 129047640 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 189.362 | 189.362 | 189.362 | 1 |
| schedule_add | cpu_ms | ms | 1980 | 1980 | 1980 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 11.405 | 11.405 | 11.405 | 1 |
| schedule_add | latency p50 | ms | 5.938 | 5.938 | 5.938 | 1 |
| schedule_add | latency p95 | ms | 9.976 | 9.976 | 9.976 | 1 |
| schedule_add | latency p99 | ms | 10.958 | 10.958 | 10.958 | 1 |
| schedule_add | logical_write_bytes | bytes | 1016586502 | 1016586502 | 1016586502 | 1 |
| schedule_add | physical_write_bytes | bytes | 1017053184 | 1017053184 | 1017053184 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 168.856 | 168.856 | 168.856 | 1 |
| schedule_delete | cpu_ms | ms | 2030 | 2030 | 2030 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 63.653 | 63.653 | 63.653 | 1 |
| schedule_delete | latency p50 | ms | 5.026 | 5.026 | 5.026 | 1 |
| schedule_delete | latency p95 | ms | 10.077 | 10.077 | 10.077 | 1 |
| schedule_delete | latency p99 | ms | 11.04 | 11.04 | 11.04 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1023451686 | 1023451686 | 1023451686 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1025523712 | 1025523712 | 1025523712 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 179.228 | 179.228 | 179.228 | 1 |
| schedules_list | cpu_ms | ms | 100 | 100 | 100 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.443 | 0.443 | 0.443 | 1 |
| schedules_list | latency p50 | ms | 0.185 | 0.185 | 0.185 | 1 |
| schedules_list | latency p95 | ms | 0.294 | 0.294 | 0.294 | 1 |
| schedules_list | latency p99 | ms | 0.316 | 0.316 | 0.316 | 1 |
| schedules_list | logical_write_bytes | bytes | 13142000 | 13142000 | 13142000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4376.268 | 4376.268 | 4376.268 | 1 |
| startup | data_ready max | ms | 1486.195 | 1486.195 | 1486.195 | 1 |
| startup | data_ready p50 | ms | 1127.654 | 1127.654 | 1127.654 | 1 |
| startup | http_ready max | ms | 495.179 | 495.179 | 495.179 | 1 |
| startup | http_ready p50 | ms | 132.266 | 132.266 | 132.266 | 1 |
| whole_run | cgroup_peak | bytes | 270618624 | 270618624 | 270618624 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 86710 | 86710 | 86710 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 212299776 | 212299776 | 212299776 | 1 |
