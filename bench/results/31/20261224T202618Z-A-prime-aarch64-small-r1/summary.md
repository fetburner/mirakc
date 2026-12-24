# A-prime (aarch64-small-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:26:18+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 18348 | 18348 | 18348 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 170643456 | 170643456 | 170643456 | 1 |
| idle | pss | bytes | 115473408 | 115473408 | 115473408 | 1 |
| idle | rss | bytes | 117149696 | 117149696 | 117149696 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.379 | 0.379 | 0.379 | 1 |
| program_by_id | latency p50 | ms | 0.272 | 0.272 | 0.272 | 1 |
| program_by_id | latency p95 | ms | 0.297 | 0.297 | 0.297 | 1 |
| program_by_id | latency p99 | ms | 0.306 | 0.306 | 0.306 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393184 | 1393184 | 1393184 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3397.825 | 3397.825 | 3397.825 | 1 |
| programs_all | cpu_ms | ms | 53000 | 53000 | 53000 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 77.743 | 77.743 | 77.743 | 1 |
| programs_all | latency p50 | ms | 50.859 | 50.859 | 50.859 | 1 |
| programs_all | latency p95 | ms | 56.196 | 56.196 | 56.196 | 1 |
| programs_all | latency p99 | ms | 59.371 | 59.371 | 59.371 | 1 |
| programs_all | logical_write_bytes | bytes | 20531738736 | 20531738736 | 20531738736 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.578 | 19.578 | 19.578 | 1 |
| programs_by_service | cpu_ms | ms | 870 | 870 | 870 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.375 | 1.375 | 1.375 | 1 |
| programs_by_service | latency p50 | ms | 1.051 | 1.051 | 1.051 | 1 |
| programs_by_service | latency p95 | ms | 1.181 | 1.181 | 1.181 | 1 |
| programs_by_service | latency p99 | ms | 1.232 | 1.232 | 1.232 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310827684 | 310827684 | 310827684 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 931.394 | 931.394 | 931.394 | 1 |
| record_by_id | cpu_ms | ms | 190 | 190 | 190 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.491 | 0.491 | 0.491 | 1 |
| record_by_id | latency p50 | ms | 0.355 | 0.355 | 0.355 | 1 |
| record_by_id | latency p95 | ms | 0.385 | 0.385 | 0.385 | 1 |
| record_by_id | latency p99 | ms | 0.425 | 0.425 | 0.425 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480282 | 1480282 | 1480282 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2647.926 | 2647.926 | 2647.926 | 1 |
| records_list | cpu_ms | ms | 1610 | 1610 | 1610 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.05 | 2.05 | 2.05 | 1 |
| records_list | latency p50 | ms | 1.775 | 1.775 | 1.775 | 1 |
| records_list | latency p95 | ms | 1.925 | 1.925 | 1.925 | 1 |
| records_list | latency p99 | ms | 1.96 | 1.96 | 1.96 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 548.466 | 548.466 | 548.466 | 1 |
| schedule_add | cpu_ms | ms | 1970 | 1970 | 1970 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.778 | 8.778 | 8.778 | 1 |
| schedule_add | latency p50 | ms | 4.163 | 4.163 | 4.163 | 1 |
| schedule_add | latency p95 | ms | 7.938 | 7.938 | 7.938 | 1 |
| schedule_add | latency p99 | ms | 8.133 | 8.133 | 8.133 | 1 |
| schedule_add | logical_write_bytes | bytes | 1016922425 | 1016922425 | 1016922425 | 1 |
| schedule_add | physical_write_bytes | bytes | 1017430016 | 1017430016 | 1017430016 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 219.185 | 219.185 | 219.185 | 1 |
| schedule_delete | cpu_ms | ms | 2000 | 2000 | 2000 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 77.983 | 77.983 | 77.983 | 1 |
| schedule_delete | latency p50 | ms | 4.002 | 4.002 | 4.002 | 1 |
| schedule_delete | latency p95 | ms | 7.943 | 7.943 | 7.943 | 1 |
| schedule_delete | latency p99 | ms | 8.76 | 8.76 | 8.76 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1024071460 | 1024071460 | 1024071460 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1026170880 | 1026170880 | 1026170880 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 226.491 | 226.491 | 226.491 | 1 |
| schedules_list | cpu_ms | ms | 130 | 130 | 130 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.392 | 0.392 | 0.392 | 1 |
| schedules_list | latency p50 | ms | 0.329 | 0.329 | 0.329 | 1 |
| schedules_list | latency p95 | ms | 0.358 | 0.358 | 0.358 | 1 |
| schedules_list | latency p99 | ms | 0.369 | 0.369 | 0.369 | 1 |
| schedules_list | logical_write_bytes | bytes | 15745000 | 15745000 | 15745000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2854.467 | 2854.467 | 2854.467 | 1 |
| startup | data_ready max | ms | 1235.455 | 1235.455 | 1235.455 | 1 |
| startup | data_ready p50 | ms | 737.018 | 737.018 | 737.018 | 1 |
| startup | http_ready max | ms | 388.395 | 388.395 | 388.395 | 1 |
| startup | http_ready p50 | ms | 54.566 | 54.566 | 54.566 | 1 |
| whole_run | cgroup_peak | bytes | 284884992 | 284884992 | 284884992 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 66150 | 66150 | 66150 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 226443264 | 226443264 | 226443264 | 1 |
