# A-prime (aarch64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:48:42+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15888 | 15888 | 15888 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 165953536 | 165953536 | 165953536 | 1 |
| idle | pss | bytes | 110828544 | 110828544 | 110828544 | 1 |
| idle | rss | bytes | 112504832 | 112504832 | 112504832 | 1 |
| program_by_id | cpu_ms | ms | 20 | 20 | 20 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.209 | 0.209 | 0.209 | 1 |
| program_by_id | latency p50 | ms | 0.079 | 0.079 | 0.079 | 1 |
| program_by_id | latency p95 | ms | 0.086 | 0.086 | 0.086 | 1 |
| program_by_id | latency p99 | ms | 0.099 | 0.099 | 0.099 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373914 | 1373914 | 1373914 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11732.506 | 11732.506 | 11732.506 | 1 |
| programs_all | cpu_ms | ms | 41030 | 41030 | 41030 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 48.714 | 48.714 | 48.714 | 1 |
| programs_all | latency p50 | ms | 38.004 | 38.004 | 38.004 | 1 |
| programs_all | latency p95 | ms | 46.557 | 46.557 | 46.557 | 1 |
| programs_all | latency p99 | ms | 47.363 | 47.363 | 47.363 | 1 |
| programs_all | logical_write_bytes | bytes | 20531713688 | 20531713688 | 20531713688 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 24.847 | 24.847 | 24.847 | 1 |
| programs_by_service | cpu_ms | ms | 460 | 460 | 460 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.953 | 0.953 | 0.953 | 1 |
| programs_by_service | latency p50 | ms | 0.521 | 0.521 | 0.521 | 1 |
| programs_by_service | latency p95 | ms | 0.582 | 0.582 | 0.582 | 1 |
| programs_by_service | latency p99 | ms | 0.638 | 0.638 | 0.638 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310915463 | 310915463 | 310915463 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1880.417 | 1880.417 | 1880.417 | 1 |
| record_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.189 | 0.189 | 0.189 | 1 |
| record_by_id | latency p50 | ms | 0.117 | 0.117 | 0.117 | 1 |
| record_by_id | latency p95 | ms | 0.125 | 0.125 | 0.125 | 1 |
| record_by_id | latency p99 | ms | 0.131 | 0.131 | 0.131 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484577 | 1484577 | 1484577 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 8113.664 | 8113.664 | 8113.664 | 1 |
| records_list | cpu_ms | ms | 1180 | 1180 | 1180 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.044 | 2.044 | 2.044 | 1 |
| records_list | latency p50 | ms | 1.258 | 1.258 | 1.258 | 1 |
| records_list | latency p95 | ms | 1.279 | 1.279 | 1.279 | 1 |
| records_list | latency p99 | ms | 1.366 | 1.366 | 1.366 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 789.757 | 789.757 | 789.757 | 1 |
| schedule_add | cpu_ms | ms | 1190 | 1190 | 1190 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.931 | 9.931 | 9.931 | 1 |
| schedule_add | latency p50 | ms | 2.524 | 2.524 | 2.524 | 1 |
| schedule_add | latency p95 | ms | 5.371 | 5.371 | 5.371 | 1 |
| schedule_add | latency p99 | ms | 7.642 | 7.642 | 7.642 | 1 |
| schedule_add | logical_write_bytes | bytes | 1001534639 | 1001534639 | 1001534639 | 1 |
| schedule_add | physical_write_bytes | bytes | 1002049536 | 1002049536 | 1002049536 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 338.11 | 338.11 | 338.11 | 1 |
| schedule_delete | cpu_ms | ms | 1160 | 1160 | 1160 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 9.646 | 9.646 | 9.646 | 1 |
| schedule_delete | latency p50 | ms | 2.145 | 2.145 | 2.145 | 1 |
| schedule_delete | latency p95 | ms | 6.476 | 6.476 | 6.476 | 1 |
| schedule_delete | latency p99 | ms | 7.803 | 7.803 | 7.803 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1008264834 | 1008264834 | 1008264834 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1010376704 | 1010376704 | 1010376704 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 364.911 | 364.911 | 364.911 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.164 | 0.164 | 0.164 | 1 |
| schedules_list | latency p50 | ms | 0.099 | 0.099 | 0.099 | 1 |
| schedules_list | latency p95 | ms | 0.105 | 0.105 | 0.105 | 1 |
| schedules_list | latency p99 | ms | 0.114 | 0.114 | 0.114 | 1 |
| schedules_list | logical_write_bytes | bytes | 13283000 | 13283000 | 13283000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9577.765 | 9577.765 | 9577.765 | 1 |
| startup | data_ready max | ms | 388.801 | 388.801 | 388.801 | 1 |
| startup | data_ready p50 | ms | 362.917 | 362.917 | 362.917 | 1 |
| startup | http_ready max | ms | 40.541 | 40.541 | 40.541 | 1 |
| startup | http_ready p50 | ms | 36.475 | 36.475 | 36.475 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 130 | 130 | 130 | 1 |
| whole_run | cpu_ms | ms | 49630 | 49630 | 49630 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 229711872 | 229711872 | 229711872 | 1 |
