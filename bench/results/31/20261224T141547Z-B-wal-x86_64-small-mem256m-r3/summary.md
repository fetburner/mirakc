# B-wal (x86_64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:15:47+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 3006464 | 3006464 | 3006464 | 1 |
| idle | cgroup_current | bytes | 166604800 | 166604800 | 166604800 | 1 |
| idle | pss | bytes | 111282176 | 111282176 | 111282176 | 1 |
| idle | rss | bytes | 113786880 | 113786880 | 113786880 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.274 | 0.274 | 0.274 | 1 |
| program_by_id | latency p50 | ms | 0.107 | 0.107 | 0.107 | 1 |
| program_by_id | latency p95 | ms | 0.139 | 0.139 | 0.139 | 1 |
| program_by_id | latency p99 | ms | 0.156 | 0.156 | 0.156 | 1 |
| program_by_id | logical_write_bytes | bytes | 1379111 | 1379111 | 1379111 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8168.812 | 8168.812 | 8168.812 | 1 |
| programs_all | cpu_ms | ms | 50320 | 50320 | 50320 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 66.688 | 66.688 | 66.688 | 1 |
| programs_all | latency p50 | ms | 49.334 | 49.334 | 49.334 | 1 |
| programs_all | latency p95 | ms | 59.994 | 59.994 | 59.994 | 1 |
| programs_all | latency p99 | ms | 61.61 | 61.61 | 61.61 | 1 |
| programs_all | logical_write_bytes | bytes | 20531871792 | 20531871792 | 20531871792 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.5 | 19.5 | 19.5 | 1 |
| programs_by_service | cpu_ms | ms | 630 | 630 | 630 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 9.938 | 9.938 | 9.938 | 1 |
| programs_by_service | latency p50 | ms | 0.741 | 0.741 | 0.741 | 1 |
| programs_by_service | latency p95 | ms | 0.881 | 0.881 | 0.881 | 1 |
| programs_by_service | latency p99 | ms | 0.935 | 0.935 | 0.935 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310969644 | 310969644 | 310969644 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1277.163 | 1277.163 | 1277.163 | 1 |
| record_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.387 | 0.387 | 0.387 | 1 |
| record_by_id | latency p50 | ms | 0.199 | 0.199 | 0.199 | 1 |
| record_by_id | latency p95 | ms | 0.236 | 0.236 | 0.236 | 1 |
| record_by_id | latency p99 | ms | 0.27 | 0.27 | 0.27 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485426 | 1485426 | 1485426 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4717.438 | 4717.438 | 4717.438 | 1 |
| records_list | cpu_ms | ms | 920 | 920 | 920 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.951 | 1.951 | 1.951 | 1 |
| records_list | latency p50 | ms | 1.024 | 1.024 | 1.024 | 1 |
| records_list | latency p95 | ms | 1.145 | 1.145 | 1.145 | 1 |
| records_list | latency p99 | ms | 1.164 | 1.164 | 1.164 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 941.953 | 941.953 | 941.953 | 1 |
| schedule_add | cpu_ms | ms | 340 | 340 | 340 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 1.966 | 1.966 | 1.966 | 1 |
| schedule_add | latency p50 | ms | 0.478 | 0.478 | 0.478 | 1 |
| schedule_add | latency p95 | ms | 0.601 | 0.601 | 0.601 | 1 |
| schedule_add | latency p99 | ms | 0.672 | 0.672 | 0.672 | 1 |
| schedule_add | logical_write_bytes | bytes | 47093924 | 47093924 | 47093924 | 1 |
| schedule_add | physical_write_bytes | bytes | 49737728 | 49737728 | 49737728 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1992.761 | 1992.761 | 1992.761 | 1 |
| schedule_delete | cpu_ms | ms | 280 | 280 | 280 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.892 | 1.892 | 1.892 | 1 |
| schedule_delete | latency p50 | ms | 0.409 | 0.409 | 0.409 | 1 |
| schedule_delete | latency p95 | ms | 0.535 | 0.535 | 0.535 | 1 |
| schedule_delete | latency p99 | ms | 0.618 | 0.618 | 0.618 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39711180 | 39711180 | 39711180 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44097536 | 44097536 | 44097536 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 2281.532 | 2281.532 | 2281.532 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.375 | 0.375 | 0.375 | 1 |
| schedules_list | latency p50 | ms | 0.135 | 0.135 | 0.135 | 1 |
| schedules_list | latency p95 | ms | 0.173 | 0.173 | 0.173 | 1 |
| schedules_list | latency p99 | ms | 0.2 | 0.2 | 0.2 | 1 |
| schedules_list | logical_write_bytes | bytes | 11156000 | 11156000 | 11156000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6693.208 | 6693.208 | 6693.208 | 1 |
| startup | data_ready max | ms | 426.416 | 426.416 | 426.416 | 1 |
| startup | data_ready p50 | ms | 419.181 | 419.181 | 419.181 | 1 |
| startup | http_ready max | ms | 68.895 | 68.895 | 68.895 | 1 |
| startup | http_ready p50 | ms | 55.884 | 55.884 | 55.884 | 1 |
| whole_run | cgroup_peak | bytes | 262496256 | 262496256 | 262496256 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 180 | 180 | 180 | 1 |
| whole_run | cpu_ms | ms | 58650 | 58650 | 58650 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 204333056 | 204333056 | 204333056 | 1 |
