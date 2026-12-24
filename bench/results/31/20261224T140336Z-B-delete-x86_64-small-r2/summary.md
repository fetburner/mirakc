# B-delete (x86_64-small-r2)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:03:37+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2945024 | 2945024 | 2945024 | 1 |
| idle | cgroup_current | bytes | 167153664 | 167153664 | 167153664 | 1 |
| idle | pss | bytes | 111649792 | 111649792 | 111649792 | 1 |
| idle | rss | bytes | 114036736 | 114036736 | 114036736 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.365 | 0.365 | 0.365 | 1 |
| program_by_id | latency p50 | ms | 0.267 | 0.267 | 0.267 | 1 |
| program_by_id | latency p95 | ms | 0.33 | 0.33 | 0.33 | 1 |
| program_by_id | latency p99 | ms | 0.341 | 0.341 | 0.341 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3364.248 | 3364.248 | 3364.248 | 1 |
| programs_all | cpu_ms | ms | 68910 | 68910 | 68910 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 88.857 | 88.857 | 88.857 | 1 |
| programs_all | latency p50 | ms | 66.714 | 66.714 | 66.714 | 1 |
| programs_all | latency p95 | ms | 78.03 | 78.03 | 78.03 | 1 |
| programs_all | latency p99 | ms | 81.461 | 81.461 | 81.461 | 1 |
| programs_all | logical_write_bytes | bytes | 20531847496 | 20531847496 | 20531847496 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.564 | 14.564 | 14.564 | 1 |
| programs_by_service | cpu_ms | ms | 850 | 850 | 850 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.492 | 1.492 | 1.492 | 1 |
| programs_by_service | latency p50 | ms | 1.061 | 1.061 | 1.061 | 1 |
| programs_by_service | latency p95 | ms | 1.163 | 1.163 | 1.163 | 1 |
| programs_by_service | latency p99 | ms | 1.226 | 1.226 | 1.226 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890571 | 310890571 | 310890571 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 923.974 | 923.974 | 923.974 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.462 | 0.462 | 0.462 | 1 |
| record_by_id | latency p50 | ms | 0.37 | 0.37 | 0.37 | 1 |
| record_by_id | latency p95 | ms | 0.412 | 0.412 | 0.412 | 1 |
| record_by_id | latency p99 | ms | 0.426 | 0.426 | 0.426 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2539.196 | 2539.196 | 2539.196 | 1 |
| records_list | cpu_ms | ms | 1440 | 1440 | 1440 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.297 | 2.297 | 2.297 | 1 |
| records_list | latency p50 | ms | 1.591 | 1.591 | 1.591 | 1 |
| records_list | latency p95 | ms | 1.672 | 1.672 | 1.672 | 1 |
| records_list | latency p99 | ms | 1.769 | 1.769 | 1.769 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 614.856 | 614.856 | 614.856 | 1 |
| schedule_add | cpu_ms | ms | 730 | 730 | 730 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 4.592 | 4.592 | 4.592 | 1 |
| schedule_add | latency p50 | ms | 1.577 | 1.577 | 1.577 | 1 |
| schedule_add | latency p95 | ms | 1.807 | 1.807 | 1.807 | 1 |
| schedule_add | latency p99 | ms | 2.46 | 2.46 | 2.46 | 1 |
| schedule_add | logical_write_bytes | bytes | 76095934 | 76095934 | 76095934 | 1 |
| schedule_add | physical_write_bytes | bytes | 84836352 | 84836352 | 84836352 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 615.273 | 615.273 | 615.273 | 1 |
| schedule_delete | cpu_ms | ms | 690 | 690 | 690 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.341 | 4.341 | 4.341 | 1 |
| schedule_delete | latency p50 | ms | 1.428 | 1.428 | 1.428 | 1 |
| schedule_delete | latency p95 | ms | 1.629 | 1.629 | 1.629 | 1 |
| schedule_delete | latency p99 | ms | 2.425 | 2.425 | 2.425 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70617612 | 70617612 | 70617612 | 1 |
| schedule_delete | physical_write_bytes | bytes | 81174528 | 81174528 | 81174528 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 673.2 | 673.2 | 673.2 | 1 |
| schedules_list | cpu_ms | ms | 130 | 130 | 130 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.402 | 0.402 | 0.402 | 1 |
| schedules_list | latency p50 | ms | 0.297 | 0.297 | 0.297 | 1 |
| schedules_list | latency p95 | ms | 0.363 | 0.363 | 0.363 | 1 |
| schedules_list | latency p99 | ms | 0.378 | 0.378 | 0.378 | 1 |
| schedules_list | logical_write_bytes | bytes | 11328000 | 11328000 | 11328000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3058.438 | 3058.438 | 3058.438 | 1 |
| startup | data_ready max | ms | 684.785 | 684.785 | 684.785 | 1 |
| startup | data_ready p50 | ms | 663.725 | 663.725 | 663.725 | 1 |
| startup | http_ready max | ms | 72.272 | 72.272 | 72.272 | 1 |
| startup | http_ready p50 | ms | 68.084 | 68.084 | 68.084 | 1 |
| whole_run | cgroup_peak | bytes | 291602432 | 291602432 | 291602432 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 320 | 320 | 320 | 1 |
| whole_run | cpu_ms | ms | 81240 | 81240 | 81240 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 233316352 | 233316352 | 233316352 | 1 |
