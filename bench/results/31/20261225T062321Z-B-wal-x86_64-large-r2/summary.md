# B-wal (x86_64-large-r2)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:23:22+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 27373568 | 27373568 | 27373568 | 1 |
| idle | cgroup_current | bytes | 234475520 | 234475520 | 234475520 | 1 |
| idle | pss | bytes | 123406336 | 123406336 | 123406336 | 1 |
| idle | rss | bytes | 125956096 | 125956096 | 125956096 | 1 |
| program_by_id | cpu_ms | ms | 20 | 20 | 20 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.177 | 0.177 | 0.177 | 1 |
| program_by_id | latency p50 | ms | 0.108 | 0.108 | 0.108 | 1 |
| program_by_id | latency p95 | ms | 0.128 | 0.128 | 0.128 | 1 |
| program_by_id | latency p99 | ms | 0.138 | 0.138 | 0.138 | 1 |
| program_by_id | logical_write_bytes | bytes | 1390001 | 1390001 | 1390001 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8472.679 | 8472.679 | 8472.679 | 1 |
| programs_all | cpu_ms | ms | 42850 | 42850 | 42850 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 56.457 | 56.457 | 56.457 | 1 |
| programs_all | latency p50 | ms | 42.01 | 42.01 | 42.01 | 1 |
| programs_all | latency p95 | ms | 51.061 | 51.061 | 51.061 | 1 |
| programs_all | latency p99 | ms | 53.157 | 53.157 | 53.157 | 1 |
| programs_all | logical_write_bytes | bytes | 20531872864 | 20531872864 | 20531872864 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 22.62 | 22.62 | 22.62 | 1 |
| programs_by_service | cpu_ms | ms | 560 | 560 | 560 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.939 | 0.939 | 0.939 | 1 |
| programs_by_service | latency p50 | ms | 0.698 | 0.698 | 0.698 | 1 |
| programs_by_service | latency p95 | ms | 0.76 | 0.76 | 0.76 | 1 |
| programs_by_service | latency p99 | ms | 0.791 | 0.791 | 0.791 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310983360 | 310983360 | 310983360 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1392.591 | 1392.591 | 1392.591 | 1 |
| record_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.355 | 0.355 | 0.355 | 1 |
| record_by_id | latency p50 | ms | 0.209 | 0.209 | 0.209 | 1 |
| record_by_id | latency p95 | ms | 0.246 | 0.246 | 0.246 | 1 |
| record_by_id | latency p99 | ms | 0.259 | 0.259 | 0.259 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473182 | 1473182 | 1473182 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4538.21 | 4538.21 | 4538.21 | 1 |
| records_list | cpu_ms | ms | 65810 | 65810 | 65810 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 70.924 | 70.924 | 70.924 | 1 |
| records_list | latency p50 | ms | 66.794 | 66.794 | 66.794 | 1 |
| records_list | latency p95 | ms | 67.68 | 67.68 | 67.68 | 1 |
| records_list | latency p99 | ms | 68.566 | 68.566 | 68.566 | 1 |
| records_list | logical_write_bytes | bytes | 12743643000 | 12743643000 | 12743643000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 14.948 | 14.948 | 14.948 | 1 |
| schedule_add | cpu_ms | ms | 370 | 370 | 370 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.133 | 2.133 | 2.133 | 1 |
| schedule_add | latency p50 | ms | 0.538 | 0.538 | 0.538 | 1 |
| schedule_add | latency p95 | ms | 0.651 | 0.651 | 0.651 | 1 |
| schedule_add | latency p99 | ms | 1.545 | 1.545 | 1.545 | 1 |
| schedule_add | logical_write_bytes | bytes | 52466150 | 52466150 | 52466150 | 1 |
| schedule_add | physical_write_bytes | bytes | 67047424 | 67047424 | 67047424 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1772.676 | 1772.676 | 1772.676 | 1 |
| schedule_delete | cpu_ms | ms | 330 | 330 | 330 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.71 | 1.71 | 1.71 | 1 |
| schedule_delete | latency p50 | ms | 0.447 | 0.447 | 0.447 | 1 |
| schedule_delete | latency p95 | ms | 0.558 | 0.558 | 0.558 | 1 |
| schedule_delete | latency p99 | ms | 0.672 | 0.672 | 0.672 | 1 |
| schedule_delete | logical_write_bytes | bytes | 40967172 | 40967172 | 40967172 | 1 |
| schedule_delete | physical_write_bytes | bytes | 57667584 | 57667584 | 57667584 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 2089.774 | 2089.774 | 2089.774 | 1 |
| schedules_list | cpu_ms | ms | 3020 | 3020 | 3020 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.396 | 4.396 | 4.396 | 1 |
| schedules_list | latency p50 | ms | 3.422 | 3.422 | 3.422 | 1 |
| schedules_list | latency p95 | ms | 3.47 | 3.47 | 3.47 | 1 |
| schedules_list | latency p99 | ms | 3.512 | 3.512 | 3.512 | 1 |
| schedules_list | logical_write_bytes | bytes | 1283199000 | 1283199000 | 1283199000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 290.575 | 290.575 | 290.575 | 1 |
| startup | data_ready max | ms | 552.703 | 552.703 | 552.703 | 1 |
| startup | data_ready p50 | ms | 541.076 | 541.076 | 541.076 | 1 |
| startup | http_ready max | ms | 65.652 | 65.652 | 65.652 | 1 |
| startup | http_ready p50 | ms | 49.954 | 49.954 | 49.954 | 1 |
| whole_run | cgroup_peak | bytes | 350666752 | 350666752 | 350666752 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 200 | 200 | 200 | 1 |
| whole_run | cpu_ms | ms | 125280 | 125280 | 125280 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 233934848 | 233934848 | 233934848 | 1 |
