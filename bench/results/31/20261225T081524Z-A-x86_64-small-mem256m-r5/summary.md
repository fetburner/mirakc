# A (x86_64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T08:15:25+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17956 | 17956 | 17956 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 163717120 | 163717120 | 163717120 | 1 |
| idle | pss | bytes | 108302336 | 108302336 | 108302336 | 1 |
| idle | rss | bytes | 110759936 | 110759936 | 110759936 | 1 |
| program_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.379 | 0.379 | 0.379 | 1 |
| program_by_id | latency p50 | ms | 0.144 | 0.144 | 0.144 | 1 |
| program_by_id | latency p95 | ms | 0.235 | 0.235 | 0.235 | 1 |
| program_by_id | latency p99 | ms | 0.258 | 0.258 | 0.258 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364495 | 1364495 | 1364495 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 5538.535 | 5538.535 | 5538.535 | 1 |
| programs_all | cpu_ms | ms | 69800 | 69800 | 69800 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 89.297 | 89.297 | 89.297 | 1 |
| programs_all | latency p50 | ms | 65.916 | 65.916 | 65.916 | 1 |
| programs_all | latency p95 | ms | 81.143 | 81.143 | 81.143 | 1 |
| programs_all | latency p99 | ms | 84.86 | 84.86 | 84.86 | 1 |
| programs_all | logical_write_bytes | bytes | 20531851280 | 20531851280 | 20531851280 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.19 | 14.19 | 14.19 | 1 |
| programs_by_service | cpu_ms | ms | 860 | 860 | 860 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.323 | 2.323 | 2.323 | 1 |
| programs_by_service | latency p50 | ms | 1.031 | 1.031 | 1.031 | 1 |
| programs_by_service | latency p95 | ms | 1.19 | 1.19 | 1.19 | 1 |
| programs_by_service | latency p99 | ms | 1.265 | 1.265 | 1.265 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068411 | 311068411 | 311068411 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 935.877 | 935.877 | 935.877 | 1 |
| record_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.429 | 0.429 | 0.429 | 1 |
| record_by_id | latency p50 | ms | 0.254 | 0.254 | 0.254 | 1 |
| record_by_id | latency p95 | ms | 0.326 | 0.326 | 0.326 | 1 |
| record_by_id | latency p99 | ms | 0.351 | 0.351 | 0.351 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484048 | 1484048 | 1484048 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3614.682 | 3614.682 | 3614.682 | 1 |
| records_list | cpu_ms | ms | 5000 | 5000 | 5000 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 7.636 | 7.636 | 7.636 | 1 |
| records_list | latency p50 | ms | 5.294 | 5.294 | 5.294 | 1 |
| records_list | latency p95 | ms | 6.058 | 6.058 | 6.058 | 1 |
| records_list | latency p99 | ms | 6.943 | 6.943 | 6.943 | 1 |
| records_list | logical_write_bytes | bytes | 129047600 | 129047600 | 129047600 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 190.401 | 190.401 | 190.401 | 1 |
| schedule_add | cpu_ms | ms | 1980 | 1980 | 1980 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 12.643 | 12.643 | 12.643 | 1 |
| schedule_add | latency p50 | ms | 5.878 | 5.878 | 5.878 | 1 |
| schedule_add | latency p95 | ms | 10.174 | 10.174 | 10.174 | 1 |
| schedule_add | latency p99 | ms | 11.455 | 11.455 | 11.455 | 1 |
| schedule_add | logical_write_bytes | bytes | 1003450233 | 1003450233 | 1003450233 | 1 |
| schedule_add | physical_write_bytes | bytes | 1003945984 | 1003945984 | 1003945984 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 170.159 | 170.159 | 170.159 | 1 |
| schedule_delete | cpu_ms | ms | 2090 | 2090 | 2090 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 21.56 | 21.56 | 21.56 | 1 |
| schedule_delete | latency p50 | ms | 5.021 | 5.021 | 5.021 | 1 |
| schedule_delete | latency p95 | ms | 10.683 | 10.683 | 10.683 | 1 |
| schedule_delete | latency p99 | ms | 11.305 | 11.305 | 11.305 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1010363589 | 1010363589 | 1010363589 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1012445184 | 1012445184 | 1012445184 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 180.364 | 180.364 | 180.364 | 1 |
| schedules_list | cpu_ms | ms | 100 | 100 | 100 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.431 | 0.431 | 0.431 | 1 |
| schedules_list | latency p50 | ms | 0.187 | 0.187 | 0.187 | 1 |
| schedules_list | latency p95 | ms | 0.303 | 0.303 | 0.303 | 1 |
| schedules_list | latency p99 | ms | 0.327 | 0.327 | 0.327 | 1 |
| schedules_list | logical_write_bytes | bytes | 15402000 | 15402000 | 15402000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4237.997 | 4237.997 | 4237.997 | 1 |
| startup | data_ready max | ms | 1878.592 | 1878.592 | 1878.592 | 1 |
| startup | data_ready p50 | ms | 1236.997 | 1236.997 | 1236.997 | 1 |
| startup | http_ready max | ms | 1019.324 | 1019.324 | 1019.324 | 1 |
| startup | http_ready p50 | ms | 142.008 | 142.008 | 142.008 | 1 |
| whole_run | cgroup_peak | bytes | 262045696 | 262045696 | 262045696 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 88350 | 88350 | 88350 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 203558912 | 203558912 | 203558912 | 1 |
