# A (aarch64-small-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:15:16+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 19102 | 19102 | 19102 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 170909696 | 170909696 | 170909696 | 1 |
| idle | pss | bytes | 115801088 | 115801088 | 115801088 | 1 |
| idle | rss | bytes | 117477376 | 117477376 | 117477376 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.267 | 0.267 | 0.267 | 1 |
| program_by_id | latency p50 | ms | 0.078 | 0.078 | 0.078 | 1 |
| program_by_id | latency p95 | ms | 0.084 | 0.084 | 0.084 | 1 |
| program_by_id | latency p99 | ms | 0.096 | 0.096 | 0.096 | 1 |
| program_by_id | logical_write_bytes | bytes | 1391074 | 1391074 | 1391074 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11960.132 | 11960.132 | 11960.132 | 1 |
| programs_all | cpu_ms | ms | 44580 | 44580 | 44580 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 93.587 | 93.587 | 93.587 | 1 |
| programs_all | latency p50 | ms | 41.732 | 41.732 | 41.732 | 1 |
| programs_all | latency p95 | ms | 57.525 | 57.525 | 57.525 | 1 |
| programs_all | latency p99 | ms | 59.348 | 59.348 | 59.348 | 1 |
| programs_all | logical_write_bytes | bytes | 20531671824 | 20531671824 | 20531671824 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 22.815 | 22.815 | 22.815 | 1 |
| programs_by_service | cpu_ms | ms | 520 | 520 | 520 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.996 | 0.996 | 0.996 | 1 |
| programs_by_service | latency p50 | ms | 0.573 | 0.573 | 0.573 | 1 |
| programs_by_service | latency p95 | ms | 0.649 | 0.649 | 0.649 | 1 |
| programs_by_service | latency p99 | ms | 0.715 | 0.715 | 0.715 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310885200 | 310885200 | 310885200 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1716.844 | 1716.844 | 1716.844 | 1 |
| record_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.231 | 0.231 | 0.231 | 1 |
| record_by_id | latency p50 | ms | 0.116 | 0.116 | 0.116 | 1 |
| record_by_id | latency p95 | ms | 0.123 | 0.123 | 0.123 | 1 |
| record_by_id | latency p99 | ms | 0.132 | 0.132 | 0.132 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480271 | 1480271 | 1480271 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 8228.557 | 8228.557 | 8228.557 | 1 |
| records_list | cpu_ms | ms | 3000 | 3000 | 3000 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 3.805 | 3.805 | 3.805 | 1 |
| records_list | latency p50 | ms | 3.15 | 3.15 | 3.15 | 1 |
| records_list | latency p95 | ms | 3.359 | 3.359 | 3.359 | 1 |
| records_list | latency p99 | ms | 3.499 | 3.499 | 3.499 | 1 |
| records_list | logical_write_bytes | bytes | 129047920 | 129047920 | 129047920 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 314.873 | 314.873 | 314.873 | 1 |
| schedule_add | cpu_ms | ms | 1250 | 1250 | 1250 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 24.021 | 24.021 | 24.021 | 1 |
| schedule_add | latency p50 | ms | 2.23 | 2.23 | 2.23 | 1 |
| schedule_add | latency p95 | ms | 7.402 | 7.402 | 7.402 | 1 |
| schedule_add | latency p99 | ms | 7.912 | 7.912 | 7.912 | 1 |
| schedule_add | logical_write_bytes | bytes | 1004370799 | 1004370799 | 1004370799 | 1 |
| schedule_add | physical_write_bytes | bytes | 1004863488 | 1004863488 | 1004863488 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 342.338 | 342.338 | 342.338 | 1 |
| schedule_delete | cpu_ms | ms | 1240 | 1240 | 1240 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 193.079 | 193.079 | 193.079 | 1 |
| schedule_delete | latency p50 | ms | 2.008 | 2.008 | 2.008 | 1 |
| schedule_delete | latency p95 | ms | 6.964 | 6.964 | 6.964 | 1 |
| schedule_delete | latency p99 | ms | 7.919 | 7.919 | 7.919 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1011505088 | 1011505088 | 1011505088 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1013587968 | 1013587968 | 1013587968 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 349.701 | 349.701 | 349.701 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.215 | 0.215 | 0.215 | 1 |
| schedules_list | latency p50 | ms | 0.102 | 0.102 | 0.102 | 1 |
| schedules_list | latency p95 | ms | 0.108 | 0.108 | 0.108 | 1 |
| schedules_list | latency p99 | ms | 0.124 | 0.124 | 0.124 | 1 |
| schedules_list | logical_write_bytes | bytes | 16484000 | 16484000 | 16484000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9255.422 | 9255.422 | 9255.422 | 1 |
| startup | data_ready max | ms | 389.972 | 389.972 | 389.972 | 1 |
| startup | data_ready p50 | ms | 376.333 | 376.333 | 376.333 | 1 |
| startup | http_ready max | ms | 44.187 | 44.187 | 44.187 | 1 |
| startup | http_ready p50 | ms | 37.22 | 37.22 | 37.22 | 1 |
| whole_run | cgroup_peak | bytes | 289701888 | 289701888 | 289701888 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 140 | 140 | 140 | 1 |
| whole_run | cpu_ms | ms | 55780 | 55780 | 55780 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 230957056 | 230957056 | 230957056 | 1 |
