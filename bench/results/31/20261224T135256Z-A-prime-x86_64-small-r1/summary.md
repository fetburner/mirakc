# A-prime (x86_64-small-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T13:52:56+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15239 | 15239 | 15239 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 172974080 | 172974080 | 172974080 | 1 |
| idle | pss | bytes | 117120000 | 117120000 | 117120000 | 1 |
| idle | rss | bytes | 119549952 | 119549952 | 119549952 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.346 | 0.346 | 0.346 | 1 |
| program_by_id | latency p50 | ms | 0.239 | 0.239 | 0.239 | 1 |
| program_by_id | latency p95 | ms | 0.269 | 0.269 | 0.269 | 1 |
| program_by_id | latency p99 | ms | 0.283 | 0.283 | 0.283 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3955.55 | 3955.55 | 3955.55 | 1 |
| programs_all | cpu_ms | ms | 64980 | 64980 | 64980 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 93.615 | 93.615 | 93.615 | 1 |
| programs_all | latency p50 | ms | 60.488 | 60.488 | 60.488 | 1 |
| programs_all | latency p95 | ms | 82.5 | 82.5 | 82.5 | 1 |
| programs_all | latency p99 | ms | 88.618 | 88.618 | 88.618 | 1 |
| programs_all | logical_write_bytes | bytes | 20531868032 | 20531868032 | 20531868032 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.098 | 15.098 | 15.098 | 1 |
| programs_by_service | cpu_ms | ms | 870 | 870 | 870 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.432 | 1.432 | 1.432 | 1 |
| programs_by_service | latency p50 | ms | 1.03 | 1.03 | 1.03 | 1 |
| programs_by_service | latency p95 | ms | 1.194 | 1.194 | 1.194 | 1 |
| programs_by_service | latency p99 | ms | 1.252 | 1.252 | 1.252 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890571 | 310890571 | 310890571 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 952.116 | 952.116 | 952.116 | 1 |
| record_by_id | cpu_ms | ms | 170 | 170 | 170 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.402 | 0.402 | 0.402 | 1 |
| record_by_id | latency p50 | ms | 0.305 | 0.305 | 0.305 | 1 |
| record_by_id | latency p95 | ms | 0.343 | 0.343 | 0.343 | 1 |
| record_by_id | latency p99 | ms | 0.355 | 0.355 | 0.355 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3130.648 | 3130.648 | 3130.648 | 1 |
| records_list | cpu_ms | ms | 1660 | 1660 | 1660 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.454 | 2.454 | 2.454 | 1 |
| records_list | latency p50 | ms | 1.829 | 1.829 | 1.829 | 1 |
| records_list | latency p95 | ms | 1.943 | 1.943 | 1.943 | 1 |
| records_list | latency p99 | ms | 2.004 | 2.004 | 2.004 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 538.751 | 538.751 | 538.751 | 1 |
| schedule_add | cpu_ms | ms | 2260 | 2260 | 2260 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 7.329 | 7.329 | 7.329 | 1 |
| schedule_add | latency p50 | ms | 2.856 | 2.856 | 2.856 | 1 |
| schedule_add | latency p95 | ms | 5.375 | 5.375 | 5.375 | 1 |
| schedule_add | latency p99 | ms | 5.591 | 5.591 | 5.591 | 1 |
| schedule_add | logical_write_bytes | bytes | 992258717 | 992258717 | 992258717 | 1 |
| schedule_add | physical_write_bytes | bytes | 992800768 | 992800768 | 992800768 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 316.826 | 316.826 | 316.826 | 1 |
| schedule_delete | cpu_ms | ms | 2210 | 2210 | 2210 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 6.615 | 6.615 | 6.615 | 1 |
| schedule_delete | latency p50 | ms | 2.687 | 2.687 | 2.687 | 1 |
| schedule_delete | latency p95 | ms | 5.203 | 5.203 | 5.203 | 1 |
| schedule_delete | latency p99 | ms | 5.719 | 5.719 | 5.719 | 1 |
| schedule_delete | logical_write_bytes | bytes | 999069171 | 999069171 | 999069171 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1001181184 | 1001181184 | 1001181184 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 350.937 | 350.937 | 350.937 | 1 |
| schedules_list | cpu_ms | ms | 100 | 100 | 100 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.439 | 0.439 | 0.439 | 1 |
| schedules_list | latency p50 | ms | 0.224 | 0.224 | 0.224 | 1 |
| schedules_list | latency p95 | ms | 0.308 | 0.308 | 0.308 | 1 |
| schedules_list | latency p99 | ms | 0.323 | 0.323 | 0.323 | 1 |
| schedules_list | logical_write_bytes | bytes | 12564000 | 12564000 | 12564000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3831.884 | 3831.884 | 3831.884 | 1 |
| startup | data_ready max | ms | 570.036 | 570.036 | 570.036 | 1 |
| startup | data_ready p50 | ms | 564.125 | 564.125 | 564.125 | 1 |
| startup | http_ready max | ms | 62.773 | 62.773 | 62.773 | 1 |
| startup | http_ready p50 | ms | 56.752 | 56.752 | 56.752 | 1 |
| whole_run | cgroup_peak | bytes | 271462400 | 271462400 | 271462400 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 79780 | 79780 | 79780 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 212754432 | 212754432 | 212754432 | 1 |
