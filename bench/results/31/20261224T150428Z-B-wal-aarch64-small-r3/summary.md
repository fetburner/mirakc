# B-wal (aarch64-small-r3)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:04:29+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2908160 | 2908160 | 2908160 | 1 |
| idle | cgroup_current | bytes | 168353792 | 168353792 | 168353792 | 1 |
| idle | pss | bytes | 113353728 | 113353728 | 113353728 | 1 |
| idle | rss | bytes | 115081216 | 115081216 | 115081216 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.349 | 0.349 | 0.349 | 1 |
| program_by_id | latency p50 | ms | 0.3 | 0.3 | 0.3 | 1 |
| program_by_id | latency p95 | ms | 0.329 | 0.329 | 0.329 | 1 |
| program_by_id | latency p99 | ms | 0.338 | 0.338 | 0.338 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387667 | 1387667 | 1387667 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3078.754 | 3078.754 | 3078.754 | 1 |
| programs_all | cpu_ms | ms | 56190 | 56190 | 56190 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 69.777 | 69.777 | 69.777 | 1 |
| programs_all | latency p50 | ms | 52.911 | 52.911 | 52.911 | 1 |
| programs_all | latency p95 | ms | 62.404 | 62.404 | 62.404 | 1 |
| programs_all | latency p99 | ms | 65.046 | 65.046 | 65.046 | 1 |
| programs_all | logical_write_bytes | bytes | 20531739680 | 20531739680 | 20531739680 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.638 | 18.638 | 18.638 | 1 |
| programs_by_service | cpu_ms | ms | 920 | 920 | 920 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.476 | 1.476 | 1.476 | 1 |
| programs_by_service | latency p50 | ms | 1.157 | 1.157 | 1.157 | 1 |
| programs_by_service | latency p95 | ms | 1.325 | 1.325 | 1.325 | 1 |
| programs_by_service | latency p99 | ms | 1.383 | 1.383 | 1.383 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311004065 | 311004065 | 311004065 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 862.405 | 862.405 | 862.405 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.55 | 0.55 | 0.55 | 1 |
| record_by_id | latency p50 | ms | 0.406 | 0.406 | 0.406 | 1 |
| record_by_id | latency p95 | ms | 0.488 | 0.488 | 0.488 | 1 |
| record_by_id | latency p99 | ms | 0.509 | 0.509 | 0.509 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477101 | 1477101 | 1477101 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2270.528 | 2270.528 | 2270.528 | 1 |
| records_list | cpu_ms | ms | 1270 | 1270 | 1270 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.705 | 1.705 | 1.705 | 1 |
| records_list | latency p50 | ms | 1.485 | 1.485 | 1.485 | 1 |
| records_list | latency p95 | ms | 1.621 | 1.621 | 1.621 | 1 |
| records_list | latency p99 | ms | 1.651 | 1.651 | 1.651 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 667.11 | 667.11 | 667.11 | 1 |
| schedule_add | cpu_ms | ms | 540 | 540 | 540 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.764 | 5.764 | 5.764 | 1 |
| schedule_add | latency p50 | ms | 0.907 | 0.907 | 0.907 | 1 |
| schedule_add | latency p95 | ms | 1.065 | 1.065 | 1.065 | 1 |
| schedule_add | latency p99 | ms | 1.688 | 1.688 | 1.688 | 1 |
| schedule_add | logical_write_bytes | bytes | 46592388 | 46592388 | 46592388 | 1 |
| schedule_add | physical_write_bytes | bytes | 49291264 | 49291264 | 49291264 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1032.085 | 1032.085 | 1032.085 | 1 |
| schedule_delete | cpu_ms | ms | 480 | 480 | 480 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.179 | 4.179 | 4.179 | 1 |
| schedule_delete | latency p50 | ms | 0.804 | 0.804 | 0.804 | 1 |
| schedule_delete | latency p95 | ms | 0.995 | 0.995 | 0.995 | 1 |
| schedule_delete | latency p99 | ms | 1.793 | 1.793 | 1.793 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39691844 | 39691844 | 39691844 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44064768 | 44064768 | 44064768 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1152.401 | 1152.401 | 1152.401 | 1 |
| schedules_list | cpu_ms | ms | 180 | 180 | 180 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.527 | 0.527 | 0.527 | 1 |
| schedules_list | latency p50 | ms | 0.378 | 0.378 | 0.378 | 1 |
| schedules_list | latency p95 | ms | 0.423 | 0.423 | 0.423 | 1 |
| schedules_list | latency p99 | ms | 0.443 | 0.443 | 0.443 | 1 |
| schedules_list | logical_write_bytes | bytes | 14839000 | 14839000 | 14839000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2468.997 | 2468.997 | 2468.997 | 1 |
| startup | data_ready max | ms | 1177.24 | 1177.24 | 1177.24 | 1 |
| startup | data_ready p50 | ms | 856.445 | 856.445 | 856.445 | 1 |
| startup | http_ready max | ms | 390.512 | 390.512 | 390.512 | 1 |
| startup | http_ready p50 | ms | 59.638 | 59.638 | 59.638 | 1 |
| whole_run | cgroup_peak | bytes | 291299328 | 291299328 | 291299328 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 66370 | 66370 | 66370 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 233013248 | 233013248 | 233013248 | 1 |
