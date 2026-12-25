# A (aarch64-small-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:46:56+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15382 | 15382 | 15382 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 167501824 | 167501824 | 167501824 | 1 |
| idle | pss | bytes | 112278528 | 112278528 | 112278528 | 1 |
| idle | rss | bytes | 113954816 | 113954816 | 113954816 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.234 | 0.234 | 0.234 | 1 |
| program_by_id | latency p50 | ms | 0.078 | 0.078 | 0.078 | 1 |
| program_by_id | latency p95 | ms | 0.085 | 0.085 | 0.085 | 1 |
| program_by_id | latency p99 | ms | 0.102 | 0.102 | 0.102 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377243 | 1377243 | 1377243 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11828.422 | 11828.422 | 11828.422 | 1 |
| programs_all | cpu_ms | ms | 41940 | 41940 | 41940 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 50.264 | 50.264 | 50.264 | 1 |
| programs_all | latency p50 | ms | 38.257 | 38.257 | 38.257 | 1 |
| programs_all | latency p95 | ms | 48.247 | 48.247 | 48.247 | 1 |
| programs_all | latency p99 | ms | 49.005 | 49.005 | 49.005 | 1 |
| programs_all | logical_write_bytes | bytes | 20531719688 | 20531719688 | 20531719688 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 24.284 | 24.284 | 24.284 | 1 |
| programs_by_service | cpu_ms | ms | 480 | 480 | 480 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.817 | 0.817 | 0.817 | 1 |
| programs_by_service | latency p50 | ms | 0.525 | 0.525 | 0.525 | 1 |
| programs_by_service | latency p95 | ms | 0.591 | 0.591 | 0.591 | 1 |
| programs_by_service | latency p99 | ms | 0.627 | 0.627 | 0.627 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310734442 | 310734442 | 310734442 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1870.689 | 1870.689 | 1870.689 | 1 |
| record_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.324 | 0.324 | 0.324 | 1 |
| record_by_id | latency p50 | ms | 0.116 | 0.116 | 0.116 | 1 |
| record_by_id | latency p95 | ms | 0.125 | 0.125 | 0.125 | 1 |
| record_by_id | latency p99 | ms | 0.139 | 0.139 | 0.139 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485198 | 1485198 | 1485198 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 8199.267 | 8199.267 | 8199.267 | 1 |
| records_list | cpu_ms | ms | 2950 | 2950 | 2950 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 3.79 | 3.79 | 3.79 | 1 |
| records_list | latency p50 | ms | 3.094 | 3.094 | 3.094 | 1 |
| records_list | latency p95 | ms | 3.242 | 3.242 | 3.242 | 1 |
| records_list | latency p99 | ms | 3.346 | 3.346 | 3.346 | 1 |
| records_list | logical_write_bytes | bytes | 129047936 | 129047936 | 129047936 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 321.63 | 321.63 | 321.63 | 1 |
| schedule_add | cpu_ms | ms | 1160 | 1160 | 1160 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 21.364 | 21.364 | 21.364 | 1 |
| schedule_add | latency p50 | ms | 2.091 | 2.091 | 2.091 | 1 |
| schedule_add | latency p95 | ms | 7.534 | 7.534 | 7.534 | 1 |
| schedule_add | latency p99 | ms | 7.894 | 7.894 | 7.894 | 1 |
| schedule_add | logical_write_bytes | bytes | 992729679 | 992729679 | 992729679 | 1 |
| schedule_add | physical_write_bytes | bytes | 993230848 | 993230848 | 993230848 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 345.893 | 345.893 | 345.893 | 1 |
| schedule_delete | cpu_ms | ms | 1140 | 1140 | 1140 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.579 | 10.579 | 10.579 | 1 |
| schedule_delete | latency p50 | ms | 1.964 | 1.964 | 1.964 | 1 |
| schedule_delete | latency p95 | ms | 7.591 | 7.591 | 7.591 | 1 |
| schedule_delete | latency p99 | ms | 7.825 | 7.825 | 7.825 | 1 |
| schedule_delete | logical_write_bytes | bytes | 999037738 | 999037738 | 999037738 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1001123840 | 1001123840 | 1001123840 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 378.812 | 378.812 | 378.812 | 1 |
| schedules_list | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.281 | 0.281 | 0.281 | 1 |
| schedules_list | latency p50 | ms | 0.098 | 0.098 | 0.098 | 1 |
| schedules_list | latency p95 | ms | 0.106 | 0.106 | 0.106 | 1 |
| schedules_list | latency p99 | ms | 0.122 | 0.122 | 0.122 | 1 |
| schedules_list | logical_write_bytes | bytes | 12812000 | 12812000 | 12812000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9561.547 | 9561.547 | 9561.547 | 1 |
| startup | data_ready max | ms | 433.859 | 433.859 | 433.859 | 1 |
| startup | data_ready p50 | ms | 365.524 | 365.524 | 365.524 | 1 |
| startup | http_ready max | ms | 49.703 | 49.703 | 49.703 | 1 |
| startup | http_ready p50 | ms | 35.457 | 35.457 | 35.457 | 1 |
| whole_run | cgroup_peak | bytes | 255721472 | 255721472 | 255721472 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 130 | 130 | 130 | 1 |
| whole_run | cpu_ms | ms | 52790 | 52790 | 52790 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 196923392 | 196923392 | 196923392 | 1 |
