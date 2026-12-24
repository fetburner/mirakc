# A-prime (aarch64-small-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:01:32+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 24858022 | 24858022 | 24858022 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16835 | 16835 | 16835 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 163598336 | 163598336 | 163598336 | 1 |
| idle | pss | bytes | 107860992 | 107860992 | 107860992 | 1 |
| idle | rss | bytes | 109539328 | 109539328 | 109539328 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.372 | 0.372 | 0.372 | 1 |
| program_by_id | latency p50 | ms | 0.281 | 0.281 | 0.281 | 1 |
| program_by_id | latency p95 | ms | 0.313 | 0.313 | 0.313 | 1 |
| program_by_id | latency p99 | ms | 0.326 | 0.326 | 0.326 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393834 | 1393834 | 1393834 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3292.645 | 3292.645 | 3292.645 | 1 |
| programs_all | cpu_ms | ms | 53400 | 53400 | 53400 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 75.834 | 75.834 | 75.834 | 1 |
| programs_all | latency p50 | ms | 50.121 | 50.121 | 50.121 | 1 |
| programs_all | latency p95 | ms | 58.071 | 58.071 | 58.071 | 1 |
| programs_all | latency p99 | ms | 63.784 | 63.784 | 63.784 | 1 |
| programs_all | logical_write_bytes | bytes | 18313586640 | 18313586640 | 18313586640 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.673 | 19.673 | 19.673 | 1 |
| programs_by_service | cpu_ms | ms | 730 | 730 | 730 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.176 | 1.176 | 1.176 | 1 |
| programs_by_service | latency p50 | ms | 0.914 | 0.914 | 0.914 | 1 |
| programs_by_service | latency p95 | ms | 1.055 | 1.055 | 1.055 | 1 |
| programs_by_service | latency p99 | ms | 1.116 | 1.116 | 1.116 | 1 |
| programs_by_service | logical_write_bytes | bytes | 277582543 | 277582543 | 277582543 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1051.613 | 1051.613 | 1051.613 | 1 |
| record_by_id | cpu_ms | ms | 190 | 190 | 190 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.5 | 0.5 | 0.5 | 1 |
| record_by_id | latency p50 | ms | 0.365 | 0.365 | 0.365 | 1 |
| record_by_id | latency p95 | ms | 0.428 | 0.428 | 0.428 | 1 |
| record_by_id | latency p99 | ms | 0.455 | 0.455 | 0.455 | 1 |
| record_by_id | logical_write_bytes | bytes | 1476386 | 1476386 | 1476386 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2537.788 | 2537.788 | 2537.788 | 1 |
| records_list | cpu_ms | ms | 1690 | 1690 | 1690 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.103 | 2.103 | 2.103 | 1 |
| records_list | latency p50 | ms | 1.904 | 1.904 | 1.904 | 1 |
| records_list | latency p95 | ms | 1.965 | 1.965 | 1.965 | 1 |
| records_list | latency p99 | ms | 2.008 | 2.008 | 2.008 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 520.652 | 520.652 | 520.652 | 1 |
| schedule_add | cpu_ms | ms | 2060 | 2060 | 2060 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.491 | 9.491 | 9.491 | 1 |
| schedule_add | latency p50 | ms | 2.938 | 2.938 | 2.938 | 1 |
| schedule_add | latency p95 | ms | 5.785 | 5.785 | 5.785 | 1 |
| schedule_add | latency p99 | ms | 6.446 | 6.446 | 6.446 | 1 |
| schedule_add | logical_write_bytes | bytes | 1003208350 | 1003208350 | 1003208350 | 1 |
| schedule_add | physical_write_bytes | bytes | 1003732992 | 1003732992 | 1003732992 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 309.513 | 309.513 | 309.513 | 1 |
| schedule_delete | cpu_ms | ms | 2020 | 2020 | 2020 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 14.465 | 14.465 | 14.465 | 1 |
| schedule_delete | latency p50 | ms | 2.693 | 2.693 | 2.693 | 1 |
| schedule_delete | latency p95 | ms | 6.156 | 6.156 | 6.156 | 1 |
| schedule_delete | latency p99 | ms | 7.973 | 7.973 | 7.973 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1010036231 | 1010036231 | 1010036231 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1012146176 | 1012146176 | 1012146176 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 320.665 | 320.665 | 320.665 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.483 | 0.483 | 0.483 | 1 |
| schedules_list | latency p50 | ms | 0.339 | 0.339 | 0.339 | 1 |
| schedules_list | latency p95 | ms | 0.375 | 0.375 | 0.375 | 1 |
| schedules_list | latency p99 | ms | 0.393 | 0.393 | 0.393 | 1 |
| schedules_list | logical_write_bytes | bytes | 14196000 | 14196000 | 14196000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2760.686 | 2760.686 | 2760.686 | 1 |
| startup | data_ready max | ms | 500.226 | 500.226 | 500.226 | 1 |
| startup | data_ready p50 | ms | 490.817 | 490.817 | 490.817 | 1 |
| startup | http_ready max | ms | 65.283 | 65.283 | 65.283 | 1 |
| startup | http_ready p50 | ms | 53.269 | 53.269 | 53.269 | 1 |
| whole_run | cgroup_peak | bytes | 275951616 | 275951616 | 275951616 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 66630 | 66630 | 66630 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 216973312 | 216973312 | 216973312 | 1 |
