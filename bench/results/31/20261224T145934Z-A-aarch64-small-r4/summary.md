# A (aarch64-small-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T14:59:34+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 24858022 | 24858022 | 24858022 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16838 | 16838 | 16838 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 168411136 | 168411136 | 168411136 | 1 |
| idle | pss | bytes | 112337920 | 112337920 | 112337920 | 1 |
| idle | rss | bytes | 114016256 | 114016256 | 114016256 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.379 | 0.379 | 0.379 | 1 |
| program_by_id | latency p50 | ms | 0.289 | 0.289 | 0.289 | 1 |
| program_by_id | latency p95 | ms | 0.319 | 0.319 | 0.319 | 1 |
| program_by_id | latency p99 | ms | 0.337 | 0.337 | 0.337 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393834 | 1393834 | 1393834 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3200.338 | 3200.338 | 3200.338 | 1 |
| programs_all | cpu_ms | ms | 49090 | 49090 | 49090 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 57.761 | 57.761 | 57.761 | 1 |
| programs_all | latency p50 | ms | 47.083 | 47.083 | 47.083 | 1 |
| programs_all | latency p95 | ms | 52.143 | 52.143 | 52.143 | 1 |
| programs_all | latency p99 | ms | 54.23 | 54.23 | 54.23 | 1 |
| programs_all | logical_write_bytes | bytes | 18313598768 | 18313598768 | 18313598768 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.148 | 21.148 | 21.148 | 1 |
| programs_by_service | cpu_ms | ms | 750 | 750 | 750 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.128 | 1.128 | 1.128 | 1 |
| programs_by_service | latency p50 | ms | 0.929 | 0.929 | 0.929 | 1 |
| programs_by_service | latency p95 | ms | 1.037 | 1.037 | 1.037 | 1 |
| programs_by_service | latency p99 | ms | 1.084 | 1.084 | 1.084 | 1 |
| programs_by_service | logical_write_bytes | bytes | 277582543 | 277582543 | 277582543 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1041.267 | 1041.267 | 1041.267 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.476 | 0.476 | 0.476 | 1 |
| record_by_id | latency p50 | ms | 0.385 | 0.385 | 0.385 | 1 |
| record_by_id | latency p95 | ms | 0.421 | 0.421 | 0.421 | 1 |
| record_by_id | latency p99 | ms | 0.438 | 0.438 | 0.438 | 1 |
| record_by_id | logical_write_bytes | bytes | 1476386 | 1476386 | 1476386 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2441.542 | 2441.542 | 2441.542 | 1 |
| records_list | cpu_ms | ms | 4580 | 4580 | 4580 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 6.411 | 6.411 | 6.411 | 1 |
| records_list | latency p50 | ms | 4.785 | 4.785 | 4.785 | 1 |
| records_list | latency p95 | ms | 5.019 | 5.019 | 5.019 | 1 |
| records_list | latency p99 | ms | 5.171 | 5.171 | 5.171 | 1 |
| records_list | logical_write_bytes | bytes | 129047856 | 129047856 | 129047856 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 207.298 | 207.298 | 207.298 | 1 |
| schedule_add | cpu_ms | ms | 1910 | 1910 | 1910 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.854 | 9.854 | 9.854 | 1 |
| schedule_add | latency p50 | ms | 2.657 | 2.657 | 2.657 | 1 |
| schedule_add | latency p95 | ms | 5.063 | 5.063 | 5.063 | 1 |
| schedule_add | latency p99 | ms | 5.178 | 5.178 | 5.178 | 1 |
| schedule_add | logical_write_bytes | bytes | 1003211566 | 1003211566 | 1003211566 | 1 |
| schedule_add | physical_write_bytes | bytes | 1003732992 | 1003732992 | 1003732992 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 326.576 | 326.576 | 326.576 | 1 |
| schedule_delete | cpu_ms | ms | 2170 | 2170 | 2170 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 65.29 | 65.29 | 65.29 | 1 |
| schedule_delete | latency p50 | ms | 2.504 | 2.504 | 2.504 | 1 |
| schedule_delete | latency p95 | ms | 6.389 | 6.389 | 6.389 | 1 |
| schedule_delete | latency p99 | ms | 9.686 | 9.686 | 9.686 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1010040003 | 1010040003 | 1010040003 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1012146176 | 1012146176 | 1012146176 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 307.302 | 307.302 | 307.302 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.461 | 0.461 | 0.461 | 1 |
| schedules_list | latency p50 | ms | 0.335 | 0.335 | 0.335 | 1 |
| schedules_list | latency p95 | ms | 0.373 | 0.373 | 0.373 | 1 |
| schedules_list | latency p99 | ms | 0.395 | 0.395 | 0.395 | 1 |
| schedules_list | logical_write_bytes | bytes | 14199000 | 14199000 | 14199000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2795.07 | 2795.07 | 2795.07 | 1 |
| startup | data_ready max | ms | 495.638 | 495.638 | 495.638 | 1 |
| startup | data_ready p50 | ms | 490.498 | 490.498 | 490.498 | 1 |
| startup | http_ready max | ms | 54.357 | 54.357 | 54.357 | 1 |
| startup | http_ready p50 | ms | 48.378 | 48.378 | 48.378 | 1 |
| whole_run | cgroup_peak | bytes | 279482368 | 279482368 | 279482368 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 65120 | 65120 | 65120 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 220049408 | 220049408 | 220049408 | 1 |
