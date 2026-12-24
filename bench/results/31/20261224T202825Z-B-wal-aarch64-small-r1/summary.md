# B-wal (aarch64-small-r1)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:28:25+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2981888 | 2981888 | 2981888 | 1 |
| idle | cgroup_current | bytes | 165457920 | 165457920 | 165457920 | 1 |
| idle | pss | bytes | 110191616 | 110191616 | 110191616 | 1 |
| idle | rss | bytes | 111931392 | 111931392 | 111931392 | 1 |
| program_by_id | cpu_ms | ms | 80 | 80 | 80 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.348 | 0.348 | 0.348 | 1 |
| program_by_id | latency p50 | ms | 0.272 | 0.272 | 0.272 | 1 |
| program_by_id | latency p95 | ms | 0.305 | 0.305 | 0.305 | 1 |
| program_by_id | latency p99 | ms | 0.318 | 0.318 | 0.318 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393184 | 1393184 | 1393184 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3395.419 | 3395.419 | 3395.419 | 1 |
| programs_all | cpu_ms | ms | 53490 | 53490 | 53490 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 62.383 | 62.383 | 62.383 | 1 |
| programs_all | latency p50 | ms | 51.655 | 51.655 | 51.655 | 1 |
| programs_all | latency p95 | ms | 56.656 | 56.656 | 56.656 | 1 |
| programs_all | latency p99 | ms | 58.518 | 58.518 | 58.518 | 1 |
| programs_all | logical_write_bytes | bytes | 20531726152 | 20531726152 | 20531726152 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.326 | 19.326 | 19.326 | 1 |
| programs_by_service | cpu_ms | ms | 860 | 860 | 860 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.357 | 1.357 | 1.357 | 1 |
| programs_by_service | latency p50 | ms | 1.076 | 1.076 | 1.076 | 1 |
| programs_by_service | latency p95 | ms | 1.215 | 1.215 | 1.215 | 1 |
| programs_by_service | latency p99 | ms | 1.276 | 1.276 | 1.276 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310827684 | 310827684 | 310827684 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 928.174 | 928.174 | 928.174 | 1 |
| record_by_id | cpu_ms | ms | 190 | 190 | 190 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.491 | 0.491 | 0.491 | 1 |
| record_by_id | latency p50 | ms | 0.347 | 0.347 | 0.347 | 1 |
| record_by_id | latency p95 | ms | 0.426 | 0.426 | 0.426 | 1 |
| record_by_id | latency p99 | ms | 0.452 | 0.452 | 0.452 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480274 | 1480274 | 1480274 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2663.318 | 2663.318 | 2663.318 | 1 |
| records_list | cpu_ms | ms | 1140 | 1140 | 1140 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.505 | 1.505 | 1.505 | 1 |
| records_list | latency p50 | ms | 1.307 | 1.307 | 1.307 | 1 |
| records_list | latency p95 | ms | 1.453 | 1.453 | 1.453 | 1 |
| records_list | latency p99 | ms | 1.481 | 1.481 | 1.481 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 734.97 | 734.97 | 734.97 | 1 |
| schedule_add | cpu_ms | ms | 470 | 470 | 470 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.207 | 5.207 | 5.207 | 1 |
| schedule_add | latency p50 | ms | 0.812 | 0.812 | 0.812 | 1 |
| schedule_add | latency p95 | ms | 0.986 | 0.986 | 0.986 | 1 |
| schedule_add | latency p99 | ms | 1.459 | 1.459 | 1.459 | 1 |
| schedule_add | logical_write_bytes | bytes | 46856414 | 46856414 | 46856414 | 1 |
| schedule_add | physical_write_bytes | bytes | 49553408 | 49553408 | 49553408 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1148.54 | 1148.54 | 1148.54 | 1 |
| schedule_delete | cpu_ms | ms | 420 | 420 | 420 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.929 | 4.929 | 4.929 | 1 |
| schedule_delete | latency p50 | ms | 0.715 | 0.715 | 0.715 | 1 |
| schedule_delete | latency p95 | ms | 0.864 | 0.864 | 0.864 | 1 |
| schedule_delete | latency p99 | ms | 1.071 | 1.071 | 1.071 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39986804 | 39986804 | 39986804 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44371968 | 44371968 | 44371968 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1321.226 | 1321.226 | 1321.226 | 1 |
| schedules_list | cpu_ms | ms | 130 | 130 | 130 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.408 | 0.408 | 0.408 | 1 |
| schedules_list | latency p50 | ms | 0.332 | 0.332 | 0.332 | 1 |
| schedules_list | latency p95 | ms | 0.36 | 0.36 | 0.36 | 1 |
| schedules_list | latency p99 | ms | 0.375 | 0.375 | 0.375 | 1 |
| schedules_list | logical_write_bytes | bytes | 15745000 | 15745000 | 15745000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2832.474 | 2832.474 | 2832.474 | 1 |
| startup | data_ready max | ms | 1264.112 | 1264.112 | 1264.112 | 1 |
| startup | data_ready p50 | ms | 831.571 | 831.571 | 831.571 | 1 |
| startup | http_ready max | ms | 473.925 | 473.925 | 473.925 | 1 |
| startup | http_ready p50 | ms | 61.57 | 61.57 | 61.57 | 1 |
| whole_run | cgroup_peak | bytes | 276189184 | 276189184 | 276189184 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 230 | 230 | 230 | 1 |
| whole_run | cpu_ms | ms | 63010 | 63010 | 63010 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 219734016 | 219734016 | 219734016 | 1 |
