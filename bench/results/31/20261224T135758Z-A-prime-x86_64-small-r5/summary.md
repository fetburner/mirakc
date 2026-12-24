# A-prime (x86_64-small-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T13:57:58+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16539 | 16539 | 16539 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 165281792 | 165281792 | 165281792 | 1 |
| idle | pss | bytes | 109616128 | 109616128 | 109616128 | 1 |
| idle | rss | bytes | 112001024 | 112001024 | 112001024 | 1 |
| program_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 1.657 | 1.657 | 1.657 | 1 |
| program_by_id | latency p50 | ms | 0.303 | 0.303 | 0.303 | 1 |
| program_by_id | latency p95 | ms | 0.34 | 0.34 | 0.34 | 1 |
| program_by_id | latency p99 | ms | 0.388 | 0.388 | 0.388 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3167.063 | 3167.063 | 3167.063 | 1 |
| programs_all | cpu_ms | ms | 66370 | 66370 | 66370 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 86.713 | 86.713 | 86.713 | 1 |
| programs_all | latency p50 | ms | 61.817 | 61.817 | 61.817 | 1 |
| programs_all | latency p95 | ms | 77.304 | 77.304 | 77.304 | 1 |
| programs_all | latency p99 | ms | 81.082 | 81.082 | 81.082 | 1 |
| programs_all | logical_write_bytes | bytes | 20531842232 | 20531842232 | 20531842232 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.119 | 15.119 | 15.119 | 1 |
| programs_by_service | cpu_ms | ms | 840 | 840 | 840 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.441 | 1.441 | 1.441 | 1 |
| programs_by_service | latency p50 | ms | 1.036 | 1.036 | 1.036 | 1 |
| programs_by_service | latency p95 | ms | 1.18 | 1.18 | 1.18 | 1 |
| programs_by_service | latency p99 | ms | 1.249 | 1.249 | 1.249 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890571 | 310890571 | 310890571 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 936.067 | 936.067 | 936.067 | 1 |
| record_by_id | cpu_ms | ms | 200 | 200 | 200 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 5.408 | 5.408 | 5.408 | 1 |
| record_by_id | latency p50 | ms | 0.356 | 0.356 | 0.356 | 1 |
| record_by_id | latency p95 | ms | 0.402 | 0.402 | 0.402 | 1 |
| record_by_id | latency p99 | ms | 0.42 | 0.42 | 0.42 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2606.202 | 2606.202 | 2606.202 | 1 |
| records_list | cpu_ms | ms | 2400 | 2400 | 2400 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.962 | 5.962 | 5.962 | 1 |
| records_list | latency p50 | ms | 2.565 | 2.565 | 2.565 | 1 |
| records_list | latency p95 | ms | 2.677 | 2.677 | 2.677 | 1 |
| records_list | latency p99 | ms | 2.873 | 2.873 | 2.873 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 384.034 | 384.034 | 384.034 | 1 |
| schedule_add | cpu_ms | ms | 1900 | 1900 | 1900 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 12.325 | 12.325 | 12.325 | 1 |
| schedule_add | latency p50 | ms | 2.64 | 2.64 | 2.64 | 1 |
| schedule_add | latency p95 | ms | 4.319 | 4.319 | 4.319 | 1 |
| schedule_add | latency p99 | ms | 5.643 | 5.643 | 5.643 | 1 |
| schedule_add | logical_write_bytes | bytes | 997738278 | 997738278 | 997738278 | 1 |
| schedule_add | physical_write_bytes | bytes | 998199296 | 998199296 | 998199296 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 352.213 | 352.213 | 352.213 | 1 |
| schedule_delete | cpu_ms | ms | 1920 | 1920 | 1920 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 11.767 | 11.767 | 11.767 | 1 |
| schedule_delete | latency p50 | ms | 2.517 | 2.517 | 2.517 | 1 |
| schedule_delete | latency p95 | ms | 4.329 | 4.329 | 4.329 | 1 |
| schedule_delete | latency p99 | ms | 5.733 | 5.733 | 5.733 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1003849925 | 1003849925 | 1003849925 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1005903872 | 1005903872 | 1005903872 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 373.304 | 373.304 | 373.304 | 1 |
| schedules_list | cpu_ms | ms | 130 | 130 | 130 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.437 | 0.437 | 0.437 | 1 |
| schedules_list | latency p50 | ms | 0.305 | 0.305 | 0.305 | 1 |
| schedules_list | latency p95 | ms | 0.339 | 0.339 | 0.339 | 1 |
| schedules_list | latency p99 | ms | 0.358 | 0.358 | 0.358 | 1 |
| schedules_list | logical_write_bytes | bytes | 13921000 | 13921000 | 13921000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3044.257 | 3044.257 | 3044.257 | 1 |
| startup | data_ready max | ms | 718.232 | 718.232 | 718.232 | 1 |
| startup | data_ready p50 | ms | 687.155 | 687.155 | 687.155 | 1 |
| startup | http_ready max | ms | 64.368 | 64.368 | 64.368 | 1 |
| startup | http_ready p50 | ms | 58.343 | 58.343 | 58.343 | 1 |
| whole_run | cgroup_peak | bytes | 263524352 | 263524352 | 263524352 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 320 | 320 | 320 | 1 |
| whole_run | cpu_ms | ms | 81710 | 81710 | 81710 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 204918784 | 204918784 | 204918784 | 1 |
