# A-prime (x86_64-small-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:18:55+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17767 | 17767 | 17767 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 164118528 | 164118528 | 164118528 | 1 |
| idle | pss | bytes | 108751872 | 108751872 | 108751872 | 1 |
| idle | rss | bytes | 111243264 | 111243264 | 111243264 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.31 | 0.31 | 0.31 | 1 |
| program_by_id | latency p50 | ms | 0.107 | 0.107 | 0.107 | 1 |
| program_by_id | latency p95 | ms | 0.134 | 0.134 | 0.134 | 1 |
| program_by_id | latency p99 | ms | 0.149 | 0.149 | 0.149 | 1 |
| program_by_id | logical_write_bytes | bytes | 1391074 | 1391074 | 1391074 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8411.505 | 8411.505 | 8411.505 | 1 |
| programs_all | cpu_ms | ms | 48860 | 48860 | 48860 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 67.305 | 67.305 | 67.305 | 1 |
| programs_all | latency p50 | ms | 49.06 | 49.06 | 49.06 | 1 |
| programs_all | latency p95 | ms | 59.209 | 59.209 | 59.209 | 1 |
| programs_all | latency p99 | ms | 61.366 | 61.366 | 61.366 | 1 |
| programs_all | logical_write_bytes | bytes | 20531871584 | 20531871584 | 20531871584 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 20.076 | 20.076 | 20.076 | 1 |
| programs_by_service | cpu_ms | ms | 610 | 610 | 610 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.026 | 1.026 | 1.026 | 1 |
| programs_by_service | latency p50 | ms | 0.747 | 0.747 | 0.747 | 1 |
| programs_by_service | latency p95 | ms | 0.834 | 0.834 | 0.834 | 1 |
| programs_by_service | latency p99 | ms | 0.881 | 0.881 | 0.881 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310885224 | 310885224 | 310885224 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1303.494 | 1303.494 | 1303.494 | 1 |
| record_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.397 | 0.397 | 0.397 | 1 |
| record_by_id | latency p50 | ms | 0.168 | 0.168 | 0.168 | 1 |
| record_by_id | latency p95 | ms | 0.212 | 0.212 | 0.212 | 1 |
| record_by_id | latency p99 | ms | 0.231 | 0.231 | 0.231 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480271 | 1480271 | 1480271 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5554.442 | 5554.442 | 5554.442 | 1 |
| records_list | cpu_ms | ms | 1210 | 1210 | 1210 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.679 | 1.679 | 1.679 | 1 |
| records_list | latency p50 | ms | 1.367 | 1.367 | 1.367 | 1 |
| records_list | latency p95 | ms | 1.449 | 1.449 | 1.449 | 1 |
| records_list | latency p99 | ms | 1.484 | 1.484 | 1.484 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 731.859 | 731.859 | 731.859 | 1 |
| schedule_add | cpu_ms | ms | 1450 | 1450 | 1450 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.994 | 8.994 | 8.994 | 1 |
| schedule_add | latency p50 | ms | 2.307 | 2.307 | 2.307 | 1 |
| schedule_add | latency p95 | ms | 8.019 | 8.019 | 8.019 | 1 |
| schedule_add | latency p99 | ms | 8.47 | 8.47 | 8.47 | 1 |
| schedule_add | logical_write_bytes | bytes | 1007355815 | 1007355815 | 1007355815 | 1 |
| schedule_add | physical_write_bytes | bytes | 1007890432 | 1007890432 | 1007890432 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 260.463 | 260.463 | 260.463 | 1 |
| schedule_delete | cpu_ms | ms | 1380 | 1380 | 1380 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.147 | 10.147 | 10.147 | 1 |
| schedule_delete | latency p50 | ms | 3.195 | 3.195 | 3.195 | 1 |
| schedule_delete | latency p95 | ms | 6.452 | 6.452 | 6.452 | 1 |
| schedule_delete | latency p99 | ms | 6.892 | 6.892 | 6.892 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1014770377 | 1014770377 | 1014770377 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1016901632 | 1016901632 | 1016901632 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 277.743 | 277.743 | 277.743 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.261 | 0.261 | 0.261 | 1 |
| schedules_list | latency p50 | ms | 0.132 | 0.132 | 0.132 | 1 |
| schedules_list | latency p95 | ms | 0.156 | 0.156 | 0.156 | 1 |
| schedules_list | latency p99 | ms | 0.166 | 0.166 | 0.166 | 1 |
| schedules_list | logical_write_bytes | bytes | 15172000 | 15172000 | 15172000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 7017.978 | 7017.978 | 7017.978 | 1 |
| startup | data_ready max | ms | 427.09 | 427.09 | 427.09 | 1 |
| startup | data_ready p50 | ms | 415.068 | 415.068 | 415.068 | 1 |
| startup | http_ready max | ms | 57.595 | 57.595 | 57.595 | 1 |
| startup | http_ready p50 | ms | 48.925 | 48.925 | 48.925 | 1 |
| whole_run | cgroup_peak | bytes | 261111808 | 261111808 | 261111808 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 58690 | 58690 | 58690 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 202690560 | 202690560 | 202690560 | 1 |
