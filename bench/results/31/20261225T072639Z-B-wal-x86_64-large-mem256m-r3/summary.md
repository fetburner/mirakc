# B-wal (x86_64-large-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:26:39+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 27373568 | 27373568 | 27373568 | 1 |
| idle | cgroup_current | bytes | 240349184 | 240349184 | 240349184 | 1 |
| idle | pss | bytes | 133624832 | 133624832 | 133624832 | 1 |
| idle | rss | bytes | 136118272 | 136118272 | 136118272 | 1 |
| program_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.195 | 0.195 | 0.195 | 1 |
| program_by_id | latency p50 | ms | 0.15 | 0.15 | 0.15 | 1 |
| program_by_id | latency p95 | ms | 0.171 | 0.171 | 0.171 | 1 |
| program_by_id | latency p99 | ms | 0.181 | 0.181 | 0.181 | 1 |
| program_by_id | logical_write_bytes | bytes | 1388506 | 1388506 | 1388506 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6146.972 | 6146.972 | 6146.972 | 1 |
| programs_all | cpu_ms | ms | 44740 | 44740 | 44740 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 96.969 | 96.969 | 96.969 | 1 |
| programs_all | latency p50 | ms | 40.096 | 40.096 | 40.096 | 1 |
| programs_all | latency p95 | ms | 53.196 | 53.196 | 53.196 | 1 |
| programs_all | latency p99 | ms | 55.592 | 55.592 | 55.592 | 1 |
| programs_all | logical_write_bytes | bytes | 20531737416 | 20531737416 | 20531737416 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 22.686 | 22.686 | 22.686 | 1 |
| programs_by_service | cpu_ms | ms | 430 | 430 | 430 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.108 | 1.108 | 1.108 | 1 |
| programs_by_service | latency p50 | ms | 0.533 | 0.533 | 0.533 | 1 |
| programs_by_service | latency p95 | ms | 0.601 | 0.601 | 0.601 | 1 |
| programs_by_service | latency p99 | ms | 0.634 | 0.634 | 0.634 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310910761 | 310910761 | 310910761 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1836.117 | 1836.117 | 1836.117 | 1 |
| record_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 2.917 | 2.917 | 2.917 | 1 |
| record_by_id | latency p50 | ms | 0.301 | 0.301 | 0.301 | 1 |
| record_by_id | latency p95 | ms | 0.383 | 0.383 | 0.383 | 1 |
| record_by_id | latency p99 | ms | 0.448 | 0.448 | 0.448 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473860 | 1473860 | 1473860 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3418.904 | 3418.904 | 3418.904 | 1 |
| records_list | cpu_ms | ms | 91440 | 91440 | 91440 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 210.723 | 210.723 | 210.723 | 1 |
| records_list | latency p50 | ms | 104.493 | 104.493 | 104.493 | 1 |
| records_list | latency p95 | ms | 107.559 | 107.559 | 107.559 | 1 |
| records_list | latency p99 | ms | 117.401 | 117.401 | 117.401 | 1 |
| records_list | logical_write_bytes | bytes | 12743643000 | 12743643000 | 12743643000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 9.535 | 9.535 | 9.535 | 1 |
| schedule_add | cpu_ms | ms | 270 | 270 | 270 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 3.445 | 3.445 | 3.445 | 1 |
| schedule_add | latency p50 | ms | 0.527 | 0.527 | 0.527 | 1 |
| schedule_add | latency p95 | ms | 0.732 | 0.732 | 0.732 | 1 |
| schedule_add | latency p99 | ms | 1.086 | 1.086 | 1.086 | 1 |
| schedule_add | logical_write_bytes | bytes | 52339687 | 52339687 | 52339687 | 1 |
| schedule_add | physical_write_bytes | bytes | 57040896 | 57040896 | 57040896 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1804.932 | 1804.932 | 1804.932 | 1 |
| schedule_delete | cpu_ms | ms | 250 | 250 | 250 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.977 | 1.977 | 1.977 | 1 |
| schedule_delete | latency p50 | ms | 0.426 | 0.426 | 0.426 | 1 |
| schedule_delete | latency p95 | ms | 0.547 | 0.547 | 0.547 | 1 |
| schedule_delete | latency p99 | ms | 0.627 | 0.627 | 0.627 | 1 |
| schedule_delete | logical_write_bytes | bytes | 40345076 | 40345076 | 40345076 | 1 |
| schedule_delete | physical_write_bytes | bytes | 47108096 | 47108096 | 47108096 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 2182.367 | 2182.367 | 2182.367 | 1 |
| schedules_list | cpu_ms | ms | 1780 | 1780 | 1780 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 2.397 | 2.397 | 2.397 | 1 |
| schedules_list | latency p50 | ms | 1.967 | 1.967 | 1.967 | 1 |
| schedules_list | latency p95 | ms | 2.077 | 2.077 | 2.077 | 1 |
| schedules_list | latency p99 | ms | 2.183 | 2.183 | 2.183 | 1 |
| schedules_list | logical_write_bytes | bytes | 1303670000 | 1303670000 | 1303670000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 498.985 | 498.985 | 498.985 | 1 |
| startup | data_ready max | ms | 572.01 | 572.01 | 572.01 | 1 |
| startup | data_ready p50 | ms | 565.535 | 565.535 | 565.535 | 1 |
| startup | http_ready max | ms | 70.808 | 70.808 | 70.808 | 1 |
| startup | http_ready p50 | ms | 59.165 | 59.165 | 59.165 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 220 | 220 | 220 | 1 |
| whole_run | cpu_ms | ms | 153980 | 153980 | 153980 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 249618432 | 249618432 | 249618432 | 1 |
