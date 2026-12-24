# B-delete (x86_64-small-r1)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:57:40+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2945024 | 2945024 | 2945024 | 1 |
| idle | cgroup_current | bytes | 162787328 | 162787328 | 162787328 | 1 |
| idle | pss | bytes | 107689984 | 107689984 | 107689984 | 1 |
| idle | rss | bytes | 110202880 | 110202880 | 110202880 | 1 |
| program_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.364 | 0.364 | 0.364 | 1 |
| program_by_id | latency p50 | ms | 0.184 | 0.184 | 0.184 | 1 |
| program_by_id | latency p95 | ms | 0.262 | 0.262 | 0.262 | 1 |
| program_by_id | latency p99 | ms | 0.29 | 0.29 | 0.29 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 4598.566 | 4598.566 | 4598.566 | 1 |
| programs_all | cpu_ms | ms | 66310 | 66310 | 66310 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 81.426 | 81.426 | 81.426 | 1 |
| programs_all | latency p50 | ms | 64.698 | 64.698 | 64.698 | 1 |
| programs_all | latency p95 | ms | 75.04 | 75.04 | 75.04 | 1 |
| programs_all | latency p99 | ms | 77.14 | 77.14 | 77.14 | 1 |
| programs_all | logical_write_bytes | bytes | 20531866824 | 20531866824 | 20531866824 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.836 | 14.836 | 14.836 | 1 |
| programs_by_service | cpu_ms | ms | 880 | 880 | 880 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.324 | 2.324 | 2.324 | 1 |
| programs_by_service | latency p50 | ms | 1.034 | 1.034 | 1.034 | 1 |
| programs_by_service | latency p95 | ms | 1.154 | 1.154 | 1.154 | 1 |
| programs_by_service | latency p99 | ms | 1.28 | 1.28 | 1.28 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890571 | 310890571 | 310890571 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 938.13 | 938.13 | 938.13 | 1 |
| record_by_id | cpu_ms | ms | 180 | 180 | 180 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.525 | 0.525 | 0.525 | 1 |
| record_by_id | latency p50 | ms | 0.32 | 0.32 | 0.32 | 1 |
| record_by_id | latency p95 | ms | 0.376 | 0.376 | 0.376 | 1 |
| record_by_id | latency p99 | ms | 0.391 | 0.391 | 0.391 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2907.826 | 2907.826 | 2907.826 | 1 |
| records_list | cpu_ms | ms | 1250 | 1250 | 1250 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.39 | 2.39 | 2.39 | 1 |
| records_list | latency p50 | ms | 1.44 | 1.44 | 1.44 | 1 |
| records_list | latency p95 | ms | 1.57 | 1.57 | 1.57 | 1 |
| records_list | latency p99 | ms | 1.619 | 1.619 | 1.619 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 682.03 | 682.03 | 682.03 | 1 |
| schedule_add | cpu_ms | ms | 690 | 690 | 690 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 3.573 | 3.573 | 3.573 | 1 |
| schedule_add | latency p50 | ms | 1.578 | 1.578 | 1.578 | 1 |
| schedule_add | latency p95 | ms | 1.877 | 1.877 | 1.877 | 1 |
| schedule_add | latency p99 | ms | 2.192 | 2.192 | 2.192 | 1 |
| schedule_add | logical_write_bytes | bytes | 76363291 | 76363291 | 76363291 | 1 |
| schedule_add | physical_write_bytes | bytes | 85106688 | 85106688 | 85106688 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 615.018 | 615.018 | 615.018 | 1 |
| schedule_delete | cpu_ms | ms | 660 | 660 | 660 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 2.623 | 2.623 | 2.623 | 1 |
| schedule_delete | latency p50 | ms | 1.464 | 1.464 | 1.464 | 1 |
| schedule_delete | latency p95 | ms | 1.757 | 1.757 | 1.757 | 1 |
| schedule_delete | latency p99 | ms | 1.971 | 1.971 | 1.971 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70574524 | 70574524 | 70574524 | 1 |
| schedule_delete | physical_write_bytes | bytes | 80990208 | 80990208 | 80990208 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 659.795 | 659.795 | 659.795 | 1 |
| schedules_list | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.301 | 0.301 | 0.301 | 1 |
| schedules_list | latency p50 | ms | 0.211 | 0.211 | 0.211 | 1 |
| schedules_list | latency p95 | ms | 0.239 | 0.239 | 0.239 | 1 |
| schedules_list | latency p99 | ms | 0.256 | 0.256 | 0.256 | 1 |
| schedules_list | logical_write_bytes | bytes | 12564000 | 12564000 | 12564000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4342.945 | 4342.945 | 4342.945 | 1 |
| startup | data_ready max | ms | 557.531 | 557.531 | 557.531 | 1 |
| startup | data_ready p50 | ms | 540.86 | 540.86 | 540.86 | 1 |
| startup | http_ready max | ms | 66.821 | 66.821 | 66.821 | 1 |
| startup | http_ready p50 | ms | 64.349 | 64.349 | 64.349 | 1 |
| whole_run | cgroup_peak | bytes | 256995328 | 256995328 | 256995328 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 77440 | 77440 | 77440 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 199016448 | 199016448 | 199016448 | 1 |
