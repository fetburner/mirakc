# B-wal (x86_64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T22:22:10+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2945024 | 2945024 | 2945024 | 1 |
| idle | cgroup_current | bytes | 173797376 | 173797376 | 173797376 | 1 |
| idle | pss | bytes | 118320128 | 118320128 | 118320128 | 1 |
| idle | rss | bytes | 120762368 | 120762368 | 120762368 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.352 | 0.352 | 0.352 | 1 |
| program_by_id | latency p50 | ms | 0.249 | 0.249 | 0.249 | 1 |
| program_by_id | latency p95 | ms | 0.317 | 0.317 | 0.317 | 1 |
| program_by_id | latency p99 | ms | 0.331 | 0.331 | 0.331 | 1 |
| program_by_id | logical_write_bytes | bytes | 1382072 | 1382072 | 1382072 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3571.624 | 3571.624 | 3571.624 | 1 |
| programs_all | cpu_ms | ms | 62700 | 62700 | 62700 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 88.057 | 88.057 | 88.057 | 1 |
| programs_all | latency p50 | ms | 59.657 | 59.657 | 59.657 | 1 |
| programs_all | latency p95 | ms | 70.819 | 70.819 | 70.819 | 1 |
| programs_all | latency p99 | ms | 73.766 | 73.766 | 73.766 | 1 |
| programs_all | logical_write_bytes | bytes | 20531832600 | 20531832600 | 20531832600 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 16.04 | 16.04 | 16.04 | 1 |
| programs_by_service | cpu_ms | ms | 800 | 800 | 800 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.971 | 2.971 | 2.971 | 1 |
| programs_by_service | latency p50 | ms | 1.001 | 1.001 | 1.001 | 1 |
| programs_by_service | latency p95 | ms | 1.111 | 1.111 | 1.111 | 1 |
| programs_by_service | latency p99 | ms | 1.174 | 1.174 | 1.174 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310824884 | 310824884 | 310824884 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 971.468 | 971.468 | 971.468 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.477 | 0.477 | 0.477 | 1 |
| record_by_id | latency p50 | ms | 0.352 | 0.352 | 0.352 | 1 |
| record_by_id | latency p95 | ms | 0.4 | 0.4 | 0.4 | 1 |
| record_by_id | latency p99 | ms | 0.427 | 0.427 | 0.427 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482843 | 1482843 | 1482843 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2641.226 | 2641.226 | 2641.226 | 1 |
| records_list | cpu_ms | ms | 1440 | 1440 | 1440 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.207 | 2.207 | 2.207 | 1 |
| records_list | latency p50 | ms | 1.596 | 1.596 | 1.596 | 1 |
| records_list | latency p95 | ms | 1.651 | 1.651 | 1.651 | 1 |
| records_list | latency p99 | ms | 1.698 | 1.698 | 1.698 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 615.468 | 615.468 | 615.468 | 1 |
| schedule_add | cpu_ms | ms | 440 | 440 | 440 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 3.287 | 3.287 | 3.287 | 1 |
| schedule_add | latency p50 | ms | 0.758 | 0.758 | 0.758 | 1 |
| schedule_add | latency p95 | ms | 0.895 | 0.895 | 0.895 | 1 |
| schedule_add | latency p99 | ms | 1.852 | 1.852 | 1.852 | 1 |
| schedule_add | logical_write_bytes | bytes | 46208372 | 46208372 | 46208372 | 1 |
| schedule_add | physical_write_bytes | bytes | 48758784 | 48758784 | 48758784 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1253.429 | 1253.429 | 1253.429 | 1 |
| schedule_delete | cpu_ms | ms | 410 | 410 | 410 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 3.185 | 3.185 | 3.185 | 1 |
| schedule_delete | latency p50 | ms | 0.659 | 0.659 | 0.659 | 1 |
| schedule_delete | latency p95 | ms | 0.771 | 0.771 | 0.771 | 1 |
| schedule_delete | latency p99 | ms | 1.808 | 1.808 | 1.808 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39807340 | 39807340 | 39807340 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44134400 | 44134400 | 44134400 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1461.189 | 1461.189 | 1461.189 | 1 |
| schedules_list | cpu_ms | ms | 120 | 120 | 120 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.441 | 0.441 | 0.441 | 1 |
| schedules_list | latency p50 | ms | 0.288 | 0.288 | 0.288 | 1 |
| schedules_list | latency p95 | ms | 0.319 | 0.319 | 0.319 | 1 |
| schedules_list | latency p99 | ms | 0.334 | 0.334 | 0.334 | 1 |
| schedules_list | logical_write_bytes | bytes | 14086000 | 14086000 | 14086000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3212.362 | 3212.362 | 3212.362 | 1 |
| startup | data_ready max | ms | 644.708 | 644.708 | 644.708 | 1 |
| startup | data_ready p50 | ms | 633.141 | 633.141 | 633.141 | 1 |
| startup | http_ready max | ms | 65.86 | 65.86 | 65.86 | 1 |
| startup | http_ready p50 | ms | 59.888 | 59.888 | 59.888 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 300 | 300 | 300 | 1 |
| whole_run | cpu_ms | ms | 73480 | 73480 | 73480 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 239177728 | 239177728 | 239177728 | 1 |
