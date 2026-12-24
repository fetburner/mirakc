# A (x86_64-large-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:34:10+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1591230 | 1591230 | 1591230 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 241172480 | 241172480 | 241172480 | 1 |
| idle | pss | bytes | 124255232 | 124255232 | 124255232 | 1 |
| idle | rss | bytes | 126779392 | 126779392 | 126779392 | 1 |
| program_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.848 | 0.848 | 0.848 | 1 |
| program_by_id | latency p50 | ms | 0.196 | 0.196 | 0.196 | 1 |
| program_by_id | latency p95 | ms | 0.234 | 0.234 | 0.234 | 1 |
| program_by_id | latency p99 | ms | 0.255 | 0.255 | 0.255 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364495 | 1364495 | 1364495 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 4790.638 | 4790.638 | 4790.638 | 1 |
| programs_all | cpu_ms | ms | 65170 | 65170 | 65170 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 120.549 | 120.549 | 120.549 | 1 |
| programs_all | latency p50 | ms | 65.779 | 65.779 | 65.779 | 1 |
| programs_all | latency p95 | ms | 76.18 | 76.18 | 76.18 | 1 |
| programs_all | latency p99 | ms | 78.344 | 78.344 | 78.344 | 1 |
| programs_all | logical_write_bytes | bytes | 20531865992 | 20531865992 | 20531865992 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.97 | 14.97 | 14.97 | 1 |
| programs_by_service | cpu_ms | ms | 810 | 810 | 810 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.197 | 1.197 | 1.197 | 1 |
| programs_by_service | latency p50 | ms | 0.975 | 0.975 | 0.975 | 1 |
| programs_by_service | latency p95 | ms | 1.09 | 1.09 | 1.09 | 1 |
| programs_by_service | latency p99 | ms | 1.129 | 1.129 | 1.129 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068411 | 311068411 | 311068411 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 998.157 | 998.157 | 998.157 | 1 |
| record_by_id | cpu_ms | ms | 150 | 150 | 150 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.655 | 0.655 | 0.655 | 1 |
| record_by_id | latency p50 | ms | 0.313 | 0.313 | 0.313 | 1 |
| record_by_id | latency p95 | ms | 0.519 | 0.519 | 0.519 | 1 |
| record_by_id | latency p99 | ms | 0.584 | 0.584 | 0.584 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474304 | 1474304 | 1474304 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2760.983 | 2760.983 | 2760.983 | 1 |
| records_list | cpu_ms | ms | 679280 | 679280 | 679280 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2312.203 | 2312.203 | 2312.203 | 1 |
| records_list | latency p50 | ms | 1823.375 | 1823.375 | 1823.375 | 1 |
| records_list | latency p95 | ms | 2056.802 | 2056.802 | 2056.802 | 1 |
| records_list | latency p99 | ms | 2097.503 | 2097.503 | 2097.503 | 1 |
| records_list | logical_write_bytes | bytes | 12853604008 | 12853604008 | 12853604008 | 1 |
| records_list | physical_write_bytes | bytes | 30875648 | 30875648 | 30875648 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 0.56 | 0.56 | 0.56 | 1 |
| schedule_add | cpu_ms | ms | 4610 | 4610 | 4610 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 23.826 | 23.826 | 23.826 | 1 |
| schedule_add | latency p50 | ms | 9.946 | 9.946 | 9.946 | 1 |
| schedule_add | latency p95 | ms | 19.798 | 19.798 | 19.798 | 1 |
| schedule_add | latency p99 | ms | 20.385 | 20.385 | 20.385 | 1 |
| schedule_add | logical_write_bytes | bytes | 2575438325 | 2575438325 | 2575438325 | 1 |
| schedule_add | physical_write_bytes | bytes | 2575937536 | 2575937536 | 2575937536 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 94.719 | 94.719 | 94.719 | 1 |
| schedule_delete | cpu_ms | ms | 5150 | 5150 | 5150 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 29.658 | 29.658 | 29.658 | 1 |
| schedule_delete | latency p50 | ms | 9.898 | 9.898 | 9.898 | 1 |
| schedule_delete | latency p95 | ms | 19.848 | 19.848 | 19.848 | 1 |
| schedule_delete | latency p99 | ms | 20.408 | 20.408 | 20.408 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2739662699 | 2739662699 | 2739662699 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2741747712 | 2741747712 | 2741747712 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 97.706 | 97.706 | 97.706 | 1 |
| schedules_list | cpu_ms | ms | 3410 | 3410 | 3410 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.764 | 4.764 | 4.764 | 1 |
| schedules_list | latency p50 | ms | 3.711 | 3.711 | 3.711 | 1 |
| schedules_list | latency p95 | ms | 3.965 | 3.965 | 3.965 | 1 |
| schedules_list | latency p99 | ms | 4.12 | 4.12 | 4.12 | 1 |
| schedules_list | logical_write_bytes | bytes | 1271352000 | 1271352000 | 1271352000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 264.656 | 264.656 | 264.656 | 1 |
| startup | data_ready max | ms | 4424.144 | 4424.144 | 4424.144 | 1 |
| startup | data_ready p50 | ms | 4289.012 | 4289.012 | 4289.012 | 1 |
| startup | http_ready max | ms | 76.151 | 76.151 | 76.151 | 1 |
| startup | http_ready p50 | ms | 70.3 | 70.3 | 70.3 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 831520 | 831520 | 831520 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 244858880 | 244858880 | 244858880 | 1 |
