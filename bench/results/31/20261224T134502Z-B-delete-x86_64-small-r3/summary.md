# B-delete (x86_64-small-r3)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:45:02+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 3006464 | 3006464 | 3006464 | 1 |
| idle | cgroup_current | bytes | 167854080 | 167854080 | 167854080 | 1 |
| idle | pss | bytes | 112623616 | 112623616 | 112623616 | 1 |
| idle | rss | bytes | 115183616 | 115183616 | 115183616 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.236 | 0.236 | 0.236 | 1 |
| program_by_id | latency p50 | ms | 0.107 | 0.107 | 0.107 | 1 |
| program_by_id | latency p95 | ms | 0.129 | 0.129 | 0.129 | 1 |
| program_by_id | latency p99 | ms | 0.14 | 0.14 | 0.14 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8522.924 | 8522.924 | 8522.924 | 1 |
| programs_all | cpu_ms | ms | 49590 | 49590 | 49590 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 64.679 | 64.679 | 64.679 | 1 |
| programs_all | latency p50 | ms | 49.503 | 49.503 | 49.503 | 1 |
| programs_all | latency p95 | ms | 58.123 | 58.123 | 58.123 | 1 |
| programs_all | latency p99 | ms | 60.664 | 60.664 | 60.664 | 1 |
| programs_all | logical_write_bytes | bytes | 20531871792 | 20531871792 | 20531871792 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.749 | 19.749 | 19.749 | 1 |
| programs_by_service | cpu_ms | ms | 540 | 540 | 540 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.464 | 1.464 | 1.464 | 1 |
| programs_by_service | latency p50 | ms | 0.678 | 0.678 | 0.678 | 1 |
| programs_by_service | latency p95 | ms | 0.759 | 0.759 | 0.759 | 1 |
| programs_by_service | latency p99 | ms | 0.801 | 0.801 | 0.801 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890587 | 310890587 | 310890587 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1431.58 | 1431.58 | 1431.58 | 1 |
| record_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.374 | 0.374 | 0.374 | 1 |
| record_by_id | latency p50 | ms | 0.186 | 0.186 | 0.186 | 1 |
| record_by_id | latency p95 | ms | 0.227 | 0.227 | 0.227 | 1 |
| record_by_id | latency p99 | ms | 0.243 | 0.243 | 0.243 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5059.534 | 5059.534 | 5059.534 | 1 |
| records_list | cpu_ms | ms | 800 | 800 | 800 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.064 | 1.064 | 1.064 | 1 |
| records_list | latency p50 | ms | 0.921 | 0.921 | 0.921 | 1 |
| records_list | latency p95 | ms | 0.973 | 0.973 | 0.973 | 1 |
| records_list | latency p99 | ms | 0.993 | 0.993 | 0.993 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1068.547 | 1068.547 | 1068.547 | 1 |
| schedule_add | cpu_ms | ms | 500 | 500 | 500 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 1.085 | 1.085 | 1.085 | 1 |
| schedule_add | latency p50 | ms | 0.913 | 0.913 | 0.913 | 1 |
| schedule_add | latency p95 | ms | 1.007 | 1.007 | 1.007 | 1 |
| schedule_add | latency p99 | ms | 1.046 | 1.046 | 1.046 | 1 |
| schedule_add | logical_write_bytes | bytes | 76426344 | 76426344 | 76426344 | 1 |
| schedule_add | physical_write_bytes | bytes | 85123072 | 85123072 | 85123072 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1075.98 | 1075.98 | 1075.98 | 1 |
| schedule_delete | cpu_ms | ms | 450 | 450 | 450 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.93 | 1.93 | 1.93 | 1 |
| schedule_delete | latency p50 | ms | 0.815 | 0.815 | 0.815 | 1 |
| schedule_delete | latency p95 | ms | 0.903 | 0.903 | 0.903 | 1 |
| schedule_delete | latency p99 | ms | 0.93 | 0.93 | 0.93 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70506076 | 70506076 | 70506076 | 1 |
| schedule_delete | physical_write_bytes | bytes | 80994304 | 80994304 | 80994304 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1198.817 | 1198.817 | 1198.817 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.325 | 0.325 | 0.325 | 1 |
| schedules_list | latency p50 | ms | 0.142 | 0.142 | 0.142 | 1 |
| schedules_list | latency p95 | ms | 0.179 | 0.179 | 0.179 | 1 |
| schedules_list | latency p99 | ms | 0.199 | 0.199 | 0.199 | 1 |
| schedules_list | logical_write_bytes | bytes | 15654000 | 15654000 | 15654000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6424.289 | 6424.289 | 6424.289 | 1 |
| startup | data_ready max | ms | 416.143 | 416.143 | 416.143 | 1 |
| startup | data_ready p50 | ms | 413.932 | 413.932 | 413.932 | 1 |
| startup | http_ready max | ms | 61.464 | 61.464 | 61.464 | 1 |
| startup | http_ready p50 | ms | 54.596 | 54.596 | 54.596 | 1 |
| whole_run | cgroup_peak | bytes | 266194944 | 266194944 | 266194944 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 57820 | 57820 | 57820 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 208048128 | 208048128 | 208048128 | 1 |
