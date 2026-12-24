# A (x86_64-large-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T13:47:04+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1641133 | 1641133 | 1641133 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 240496640 | 240496640 | 240496640 | 1 |
| idle | pss | bytes | 128636928 | 128636928 | 128636928 | 1 |
| idle | rss | bytes | 131092480 | 131092480 | 131092480 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 4.165 | 4.165 | 4.165 | 1 |
| program_by_id | latency p50 | ms | 0.107 | 0.107 | 0.107 | 1 |
| program_by_id | latency p95 | ms | 0.136 | 0.136 | 0.136 | 1 |
| program_by_id | latency p99 | ms | 0.173 | 0.173 | 0.173 | 1 |
| program_by_id | logical_write_bytes | bytes | 1388270 | 1388270 | 1388270 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 7986.678 | 7986.678 | 7986.678 | 1 |
| programs_all | cpu_ms | ms | 48120 | 48120 | 48120 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 60.529 | 60.529 | 60.529 | 1 |
| programs_all | latency p50 | ms | 49.737 | 49.737 | 49.737 | 1 |
| programs_all | latency p95 | ms | 52.666 | 52.666 | 52.666 | 1 |
| programs_all | latency p99 | ms | 57.452 | 57.452 | 57.452 | 1 |
| programs_all | logical_write_bytes | bytes | 20531873760 | 20531873760 | 20531873760 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 20.026 | 20.026 | 20.026 | 1 |
| programs_by_service | cpu_ms | ms | 600 | 600 | 600 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.213 | 2.213 | 2.213 | 1 |
| programs_by_service | latency p50 | ms | 0.714 | 0.714 | 0.714 | 1 |
| programs_by_service | latency p95 | ms | 0.785 | 0.785 | 0.785 | 1 |
| programs_by_service | latency p99 | ms | 0.821 | 0.821 | 0.821 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311006052 | 311006052 | 311006052 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1369.978 | 1369.978 | 1369.978 | 1 |
| record_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.735 | 0.735 | 0.735 | 1 |
| record_by_id | latency p50 | ms | 0.274 | 0.274 | 0.274 | 1 |
| record_by_id | latency p95 | ms | 0.322 | 0.322 | 0.322 | 1 |
| record_by_id | latency p99 | ms | 0.354 | 0.354 | 0.354 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474816 | 1474816 | 1474816 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3766.188 | 3766.188 | 3766.188 | 1 |
| records_list | cpu_ms | ms | 448480 | 448480 | 448480 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1096.775 | 1096.775 | 1096.775 | 1 |
| records_list | latency p50 | ms | 880.296 | 880.296 | 880.296 | 1 |
| records_list | latency p95 | ms | 1001.483 | 1001.483 | 1001.483 | 1 |
| records_list | latency p99 | ms | 1058.363 | 1058.363 | 1058.363 | 1 |
| records_list | logical_write_bytes | bytes | 12853677112 | 12853677112 | 12853677112 | 1 |
| records_list | physical_write_bytes | bytes | 30912512 | 30912512 | 30912512 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1.323 | 1.323 | 1.323 | 1 |
| schedule_add | cpu_ms | ms | 3270 | 3270 | 3270 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 15.644 | 15.644 | 15.644 | 1 |
| schedule_add | latency p50 | ms | 11.829 | 11.829 | 11.829 | 1 |
| schedule_add | latency p95 | ms | 15.03 | 15.03 | 15.03 | 1 |
| schedule_add | latency p99 | ms | 15.412 | 15.412 | 15.412 | 1 |
| schedule_add | logical_write_bytes | bytes | 2624514362 | 2624514362 | 2624514362 | 1 |
| schedule_add | physical_write_bytes | bytes | 2625077248 | 2625077248 | 2625077248 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 92.155 | 92.155 | 92.155 | 1 |
| schedule_delete | cpu_ms | ms | 3330 | 3330 | 3330 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 14.939 | 14.939 | 14.939 | 1 |
| schedule_delete | latency p50 | ms | 10.795 | 10.795 | 10.795 | 1 |
| schedule_delete | latency p95 | ms | 14.343 | 14.343 | 14.343 | 1 |
| schedule_delete | latency p99 | ms | 14.702 | 14.702 | 14.702 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2793748748 | 2793748748 | 2793748748 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2795884544 | 2795884544 | 2795884544 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 94.549 | 94.549 | 94.549 | 1 |
| schedules_list | cpu_ms | ms | 2660 | 2660 | 2660 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 3.678 | 3.678 | 3.678 | 1 |
| schedules_list | latency p50 | ms | 3.029 | 3.029 | 3.029 | 1 |
| schedules_list | latency p95 | ms | 3.091 | 3.091 | 3.091 | 1 |
| schedules_list | latency p99 | ms | 3.156 | 3.156 | 3.156 | 1 |
| schedules_list | logical_write_bytes | bytes | 1322219000 | 1322219000 | 1322219000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 327.776 | 327.776 | 327.776 | 1 |
| startup | data_ready max | ms | 2170.293 | 2170.293 | 2170.293 | 1 |
| startup | data_ready p50 | ms | 2083.856 | 2083.856 | 2083.856 | 1 |
| startup | http_ready max | ms | 57.343 | 57.343 | 57.343 | 1 |
| startup | http_ready p50 | ms | 50.918 | 50.918 | 50.918 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 180 | 180 | 180 | 1 |
| whole_run | cpu_ms | ms | 557030 | 557030 | 557030 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 235753472 | 235753472 | 235753472 | 1 |
