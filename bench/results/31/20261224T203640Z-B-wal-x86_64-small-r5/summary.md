# B-wal (x86_64-small-r5)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:36:40+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2965504 | 2965504 | 2965504 | 1 |
| idle | cgroup_current | bytes | 169119744 | 169119744 | 169119744 | 1 |
| idle | pss | bytes | 113593344 | 113593344 | 113593344 | 1 |
| idle | rss | bytes | 116076544 | 116076544 | 116076544 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.356 | 0.356 | 0.356 | 1 |
| program_by_id | latency p50 | ms | 0.252 | 0.252 | 0.252 | 1 |
| program_by_id | latency p95 | ms | 0.32 | 0.32 | 0.32 | 1 |
| program_by_id | latency p99 | ms | 0.332 | 0.332 | 0.332 | 1 |
| program_by_id | logical_write_bytes | bytes | 1389531 | 1389531 | 1389531 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3509.509 | 3509.509 | 3509.509 | 1 |
| programs_all | cpu_ms | ms | 63800 | 63800 | 63800 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 80.618 | 80.618 | 80.618 | 1 |
| programs_all | latency p50 | ms | 61.931 | 61.931 | 61.931 | 1 |
| programs_all | latency p95 | ms | 70.836 | 70.836 | 70.836 | 1 |
| programs_all | latency p99 | ms | 74.153 | 74.153 | 74.153 | 1 |
| programs_all | logical_write_bytes | bytes | 20531850336 | 20531850336 | 20531850336 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.745 | 15.745 | 15.745 | 1 |
| programs_by_service | cpu_ms | ms | 830 | 830 | 830 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.385 | 1.385 | 1.385 | 1 |
| programs_by_service | latency p50 | ms | 1.023 | 1.023 | 1.023 | 1 |
| programs_by_service | latency p95 | ms | 1.147 | 1.147 | 1.147 | 1 |
| programs_by_service | latency p99 | ms | 1.21 | 1.21 | 1.21 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310847992 | 310847992 | 310847992 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 954.548 | 954.548 | 954.548 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.796 | 0.796 | 0.796 | 1 |
| record_by_id | latency p50 | ms | 0.364 | 0.364 | 0.364 | 1 |
| record_by_id | latency p95 | ms | 0.412 | 0.412 | 0.412 | 1 |
| record_by_id | latency p99 | ms | 0.503 | 0.503 | 0.503 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480310 | 1480310 | 1480310 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2568.317 | 2568.317 | 2568.317 | 1 |
| records_list | cpu_ms | ms | 1450 | 1450 | 1450 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.02 | 2.02 | 2.02 | 1 |
| records_list | latency p50 | ms | 1.602 | 1.602 | 1.602 | 1 |
| records_list | latency p95 | ms | 1.671 | 1.671 | 1.671 | 1 |
| records_list | latency p99 | ms | 1.77 | 1.77 | 1.77 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 611.895 | 611.895 | 611.895 | 1 |
| schedule_add | cpu_ms | ms | 450 | 450 | 450 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 3.404 | 3.404 | 3.404 | 1 |
| schedule_add | latency p50 | ms | 0.774 | 0.774 | 0.774 | 1 |
| schedule_add | latency p95 | ms | 0.953 | 0.953 | 0.953 | 1 |
| schedule_add | latency p99 | ms | 2.731 | 2.731 | 2.731 | 1 |
| schedule_add | logical_write_bytes | bytes | 46975334 | 46975334 | 46975334 | 1 |
| schedule_add | physical_write_bytes | bytes | 49668096 | 49668096 | 49668096 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1202.324 | 1202.324 | 1202.324 | 1 |
| schedule_delete | cpu_ms | ms | 400 | 400 | 400 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 3.61 | 3.61 | 3.61 | 1 |
| schedule_delete | latency p50 | ms | 0.673 | 0.673 | 0.673 | 1 |
| schedule_delete | latency p95 | ms | 0.794 | 0.794 | 0.794 | 1 |
| schedule_delete | latency p99 | ms | 1.839 | 1.839 | 1.839 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39834300 | 39834300 | 39834300 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44212224 | 44212224 | 44212224 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1413.671 | 1413.671 | 1413.671 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.473 | 0.473 | 0.473 | 1 |
| schedules_list | latency p50 | ms | 0.309 | 0.309 | 0.309 | 1 |
| schedules_list | latency p95 | ms | 0.367 | 0.367 | 0.367 | 1 |
| schedules_list | latency p99 | ms | 0.381 | 0.381 | 0.381 | 1 |
| schedules_list | logical_write_bytes | bytes | 13984000 | 13984000 | 13984000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2993.267 | 2993.267 | 2993.267 | 1 |
| startup | data_ready max | ms | 650.456 | 650.456 | 650.456 | 1 |
| startup | data_ready p50 | ms | 637.169 | 637.169 | 637.169 | 1 |
| startup | http_ready max | ms | 74.37 | 74.37 | 74.37 | 1 |
| startup | http_ready p50 | ms | 65.909 | 65.909 | 65.909 | 1 |
| whole_run | cgroup_peak | bytes | 290168832 | 290168832 | 290168832 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 74780 | 74780 | 74780 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 231837696 | 231837696 | 231837696 | 1 |
