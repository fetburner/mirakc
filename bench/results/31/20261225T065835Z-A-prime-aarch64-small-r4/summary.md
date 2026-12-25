# A-prime (aarch64-small-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T06:58:35+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15847 | 15847 | 15847 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 165842944 | 165842944 | 165842944 | 1 |
| idle | pss | bytes | 110750720 | 110750720 | 110750720 | 1 |
| idle | rss | bytes | 112427008 | 112427008 | 112427008 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.469 | 0.469 | 0.469 | 1 |
| program_by_id | latency p50 | ms | 0.286 | 0.286 | 0.286 | 1 |
| program_by_id | latency p95 | ms | 0.314 | 0.314 | 0.314 | 1 |
| program_by_id | latency p99 | ms | 0.336 | 0.336 | 0.336 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377323 | 1377323 | 1377323 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3239.062 | 3239.062 | 3239.062 | 1 |
| programs_all | cpu_ms | ms | 53680 | 53680 | 53680 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 62.348 | 62.348 | 62.348 | 1 |
| programs_all | latency p50 | ms | 50.982 | 50.982 | 50.982 | 1 |
| programs_all | latency p95 | ms | 56.832 | 56.832 | 56.832 | 1 |
| programs_all | latency p99 | ms | 59.091 | 59.091 | 59.091 | 1 |
| programs_all | logical_write_bytes | bytes | 20531721072 | 20531721072 | 20531721072 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.483 | 19.483 | 19.483 | 1 |
| programs_by_service | cpu_ms | ms | 800 | 800 | 800 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.393 | 3.393 | 3.393 | 1 |
| programs_by_service | latency p50 | ms | 0.98 | 0.98 | 0.98 | 1 |
| programs_by_service | latency p95 | ms | 1.094 | 1.094 | 1.094 | 1 |
| programs_by_service | latency p99 | ms | 1.171 | 1.171 | 1.171 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310745848 | 310745848 | 310745848 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 982.459 | 982.459 | 982.459 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.5 | 0.5 | 0.5 | 1 |
| record_by_id | latency p50 | ms | 0.384 | 0.384 | 0.384 | 1 |
| record_by_id | latency p95 | ms | 0.423 | 0.423 | 0.423 | 1 |
| record_by_id | latency p99 | ms | 0.45 | 0.45 | 0.45 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485267 | 1485267 | 1485267 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2442.8 | 2442.8 | 2442.8 | 1 |
| records_list | cpu_ms | ms | 1670 | 1670 | 1670 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.129 | 2.129 | 2.129 | 1 |
| records_list | latency p50 | ms | 1.822 | 1.822 | 1.822 | 1 |
| records_list | latency p95 | ms | 2.015 | 2.015 | 2.015 | 1 |
| records_list | latency p99 | ms | 2.051 | 2.051 | 2.051 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 532.735 | 532.735 | 532.735 | 1 |
| schedule_add | cpu_ms | ms | 1990 | 1990 | 1990 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.684 | 9.684 | 9.684 | 1 |
| schedule_add | latency p50 | ms | 2.952 | 2.952 | 2.952 | 1 |
| schedule_add | latency p95 | ms | 6.115 | 6.115 | 6.115 | 1 |
| schedule_add | latency p99 | ms | 6.488 | 6.488 | 6.488 | 1 |
| schedule_add | logical_write_bytes | bytes | 1023069582 | 1023069582 | 1023069582 | 1 |
| schedule_add | physical_write_bytes | bytes | 1023528960 | 1023528960 | 1023528960 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 310.62 | 310.62 | 310.62 | 1 |
| schedule_delete | cpu_ms | ms | 2040 | 2040 | 2040 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.915 | 10.915 | 10.915 | 1 |
| schedule_delete | latency p50 | ms | 2.679 | 2.679 | 2.679 | 1 |
| schedule_delete | latency p95 | ms | 6.141 | 6.141 | 6.141 | 1 |
| schedule_delete | latency p99 | ms | 6.821 | 6.821 | 6.821 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1029350373 | 1029350373 | 1029350373 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1031438336 | 1031438336 | 1031438336 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 324.089 | 324.089 | 324.089 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.453 | 0.453 | 0.453 | 1 |
| schedules_list | latency p50 | ms | 0.342 | 0.342 | 0.342 | 1 |
| schedules_list | latency p95 | ms | 0.379 | 0.379 | 0.379 | 1 |
| schedules_list | latency p99 | ms | 0.405 | 0.405 | 0.405 | 1 |
| schedules_list | logical_write_bytes | bytes | 13196000 | 13196000 | 13196000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2724.418 | 2724.418 | 2724.418 | 1 |
| startup | data_ready max | ms | 501.487 | 501.487 | 501.487 | 1 |
| startup | data_ready p50 | ms | 494.136 | 494.136 | 494.136 | 1 |
| startup | http_ready max | ms | 62.992 | 62.992 | 62.992 | 1 |
| startup | http_ready p50 | ms | 53.606 | 53.606 | 53.606 | 1 |
| whole_run | cgroup_peak | bytes | 279162880 | 279162880 | 279162880 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 66940 | 66940 | 66940 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 221212672 | 221212672 | 221212672 | 1 |
