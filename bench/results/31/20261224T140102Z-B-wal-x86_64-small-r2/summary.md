# B-wal (x86_64-small-r2)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:01:02+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2945024 | 2945024 | 2945024 | 1 |
| idle | cgroup_current | bytes | 174276608 | 174276608 | 174276608 | 1 |
| idle | pss | bytes | 118525952 | 118525952 | 118525952 | 1 |
| idle | rss | bytes | 120889344 | 120889344 | 120889344 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.305 | 0.305 | 0.305 | 1 |
| program_by_id | latency p50 | ms | 0.249 | 0.249 | 0.249 | 1 |
| program_by_id | latency p95 | ms | 0.277 | 0.277 | 0.277 | 1 |
| program_by_id | latency p99 | ms | 0.285 | 0.285 | 0.285 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3683.16 | 3683.16 | 3683.16 | 1 |
| programs_all | cpu_ms | ms | 71120 | 71120 | 71120 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 92.55 | 92.55 | 92.55 | 1 |
| programs_all | latency p50 | ms | 66.167 | 66.167 | 66.167 | 1 |
| programs_all | latency p95 | ms | 85.008 | 85.008 | 85.008 | 1 |
| programs_all | latency p99 | ms | 87.975 | 87.975 | 87.975 | 1 |
| programs_all | logical_write_bytes | bytes | 20531851424 | 20531851424 | 20531851424 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.09 | 14.09 | 14.09 | 1 |
| programs_by_service | cpu_ms | ms | 820 | 820 | 820 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.582 | 1.582 | 1.582 | 1 |
| programs_by_service | latency p50 | ms | 1.006 | 1.006 | 1.006 | 1 |
| programs_by_service | latency p95 | ms | 1.107 | 1.107 | 1.107 | 1 |
| programs_by_service | latency p99 | ms | 1.163 | 1.163 | 1.163 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890571 | 310890571 | 310890571 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 968.565 | 968.565 | 968.565 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.064 | 1.064 | 1.064 | 1 |
| record_by_id | latency p50 | ms | 0.373 | 0.373 | 0.373 | 1 |
| record_by_id | latency p95 | ms | 0.415 | 0.415 | 0.415 | 1 |
| record_by_id | latency p99 | ms | 0.786 | 0.786 | 0.786 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2487.161 | 2487.161 | 2487.161 | 1 |
| records_list | cpu_ms | ms | 1390 | 1390 | 1390 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.753 | 1.753 | 1.753 | 1 |
| records_list | latency p50 | ms | 1.533 | 1.533 | 1.533 | 1 |
| records_list | latency p95 | ms | 1.614 | 1.614 | 1.614 | 1 |
| records_list | latency p99 | ms | 1.648 | 1.648 | 1.648 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 640.465 | 640.465 | 640.465 | 1 |
| schedule_add | cpu_ms | ms | 470 | 470 | 470 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 3.553 | 3.553 | 3.553 | 1 |
| schedule_add | latency p50 | ms | 0.807 | 0.807 | 0.807 | 1 |
| schedule_add | latency p95 | ms | 0.958 | 0.958 | 0.958 | 1 |
| schedule_add | latency p99 | ms | 2.002 | 2.002 | 2.002 | 1 |
| schedule_add | logical_write_bytes | bytes | 46609150 | 46609150 | 46609150 | 1 |
| schedule_add | physical_write_bytes | bytes | 49291264 | 49291264 | 49291264 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1174.507 | 1174.507 | 1174.507 | 1 |
| schedule_delete | cpu_ms | ms | 410 | 410 | 410 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 3.41 | 3.41 | 3.41 | 1 |
| schedule_delete | latency p50 | ms | 0.68 | 0.68 | 0.68 | 1 |
| schedule_delete | latency p95 | ms | 0.792 | 0.792 | 0.792 | 1 |
| schedule_delete | latency p99 | ms | 2.204 | 2.204 | 2.204 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39552044 | 39552044 | 39552044 | 1 |
| schedule_delete | physical_write_bytes | bytes | 43950080 | 43950080 | 43950080 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1403.486 | 1403.486 | 1403.486 | 1 |
| schedules_list | cpu_ms | ms | 130 | 130 | 130 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.385 | 0.385 | 0.385 | 1 |
| schedules_list | latency p50 | ms | 0.285 | 0.285 | 0.285 | 1 |
| schedules_list | latency p95 | ms | 0.316 | 0.316 | 0.316 | 1 |
| schedules_list | latency p99 | ms | 0.333 | 0.333 | 0.333 | 1 |
| schedules_list | logical_write_bytes | bytes | 11328000 | 11328000 | 11328000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3248.274 | 3248.274 | 3248.274 | 1 |
| startup | data_ready max | ms | 695.648 | 695.648 | 695.648 | 1 |
| startup | data_ready p50 | ms | 647.404 | 647.404 | 647.404 | 1 |
| startup | http_ready max | ms | 75.158 | 75.158 | 75.158 | 1 |
| startup | http_ready p50 | ms | 69.755 | 69.755 | 69.755 | 1 |
| whole_run | cgroup_peak | bytes | 294260736 | 294260736 | 294260736 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 300 | 300 | 300 | 1 |
| whole_run | cpu_ms | ms | 82010 | 82010 | 82010 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 235671552 | 235671552 | 235671552 | 1 |
