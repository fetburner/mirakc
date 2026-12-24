# A (x86_64-small-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T13:50:35+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15239 | 15239 | 15239 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 173150208 | 173150208 | 173150208 | 1 |
| idle | pss | bytes | 117666816 | 117666816 | 117666816 | 1 |
| idle | rss | bytes | 120160256 | 120160256 | 120160256 | 1 |
| program_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.348 | 0.348 | 0.348 | 1 |
| program_by_id | latency p50 | ms | 0.194 | 0.194 | 0.194 | 1 |
| program_by_id | latency p95 | ms | 0.265 | 0.265 | 0.265 | 1 |
| program_by_id | latency p99 | ms | 0.287 | 0.287 | 0.287 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 4391.04 | 4391.04 | 4391.04 | 1 |
| programs_all | cpu_ms | ms | 67620 | 67620 | 67620 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 93.327 | 93.327 | 93.327 | 1 |
| programs_all | latency p50 | ms | 64.154 | 64.154 | 64.154 | 1 |
| programs_all | latency p95 | ms | 80.341 | 80.341 | 80.341 | 1 |
| programs_all | latency p99 | ms | 83.524 | 83.524 | 83.524 | 1 |
| programs_all | logical_write_bytes | bytes | 20531867688 | 20531867688 | 20531867688 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.523 | 14.523 | 14.523 | 1 |
| programs_by_service | cpu_ms | ms | 900 | 900 | 900 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.628 | 1.628 | 1.628 | 1 |
| programs_by_service | latency p50 | ms | 1.054 | 1.054 | 1.054 | 1 |
| programs_by_service | latency p95 | ms | 1.202 | 1.202 | 1.202 | 1 |
| programs_by_service | latency p99 | ms | 1.29 | 1.29 | 1.29 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890571 | 310890571 | 310890571 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 920.121 | 920.121 | 920.121 | 1 |
| record_by_id | cpu_ms | ms | 150 | 150 | 150 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.401 | 0.401 | 0.401 | 1 |
| record_by_id | latency p50 | ms | 0.298 | 0.298 | 0.298 | 1 |
| record_by_id | latency p95 | ms | 0.336 | 0.336 | 0.336 | 1 |
| record_by_id | latency p99 | ms | 0.346 | 0.346 | 0.346 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3177.103 | 3177.103 | 3177.103 | 1 |
| records_list | cpu_ms | ms | 4940 | 4940 | 4940 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 6.673 | 6.673 | 6.673 | 1 |
| records_list | latency p50 | ms | 5.434 | 5.434 | 5.434 | 1 |
| records_list | latency p95 | ms | 5.97 | 5.97 | 5.97 | 1 |
| records_list | latency p99 | ms | 6.187 | 6.187 | 6.187 | 1 |
| records_list | logical_write_bytes | bytes | 129047944 | 129047944 | 129047944 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 182.436 | 182.436 | 182.436 | 1 |
| schedule_add | cpu_ms | ms | 2000 | 2000 | 2000 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.348 | 5.348 | 5.348 | 1 |
| schedule_add | latency p50 | ms | 2.523 | 2.523 | 2.523 | 1 |
| schedule_add | latency p95 | ms | 4.636 | 4.636 | 4.636 | 1 |
| schedule_add | latency p99 | ms | 4.944 | 4.944 | 4.944 | 1 |
| schedule_add | logical_write_bytes | bytes | 992258165 | 992258165 | 992258165 | 1 |
| schedule_add | physical_write_bytes | bytes | 992800768 | 992800768 | 992800768 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 363.394 | 363.394 | 363.394 | 1 |
| schedule_delete | cpu_ms | ms | 1980 | 1980 | 1980 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 6.304 | 6.304 | 6.304 | 1 |
| schedule_delete | latency p50 | ms | 2.364 | 2.364 | 2.364 | 1 |
| schedule_delete | latency p95 | ms | 4.357 | 4.357 | 4.357 | 1 |
| schedule_delete | latency p99 | ms | 4.846 | 4.846 | 4.846 | 1 |
| schedule_delete | logical_write_bytes | bytes | 999068627 | 999068627 | 999068627 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1001181184 | 1001181184 | 1001181184 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 400.208 | 400.208 | 400.208 | 1 |
| schedules_list | cpu_ms | ms | 120 | 120 | 120 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.432 | 0.432 | 0.432 | 1 |
| schedules_list | latency p50 | ms | 0.235 | 0.235 | 0.235 | 1 |
| schedules_list | latency p95 | ms | 0.309 | 0.309 | 0.309 | 1 |
| schedules_list | latency p99 | ms | 0.323 | 0.323 | 0.323 | 1 |
| schedules_list | logical_write_bytes | bytes | 12564000 | 12564000 | 12564000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3770.175 | 3770.175 | 3770.175 | 1 |
| startup | data_ready max | ms | 586.939 | 586.939 | 586.939 | 1 |
| startup | data_ready p50 | ms | 571.78 | 571.78 | 571.78 | 1 |
| startup | http_ready max | ms | 64.178 | 64.178 | 64.178 | 1 |
| startup | http_ready p50 | ms | 58.106 | 58.106 | 58.106 | 1 |
| whole_run | cgroup_peak | bytes | 264867840 | 264867840 | 264867840 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 85480 | 85480 | 85480 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 206352384 | 206352384 | 206352384 | 1 |
