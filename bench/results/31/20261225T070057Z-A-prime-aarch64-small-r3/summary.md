# A-prime (aarch64-small-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:00:58+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15847 | 15847 | 15847 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 159535104 | 159535104 | 159535104 | 1 |
| idle | pss | bytes | 104688640 | 104688640 | 104688640 | 1 |
| idle | rss | bytes | 106364928 | 106364928 | 106364928 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.443 | 0.443 | 0.443 | 1 |
| program_by_id | latency p50 | ms | 0.286 | 0.286 | 0.286 | 1 |
| program_by_id | latency p95 | ms | 0.323 | 0.323 | 0.323 | 1 |
| program_by_id | latency p99 | ms | 0.342 | 0.342 | 0.342 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377323 | 1377323 | 1377323 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3223.104 | 3223.104 | 3223.104 | 1 |
| programs_all | cpu_ms | ms | 57210 | 57210 | 57210 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 76.779 | 76.779 | 76.779 | 1 |
| programs_all | latency p50 | ms | 54.84 | 54.84 | 54.84 | 1 |
| programs_all | latency p95 | ms | 59.51 | 59.51 | 59.51 | 1 |
| programs_all | latency p99 | ms | 61.485 | 61.485 | 61.485 | 1 |
| programs_all | logical_write_bytes | bytes | 20531737112 | 20531737112 | 20531737112 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.174 | 18.174 | 18.174 | 1 |
| programs_by_service | cpu_ms | ms | 880 | 880 | 880 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.34 | 1.34 | 1.34 | 1 |
| programs_by_service | latency p50 | ms | 1.075 | 1.075 | 1.075 | 1 |
| programs_by_service | latency p95 | ms | 1.205 | 1.205 | 1.205 | 1 |
| programs_by_service | latency p99 | ms | 1.258 | 1.258 | 1.258 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310745848 | 310745848 | 310745848 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 904.154 | 904.154 | 904.154 | 1 |
| record_by_id | cpu_ms | ms | 200 | 200 | 200 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.102 | 1.102 | 1.102 | 1 |
| record_by_id | latency p50 | ms | 0.391 | 0.391 | 0.391 | 1 |
| record_by_id | latency p95 | ms | 0.485 | 0.485 | 0.485 | 1 |
| record_by_id | latency p99 | ms | 0.517 | 0.517 | 0.517 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485275 | 1485275 | 1485275 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2377.583 | 2377.583 | 2377.583 | 1 |
| records_list | cpu_ms | ms | 1650 | 1650 | 1650 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.148 | 2.148 | 2.148 | 1 |
| records_list | latency p50 | ms | 1.822 | 1.822 | 1.822 | 1 |
| records_list | latency p95 | ms | 2.006 | 2.006 | 2.006 | 1 |
| records_list | latency p99 | ms | 2.087 | 2.087 | 2.087 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 526.912 | 526.912 | 526.912 | 1 |
| schedule_add | cpu_ms | ms | 2180 | 2180 | 2180 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.523 | 9.523 | 9.523 | 1 |
| schedule_add | latency p50 | ms | 4.867 | 4.867 | 4.867 | 1 |
| schedule_add | latency p95 | ms | 8.206 | 8.206 | 8.206 | 1 |
| schedule_add | latency p99 | ms | 9.034 | 9.034 | 9.034 | 1 |
| schedule_add | logical_write_bytes | bytes | 1023786248 | 1023786248 | 1023786248 | 1 |
| schedule_add | physical_write_bytes | bytes | 1024270336 | 1024270336 | 1024270336 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 203.379 | 203.379 | 203.379 | 1 |
| schedule_delete | cpu_ms | ms | 2230 | 2230 | 2230 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 32.873 | 32.873 | 32.873 | 1 |
| schedule_delete | latency p50 | ms | 4.047 | 4.047 | 4.047 | 1 |
| schedule_delete | latency p95 | ms | 8.111 | 8.111 | 8.111 | 1 |
| schedule_delete | latency p99 | ms | 9.025 | 9.025 | 9.025 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1030321402 | 1030321402 | 1030321402 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1032417280 | 1032417280 | 1032417280 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 217.258 | 217.258 | 217.258 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.507 | 0.507 | 0.507 | 1 |
| schedules_list | latency p50 | ms | 0.35 | 0.35 | 0.35 | 1 |
| schedules_list | latency p95 | ms | 0.381 | 0.381 | 0.381 | 1 |
| schedules_list | latency p99 | ms | 0.395 | 0.395 | 0.395 | 1 |
| schedules_list | logical_write_bytes | bytes | 13196000 | 13196000 | 13196000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2687.794 | 2687.794 | 2687.794 | 1 |
| startup | data_ready max | ms | 1328.944 | 1328.944 | 1328.944 | 1 |
| startup | data_ready p50 | ms | 681.843 | 681.843 | 681.843 | 1 |
| startup | http_ready max | ms | 558.189 | 558.189 | 558.189 | 1 |
| startup | http_ready p50 | ms | 57.56 | 57.56 | 57.56 | 1 |
| whole_run | cgroup_peak | bytes | 262639616 | 262639616 | 262639616 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 280 | 280 | 280 | 1 |
| whole_run | cpu_ms | ms | 71360 | 71360 | 71360 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 204926976 | 204926976 | 204926976 | 1 |
