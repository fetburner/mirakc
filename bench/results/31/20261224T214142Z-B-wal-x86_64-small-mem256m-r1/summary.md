# B-wal (x86_64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:41:42+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2977792 | 2977792 | 2977792 | 1 |
| idle | cgroup_current | bytes | 164278272 | 164278272 | 164278272 | 1 |
| idle | pss | bytes | 108883968 | 108883968 | 108883968 | 1 |
| idle | rss | bytes | 111386624 | 111386624 | 111386624 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.296 | 0.296 | 0.296 | 1 |
| program_by_id | latency p50 | ms | 0.122 | 0.122 | 0.122 | 1 |
| program_by_id | latency p95 | ms | 0.171 | 0.171 | 0.171 | 1 |
| program_by_id | latency p99 | ms | 0.198 | 0.198 | 0.198 | 1 |
| program_by_id | logical_write_bytes | bytes | 1383568 | 1383568 | 1383568 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 7352.489 | 7352.489 | 7352.489 | 1 |
| programs_all | cpu_ms | ms | 52290 | 52290 | 52290 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 73.927 | 73.927 | 73.927 | 1 |
| programs_all | latency p50 | ms | 48.449 | 48.449 | 48.449 | 1 |
| programs_all | latency p95 | ms | 64.321 | 64.321 | 64.321 | 1 |
| programs_all | latency p99 | ms | 67.506 | 67.506 | 67.506 | 1 |
| programs_all | logical_write_bytes | bytes | 20531692016 | 20531692016 | 20531692016 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.707 | 19.707 | 19.707 | 1 |
| programs_by_service | cpu_ms | ms | 550 | 550 | 550 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.858 | 0.858 | 0.858 | 1 |
| programs_by_service | latency p50 | ms | 0.641 | 0.641 | 0.641 | 1 |
| programs_by_service | latency p95 | ms | 0.74 | 0.74 | 0.74 | 1 |
| programs_by_service | latency p99 | ms | 0.777 | 0.777 | 0.777 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310808280 | 310808280 | 310808280 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1517.477 | 1517.477 | 1517.477 | 1 |
| record_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.367 | 0.367 | 0.367 | 1 |
| record_by_id | latency p50 | ms | 0.207 | 0.207 | 0.207 | 1 |
| record_by_id | latency p95 | ms | 0.277 | 0.277 | 0.277 | 1 |
| record_by_id | latency p99 | ms | 0.299 | 0.299 | 0.299 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483351 | 1483351 | 1483351 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4456.398 | 4456.398 | 4456.398 | 1 |
| records_list | cpu_ms | ms | 1010 | 1010 | 1010 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.354 | 1.354 | 1.354 | 1 |
| records_list | latency p50 | ms | 1.123 | 1.123 | 1.123 | 1 |
| records_list | latency p95 | ms | 1.191 | 1.191 | 1.191 | 1 |
| records_list | latency p99 | ms | 1.216 | 1.216 | 1.216 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 874.545 | 874.545 | 874.545 | 1 |
| schedule_add | cpu_ms | ms | 320 | 320 | 320 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 6.228 | 6.228 | 6.228 | 1 |
| schedule_add | latency p50 | ms | 0.623 | 0.623 | 0.623 | 1 |
| schedule_add | latency p95 | ms | 0.748 | 0.748 | 0.748 | 1 |
| schedule_add | latency p99 | ms | 1.503 | 1.503 | 1.503 | 1 |
| schedule_add | logical_write_bytes | bytes | 47279313 | 47279313 | 47279313 | 1 |
| schedule_add | physical_write_bytes | bytes | 49811456 | 49811456 | 49811456 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1494.683 | 1494.683 | 1494.683 | 1 |
| schedule_delete | cpu_ms | ms | 270 | 270 | 270 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.601 | 5.601 | 5.601 | 1 |
| schedule_delete | latency p50 | ms | 0.515 | 0.515 | 0.515 | 1 |
| schedule_delete | latency p95 | ms | 0.632 | 0.632 | 0.632 | 1 |
| schedule_delete | latency p99 | ms | 0.933 | 0.933 | 0.933 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39986132 | 39986132 | 39986132 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44306432 | 44306432 | 44306432 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1819.46 | 1819.46 | 1819.46 | 1 |
| schedules_list | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.276 | 0.276 | 0.276 | 1 |
| schedules_list | latency p50 | ms | 0.148 | 0.148 | 0.148 | 1 |
| schedules_list | latency p95 | ms | 0.223 | 0.223 | 0.223 | 1 |
| schedules_list | latency p99 | ms | 0.244 | 0.244 | 0.244 | 1 |
| schedules_list | logical_write_bytes | bytes | 15056000 | 15056000 | 15056000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 5741.906 | 5741.906 | 5741.906 | 1 |
| startup | data_ready max | ms | 473.76 | 473.76 | 473.76 | 1 |
| startup | data_ready p50 | ms | 457.157 | 457.157 | 457.157 | 1 |
| startup | http_ready max | ms | 70.399 | 70.399 | 70.399 | 1 |
| startup | http_ready p50 | ms | 62.857 | 62.857 | 62.857 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 230 | 230 | 230 | 1 |
| whole_run | cpu_ms | ms | 60780 | 60780 | 60780 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 233586688 | 233586688 | 233586688 | 1 |
