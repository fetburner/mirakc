# A (x86_64-small-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T13:55:32+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16542 | 16542 | 16542 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 163745792 | 163745792 | 163745792 | 1 |
| idle | pss | bytes | 108477440 | 108477440 | 108477440 | 1 |
| idle | rss | bytes | 110862336 | 110862336 | 110862336 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 2.224 | 2.224 | 2.224 | 1 |
| program_by_id | latency p50 | ms | 0.252 | 0.252 | 0.252 | 1 |
| program_by_id | latency p95 | ms | 0.287 | 0.287 | 0.287 | 1 |
| program_by_id | latency p99 | ms | 0.321 | 0.321 | 0.321 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3577.308 | 3577.308 | 3577.308 | 1 |
| programs_all | cpu_ms | ms | 69150 | 69150 | 69150 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 100.608 | 100.608 | 100.608 | 1 |
| programs_all | latency p50 | ms | 65.394 | 65.394 | 65.394 | 1 |
| programs_all | latency p95 | ms | 79.412 | 79.412 | 79.412 | 1 |
| programs_all | latency p99 | ms | 83.119 | 83.119 | 83.119 | 1 |
| programs_all | logical_write_bytes | bytes | 20531828584 | 20531828584 | 20531828584 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.521 | 14.521 | 14.521 | 1 |
| programs_by_service | cpu_ms | ms | 890 | 890 | 890 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 4.873 | 4.873 | 4.873 | 1 |
| programs_by_service | latency p50 | ms | 1.099 | 1.099 | 1.099 | 1 |
| programs_by_service | latency p95 | ms | 1.229 | 1.229 | 1.229 | 1 |
| programs_by_service | latency p99 | ms | 1.57 | 1.57 | 1.57 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890571 | 310890571 | 310890571 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 886.289 | 886.289 | 886.289 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.444 | 0.444 | 0.444 | 1 |
| record_by_id | latency p50 | ms | 0.368 | 0.368 | 0.368 | 1 |
| record_by_id | latency p95 | ms | 0.403 | 0.403 | 0.403 | 1 |
| record_by_id | latency p99 | ms | 0.421 | 0.421 | 0.421 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2598.817 | 2598.817 | 2598.817 | 1 |
| records_list | cpu_ms | ms | 6440 | 6440 | 6440 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 12.171 | 12.171 | 12.171 | 1 |
| records_list | latency p50 | ms | 6.382 | 6.382 | 6.382 | 1 |
| records_list | latency p95 | ms | 7.02 | 7.02 | 7.02 | 1 |
| records_list | latency p99 | ms | 7.578 | 7.578 | 7.578 | 1 |
| records_list | logical_write_bytes | bytes | 129047880 | 129047880 | 129047880 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 158.142 | 158.142 | 158.142 | 1 |
| schedule_add | cpu_ms | ms | 1890 | 1890 | 1890 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.849 | 9.849 | 9.849 | 1 |
| schedule_add | latency p50 | ms | 2.517 | 2.517 | 2.517 | 1 |
| schedule_add | latency p95 | ms | 4.13 | 4.13 | 4.13 | 1 |
| schedule_add | latency p99 | ms | 5.142 | 5.142 | 5.142 | 1 |
| schedule_add | logical_write_bytes | bytes | 997741710 | 997741710 | 997741710 | 1 |
| schedule_add | physical_write_bytes | bytes | 998199296 | 998199296 | 998199296 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 376.338 | 376.338 | 376.338 | 1 |
| schedule_delete | cpu_ms | ms | 1790 | 1790 | 1790 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.265 | 10.265 | 10.265 | 1 |
| schedule_delete | latency p50 | ms | 2.282 | 2.282 | 2.282 | 1 |
| schedule_delete | latency p95 | ms | 3.72 | 3.72 | 3.72 | 1 |
| schedule_delete | latency p99 | ms | 4.631 | 4.631 | 4.631 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1003853201 | 1003853201 | 1003853201 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1005903872 | 1005903872 | 1005903872 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 423.68 | 423.68 | 423.68 | 1 |
| schedules_list | cpu_ms | ms | 180 | 180 | 180 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.507 | 0.507 | 0.507 | 1 |
| schedules_list | latency p50 | ms | 0.35 | 0.35 | 0.35 | 1 |
| schedules_list | latency p95 | ms | 0.384 | 0.384 | 0.384 | 1 |
| schedules_list | latency p99 | ms | 0.407 | 0.407 | 0.407 | 1 |
| schedules_list | logical_write_bytes | bytes | 13924000 | 13924000 | 13924000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2661.644 | 2661.644 | 2661.644 | 1 |
| startup | data_ready max | ms | 714.461 | 714.461 | 714.461 | 1 |
| startup | data_ready p50 | ms | 696.925 | 696.925 | 696.925 | 1 |
| startup | http_ready max | ms | 64.139 | 64.139 | 64.139 | 1 |
| startup | http_ready p50 | ms | 55.641 | 55.641 | 55.641 | 1 |
| whole_run | cgroup_peak | bytes | 256155648 | 256155648 | 256155648 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 88990 | 88990 | 88990 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 197599232 | 197599232 | 197599232 | 1 |
