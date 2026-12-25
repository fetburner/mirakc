# A (aarch64-small-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:48:15+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15382 | 15382 | 15382 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 172052480 | 172052480 | 172052480 | 1 |
| idle | pss | bytes | 116820992 | 116820992 | 116820992 | 1 |
| idle | rss | bytes | 118497280 | 118497280 | 118497280 | 1 |
| program_by_id | cpu_ms | ms | 20 | 20 | 20 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.209 | 0.209 | 0.209 | 1 |
| program_by_id | latency p50 | ms | 0.078 | 0.078 | 0.078 | 1 |
| program_by_id | latency p95 | ms | 0.084 | 0.084 | 0.084 | 1 |
| program_by_id | latency p99 | ms | 0.098 | 0.098 | 0.098 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377243 | 1377243 | 1377243 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11899.013 | 11899.013 | 11899.013 | 1 |
| programs_all | cpu_ms | ms | 58880 | 58880 | 58880 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 161.197 | 161.197 | 161.197 | 1 |
| programs_all | latency p50 | ms | 52.724 | 52.724 | 52.724 | 1 |
| programs_all | latency p95 | ms | 102.682 | 102.682 | 102.682 | 1 |
| programs_all | latency p99 | ms | 128.196 | 128.196 | 128.196 | 1 |
| programs_all | logical_write_bytes | bytes | 20531718168 | 20531718168 | 20531718168 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.473 | 17.473 | 17.473 | 1 |
| programs_by_service | cpu_ms | ms | 520 | 520 | 520 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.895 | 0.895 | 0.895 | 1 |
| programs_by_service | latency p50 | ms | 0.566 | 0.566 | 0.566 | 1 |
| programs_by_service | latency p95 | ms | 0.645 | 0.645 | 0.645 | 1 |
| programs_by_service | latency p99 | ms | 0.694 | 0.694 | 0.694 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310734442 | 310734442 | 310734442 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1734.004 | 1734.004 | 1734.004 | 1 |
| record_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.207 | 0.207 | 0.207 | 1 |
| record_by_id | latency p50 | ms | 0.117 | 0.117 | 0.117 | 1 |
| record_by_id | latency p95 | ms | 0.129 | 0.129 | 0.129 | 1 |
| record_by_id | latency p99 | ms | 0.144 | 0.144 | 0.144 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485198 | 1485198 | 1485198 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 8053.845 | 8053.845 | 8053.845 | 1 |
| records_list | cpu_ms | ms | 3010 | 3010 | 3010 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.41 | 5.41 | 5.41 | 1 |
| records_list | latency p50 | ms | 3.185 | 3.185 | 3.185 | 1 |
| records_list | latency p95 | ms | 3.432 | 3.432 | 3.432 | 1 |
| records_list | latency p99 | ms | 3.744 | 3.744 | 3.744 | 1 |
| records_list | logical_write_bytes | bytes | 129046104 | 129046104 | 129046104 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 310.367 | 310.367 | 310.367 | 1 |
| schedule_add | cpu_ms | ms | 1380 | 1380 | 1380 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 346.356 | 346.356 | 346.356 | 1 |
| schedule_add | latency p50 | ms | 5.168 | 5.168 | 5.168 | 1 |
| schedule_add | latency p95 | ms | 33.727 | 33.727 | 33.727 | 1 |
| schedule_add | latency p99 | ms | 56.696 | 56.696 | 56.696 | 1 |
| schedule_add | logical_write_bytes | bytes | 992727743 | 992727743 | 992727743 | 1 |
| schedule_add | physical_write_bytes | bytes | 993230848 | 993230848 | 993230848 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 101.919 | 101.919 | 101.919 | 1 |
| schedule_delete | cpu_ms | ms | 1320 | 1320 | 1320 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 118.781 | 118.781 | 118.781 | 1 |
| schedule_delete | latency p50 | ms | 2.457 | 2.457 | 2.457 | 1 |
| schedule_delete | latency p95 | ms | 13.053 | 13.053 | 13.053 | 1 |
| schedule_delete | latency p99 | ms | 23.745 | 23.745 | 23.745 | 1 |
| schedule_delete | logical_write_bytes | bytes | 999037938 | 999037938 | 999037938 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1001123840 | 1001123840 | 1001123840 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 238.693 | 238.693 | 238.693 | 1 |
| schedules_list | cpu_ms | ms | 30 | 30 | 30 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 2.268 | 2.268 | 2.268 | 1 |
| schedules_list | latency p50 | ms | 0.097 | 0.097 | 0.097 | 1 |
| schedules_list | latency p95 | ms | 0.109 | 0.109 | 0.109 | 1 |
| schedules_list | latency p99 | ms | 0.13 | 0.13 | 0.13 | 1 |
| schedules_list | logical_write_bytes | bytes | 12812000 | 12812000 | 12812000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9435.559 | 9435.559 | 9435.559 | 1 |
| startup | data_ready max | ms | 385.394 | 385.394 | 385.394 | 1 |
| startup | data_ready p50 | ms | 381.906 | 381.906 | 381.906 | 1 |
| startup | http_ready max | ms | 38.319 | 38.319 | 38.319 | 1 |
| startup | http_ready p50 | ms | 36.682 | 36.682 | 36.682 | 1 |
| whole_run | cgroup_peak | bytes | 295964672 | 295964672 | 295964672 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 160 | 160 | 160 | 1 |
| whole_run | cpu_ms | ms | 70810 | 70810 | 70810 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 237289472 | 237289472 | 237289472 | 1 |
