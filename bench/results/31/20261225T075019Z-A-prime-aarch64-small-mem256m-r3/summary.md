# A-prime (aarch64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:50:19+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15888 | 15888 | 15888 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 168849408 | 168849408 | 168849408 | 1 |
| idle | pss | bytes | 114170880 | 114170880 | 114170880 | 1 |
| idle | rss | bytes | 115843072 | 115843072 | 115843072 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.5 | 0.5 | 0.5 | 1 |
| program_by_id | latency p50 | ms | 0.291 | 0.291 | 0.291 | 1 |
| program_by_id | latency p95 | ms | 0.322 | 0.322 | 0.322 | 1 |
| program_by_id | latency p99 | ms | 0.342 | 0.342 | 0.342 | 1 |
| program_by_id | logical_write_bytes | bytes | 1368063 | 1368063 | 1368063 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3177.214 | 3177.214 | 3177.214 | 1 |
| programs_all | cpu_ms | ms | 58830 | 58830 | 58830 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 71.643 | 71.643 | 71.643 | 1 |
| programs_all | latency p50 | ms | 56.624 | 56.624 | 56.624 | 1 |
| programs_all | latency p95 | ms | 63.128 | 63.128 | 63.128 | 1 |
| programs_all | latency p99 | ms | 67.266 | 67.266 | 67.266 | 1 |
| programs_all | logical_write_bytes | bytes | 20531743080 | 20531743080 | 20531743080 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.568 | 17.568 | 17.568 | 1 |
| programs_by_service | cpu_ms | ms | 920 | 920 | 920 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.516 | 1.516 | 1.516 | 1 |
| programs_by_service | latency p50 | ms | 1.15 | 1.15 | 1.15 | 1 |
| programs_by_service | latency p95 | ms | 1.311 | 1.311 | 1.311 | 1 |
| programs_by_service | latency p99 | ms | 1.39 | 1.39 | 1.39 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310951752 | 310951752 | 310951752 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 859.253 | 859.253 | 859.253 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.592 | 0.592 | 0.592 | 1 |
| record_by_id | latency p50 | ms | 0.408 | 0.408 | 0.408 | 1 |
| record_by_id | latency p95 | ms | 0.475 | 0.475 | 0.475 | 1 |
| record_by_id | latency p99 | ms | 0.497 | 0.497 | 0.497 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483612 | 1483612 | 1483612 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2283.773 | 2283.773 | 2283.773 | 1 |
| records_list | cpu_ms | ms | 1720 | 1720 | 1720 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.157 | 2.157 | 2.157 | 1 |
| records_list | latency p50 | ms | 1.965 | 1.965 | 1.965 | 1 |
| records_list | latency p95 | ms | 2.02 | 2.02 | 2.02 | 1 |
| records_list | latency p99 | ms | 2.069 | 2.069 | 2.069 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 507.053 | 507.053 | 507.053 | 1 |
| schedule_add | cpu_ms | ms | 2590 | 2590 | 2590 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 37.817 | 37.817 | 37.817 | 1 |
| schedule_add | latency p50 | ms | 5.174 | 5.174 | 5.174 | 1 |
| schedule_add | latency p95 | ms | 8.965 | 8.965 | 8.965 | 1 |
| schedule_add | latency p99 | ms | 9.936 | 9.936 | 9.936 | 1 |
| schedule_add | logical_write_bytes | bytes | 1004838259 | 1004838259 | 1004838259 | 1 |
| schedule_add | physical_write_bytes | bytes | 1005297664 | 1005297664 | 1005297664 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 179.33 | 179.33 | 179.33 | 1 |
| schedule_delete | cpu_ms | ms | 2560 | 2560 | 2560 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 25.489 | 25.489 | 25.489 | 1 |
| schedule_delete | latency p50 | ms | 4.916 | 4.916 | 4.916 | 1 |
| schedule_delete | latency p95 | ms | 8.874 | 8.874 | 8.874 | 1 |
| schedule_delete | latency p99 | ms | 9.882 | 9.882 | 9.882 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1011706003 | 1011706003 | 1011706003 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1013743616 | 1013743616 | 1013743616 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 200.735 | 200.735 | 200.735 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.533 | 0.533 | 0.533 | 1 |
| schedules_list | latency p50 | ms | 0.363 | 0.363 | 0.363 | 1 |
| schedules_list | latency p95 | ms | 0.401 | 0.401 | 0.401 | 1 |
| schedules_list | latency p99 | ms | 0.424 | 0.424 | 0.424 | 1 |
| schedules_list | logical_write_bytes | bytes | 13283000 | 13283000 | 13283000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2580.701 | 2580.701 | 2580.701 | 1 |
| startup | data_ready max | ms | 712.102 | 712.102 | 712.102 | 1 |
| startup | data_ready p50 | ms | 590.088 | 590.088 | 590.088 | 1 |
| startup | http_ready max | ms | 136.762 | 136.762 | 136.762 | 1 |
| startup | http_ready p50 | ms | 58.512 | 58.512 | 58.512 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 300 | 300 | 300 | 1 |
| whole_run | cpu_ms | ms | 73860 | 73860 | 73860 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 227151872 | 227151872 | 227151872 | 1 |
