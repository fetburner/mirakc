# B-wal (x86_64-small-r1)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:55:11+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2945024 | 2945024 | 2945024 | 1 |
| idle | cgroup_current | bytes | 176418816 | 176418816 | 176418816 | 1 |
| idle | pss | bytes | 121234432 | 121234432 | 121234432 | 1 |
| idle | rss | bytes | 123805696 | 123805696 | 123805696 | 1 |
| program_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.32 | 0.32 | 0.32 | 1 |
| program_by_id | latency p50 | ms | 0.18 | 0.18 | 0.18 | 1 |
| program_by_id | latency p95 | ms | 0.24 | 0.24 | 0.24 | 1 |
| program_by_id | latency p99 | ms | 0.265 | 0.265 | 0.265 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 4908.582 | 4908.582 | 4908.582 | 1 |
| programs_all | cpu_ms | ms | 67580 | 67580 | 67580 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 97.163 | 97.163 | 97.163 | 1 |
| programs_all | latency p50 | ms | 63.745 | 63.745 | 63.745 | 1 |
| programs_all | latency p95 | ms | 80.892 | 80.892 | 80.892 | 1 |
| programs_all | latency p99 | ms | 85.596 | 85.596 | 85.596 | 1 |
| programs_all | logical_write_bytes | bytes | 20531865968 | 20531865968 | 20531865968 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.578 | 14.578 | 14.578 | 1 |
| programs_by_service | cpu_ms | ms | 860 | 860 | 860 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.375 | 1.375 | 1.375 | 1 |
| programs_by_service | latency p50 | ms | 1.018 | 1.018 | 1.018 | 1 |
| programs_by_service | latency p95 | ms | 1.165 | 1.165 | 1.165 | 1 |
| programs_by_service | latency p99 | ms | 1.247 | 1.247 | 1.247 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890571 | 310890571 | 310890571 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 953.104 | 953.104 | 953.104 | 1 |
| record_by_id | cpu_ms | ms | 160 | 160 | 160 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.384 | 0.384 | 0.384 | 1 |
| record_by_id | latency p50 | ms | 0.308 | 0.308 | 0.308 | 1 |
| record_by_id | latency p95 | ms | 0.352 | 0.352 | 0.352 | 1 |
| record_by_id | latency p99 | ms | 0.365 | 0.365 | 0.365 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3056.269 | 3056.269 | 3056.269 | 1 |
| records_list | cpu_ms | ms | 1140 | 1140 | 1140 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.736 | 2.736 | 2.736 | 1 |
| records_list | latency p50 | ms | 1.288 | 1.288 | 1.288 | 1 |
| records_list | latency p95 | ms | 1.383 | 1.383 | 1.383 | 1 |
| records_list | latency p99 | ms | 1.441 | 1.441 | 1.441 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 757.687 | 757.687 | 757.687 | 1 |
| schedule_add | cpu_ms | ms | 390 | 390 | 390 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 3.711 | 3.711 | 3.711 | 1 |
| schedule_add | latency p50 | ms | 0.719 | 0.719 | 0.719 | 1 |
| schedule_add | latency p95 | ms | 0.873 | 0.873 | 0.873 | 1 |
| schedule_add | latency p99 | ms | 1.405 | 1.405 | 1.405 | 1 |
| schedule_add | logical_write_bytes | bytes | 46728427 | 46728427 | 46728427 | 1 |
| schedule_add | physical_write_bytes | bytes | 49405952 | 49405952 | 49405952 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1324.383 | 1324.383 | 1324.383 | 1 |
| schedule_delete | cpu_ms | ms | 350 | 350 | 350 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 3.783 | 3.783 | 3.783 | 1 |
| schedule_delete | latency p50 | ms | 0.614 | 0.614 | 0.614 | 1 |
| schedule_delete | latency p95 | ms | 0.754 | 0.754 | 0.754 | 1 |
| schedule_delete | latency p99 | ms | 1.105 | 1.105 | 1.105 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39560036 | 39560036 | 39560036 | 1 |
| schedule_delete | physical_write_bytes | bytes | 43958272 | 43958272 | 43958272 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1547.616 | 1547.616 | 1547.616 | 1 |
| schedules_list | cpu_ms | ms | 120 | 120 | 120 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.459 | 0.459 | 0.459 | 1 |
| schedules_list | latency p50 | ms | 0.273 | 0.273 | 0.273 | 1 |
| schedules_list | latency p95 | ms | 0.305 | 0.305 | 0.305 | 1 |
| schedules_list | latency p99 | ms | 0.324 | 0.324 | 0.324 | 1 |
| schedules_list | logical_write_bytes | bytes | 12564000 | 12564000 | 12564000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3578.498 | 3578.498 | 3578.498 | 1 |
| startup | data_ready max | ms | 552.093 | 552.093 | 552.093 | 1 |
| startup | data_ready p50 | ms | 542.556 | 542.556 | 542.556 | 1 |
| startup | http_ready max | ms | 72.131 | 72.131 | 72.131 | 1 |
| startup | http_ready p50 | ms | 63.526 | 63.526 | 63.526 | 1 |
| whole_run | cgroup_peak | bytes | 262017024 | 262017024 | 262017024 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 77690 | 77690 | 77690 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 203689984 | 203689984 | 203689984 | 1 |
