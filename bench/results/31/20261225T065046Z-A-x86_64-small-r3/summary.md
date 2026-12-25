# A (x86_64-small-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:50:46+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15382 | 15382 | 15382 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 164020224 | 164020224 | 164020224 | 1 |
| idle | pss | bytes | 108618752 | 108618752 | 108618752 | 1 |
| idle | rss | bytes | 111067136 | 111067136 | 111067136 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.186 | 0.186 | 0.186 | 1 |
| program_by_id | latency p50 | ms | 0.106 | 0.106 | 0.106 | 1 |
| program_by_id | latency p95 | ms | 0.126 | 0.126 | 0.126 | 1 |
| program_by_id | latency p99 | ms | 0.138 | 0.138 | 0.138 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377243 | 1377243 | 1377243 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8682.378 | 8682.378 | 8682.378 | 1 |
| programs_all | cpu_ms | ms | 44230 | 44230 | 44230 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 80.274 | 80.274 | 80.274 | 1 |
| programs_all | latency p50 | ms | 40.72 | 40.72 | 40.72 | 1 |
| programs_all | latency p95 | ms | 53.881 | 53.881 | 53.881 | 1 |
| programs_all | latency p99 | ms | 54.804 | 54.804 | 54.804 | 1 |
| programs_all | logical_write_bytes | bytes | 20531693000 | 20531693000 | 20531693000 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 23.262 | 23.262 | 23.262 | 1 |
| programs_by_service | cpu_ms | ms | 460 | 460 | 460 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.83 | 0.83 | 0.83 | 1 |
| programs_by_service | latency p50 | ms | 0.567 | 0.567 | 0.567 | 1 |
| programs_by_service | latency p95 | ms | 0.648 | 0.648 | 0.648 | 1 |
| programs_by_service | latency p99 | ms | 0.684 | 0.684 | 0.684 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310734442 | 310734442 | 310734442 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1724.796 | 1724.796 | 1724.796 | 1 |
| record_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.26 | 0.26 | 0.26 | 1 |
| record_by_id | latency p50 | ms | 0.171 | 0.171 | 0.171 | 1 |
| record_by_id | latency p95 | ms | 0.219 | 0.219 | 0.219 | 1 |
| record_by_id | latency p99 | ms | 0.23 | 0.23 | 0.23 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485198 | 1485198 | 1485198 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5285.21 | 5285.21 | 5285.21 | 1 |
| records_list | cpu_ms | ms | 3700 | 3700 | 3700 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 17.362 | 17.362 | 17.362 | 1 |
| records_list | latency p50 | ms | 3.609 | 3.609 | 3.609 | 1 |
| records_list | latency p95 | ms | 3.784 | 3.784 | 3.784 | 1 |
| records_list | latency p99 | ms | 4.7 | 4.7 | 4.7 | 1 |
| records_list | logical_write_bytes | bytes | 129047824 | 129047824 | 129047824 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 274.132 | 274.132 | 274.132 | 1 |
| schedule_add | cpu_ms | ms | 1020 | 1020 | 1020 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 12.824 | 12.824 | 12.824 | 1 |
| schedule_add | latency p50 | ms | 1.902 | 1.902 | 1.902 | 1 |
| schedule_add | latency p95 | ms | 9.675 | 9.675 | 9.675 | 1 |
| schedule_add | latency p99 | ms | 9.852 | 9.852 | 9.852 | 1 |
| schedule_add | logical_write_bytes | bytes | 1015911981 | 1015911981 | 1015911981 | 1 |
| schedule_add | physical_write_bytes | bytes | 1016377344 | 1016377344 | 1016377344 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 263.146 | 263.146 | 263.146 | 1 |
| schedule_delete | cpu_ms | ms | 990 | 990 | 990 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 16.037 | 16.037 | 16.037 | 1 |
| schedule_delete | latency p50 | ms | 1.728 | 1.728 | 1.728 | 1 |
| schedule_delete | latency p95 | ms | 9.605 | 9.605 | 9.605 | 1 |
| schedule_delete | latency p99 | ms | 9.902 | 9.902 | 9.902 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1022439418 | 1022439418 | 1022439418 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1024528384 | 1024528384 | 1024528384 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 284.048 | 284.048 | 284.048 | 1 |
| schedules_list | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.261 | 0.261 | 0.261 | 1 |
| schedules_list | latency p50 | ms | 0.176 | 0.176 | 0.176 | 1 |
| schedules_list | latency p95 | ms | 0.199 | 0.199 | 0.199 | 1 |
| schedules_list | latency p99 | ms | 0.209 | 0.209 | 0.209 | 1 |
| schedules_list | logical_write_bytes | bytes | 12812000 | 12812000 | 12812000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 5686.636 | 5686.636 | 5686.636 | 1 |
| startup | data_ready max | ms | 435.168 | 435.168 | 435.168 | 1 |
| startup | data_ready p50 | ms | 428.044 | 428.044 | 428.044 | 1 |
| startup | http_ready max | ms | 60.072 | 60.072 | 60.072 | 1 |
| startup | http_ready p50 | ms | 56.319 | 56.319 | 56.319 | 1 |
| whole_run | cgroup_peak | bytes | 293744640 | 293744640 | 293744640 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 210 | 210 | 210 | 1 |
| whole_run | cpu_ms | ms | 55750 | 55750 | 55750 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 235380736 | 235380736 | 235380736 | 1 |
