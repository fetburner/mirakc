# A (aarch64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T07:48:03+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15891 | 15891 | 15891 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 171225088 | 171225088 | 171225088 | 1 |
| idle | pss | bytes | 115944448 | 115944448 | 115944448 | 1 |
| idle | rss | bytes | 117620736 | 117620736 | 117620736 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.447 | 0.447 | 0.447 | 1 |
| program_by_id | latency p50 | ms | 0.296 | 0.296 | 0.296 | 1 |
| program_by_id | latency p95 | ms | 0.329 | 0.329 | 0.329 | 1 |
| program_by_id | latency p99 | ms | 0.346 | 0.346 | 0.346 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373914 | 1373914 | 1373914 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3135.647 | 3135.647 | 3135.647 | 1 |
| programs_all | cpu_ms | ms | 58400 | 58400 | 58400 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 68.939 | 68.939 | 68.939 | 1 |
| programs_all | latency p50 | ms | 55.754 | 55.754 | 55.754 | 1 |
| programs_all | latency p95 | ms | 63.567 | 63.567 | 63.567 | 1 |
| programs_all | latency p99 | ms | 65.729 | 65.729 | 65.729 | 1 |
| programs_all | logical_write_bytes | bytes | 20531731808 | 20531731808 | 20531731808 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.808 | 17.808 | 17.808 | 1 |
| programs_by_service | cpu_ms | ms | 820 | 820 | 820 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.287 | 1.287 | 1.287 | 1 |
| programs_by_service | latency p50 | ms | 1.014 | 1.014 | 1.014 | 1 |
| programs_by_service | latency p95 | ms | 1.178 | 1.178 | 1.178 | 1 |
| programs_by_service | latency p99 | ms | 1.27 | 1.27 | 1.27 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310915463 | 310915463 | 310915463 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 947.784 | 947.784 | 947.784 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.501 | 0.501 | 0.501 | 1 |
| record_by_id | latency p50 | ms | 0.394 | 0.394 | 0.394 | 1 |
| record_by_id | latency p95 | ms | 0.461 | 0.461 | 0.461 | 1 |
| record_by_id | latency p99 | ms | 0.478 | 0.478 | 0.478 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484553 | 1484553 | 1484553 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2353.417 | 2353.417 | 2353.417 | 1 |
| records_list | cpu_ms | ms | 4440 | 4440 | 4440 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.826 | 5.826 | 5.826 | 1 |
| records_list | latency p50 | ms | 4.843 | 4.843 | 4.843 | 1 |
| records_list | latency p95 | ms | 5.104 | 5.104 | 5.104 | 1 |
| records_list | latency p99 | ms | 5.243 | 5.243 | 5.243 | 1 |
| records_list | logical_write_bytes | bytes | 129047840 | 129047840 | 129047840 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 204.381 | 204.381 | 204.381 | 1 |
| schedule_add | cpu_ms | ms | 2440 | 2440 | 2440 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 58.729 | 58.729 | 58.729 | 1 |
| schedule_add | latency p50 | ms | 4.962 | 4.962 | 4.962 | 1 |
| schedule_add | latency p95 | ms | 8.143 | 8.143 | 8.143 | 1 |
| schedule_add | latency p99 | ms | 9.045 | 9.045 | 9.045 | 1 |
| schedule_add | logical_write_bytes | bytes | 1001538247 | 1001538247 | 1001538247 | 1 |
| schedule_add | physical_write_bytes | bytes | 1002049536 | 1002049536 | 1002049536 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 197.71 | 197.71 | 197.71 | 1 |
| schedule_delete | cpu_ms | ms | 2430 | 2430 | 2430 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.096 | 10.096 | 10.096 | 1 |
| schedule_delete | latency p50 | ms | 4.071 | 4.071 | 4.071 | 1 |
| schedule_delete | latency p95 | ms | 8.051 | 8.051 | 8.051 | 1 |
| schedule_delete | latency p99 | ms | 8.931 | 8.931 | 8.931 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1008270702 | 1008270702 | 1008270702 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1010380800 | 1010380800 | 1010380800 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 217.242 | 217.242 | 217.242 | 1 |
| schedules_list | cpu_ms | ms | 130 | 130 | 130 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.482 | 0.482 | 0.482 | 1 |
| schedules_list | latency p50 | ms | 0.326 | 0.326 | 0.326 | 1 |
| schedules_list | latency p95 | ms | 0.357 | 0.357 | 0.357 | 1 |
| schedules_list | latency p99 | ms | 0.37 | 0.37 | 0.37 | 1 |
| schedules_list | logical_write_bytes | bytes | 13286000 | 13286000 | 13286000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2860.118 | 2860.118 | 2860.118 | 1 |
| startup | data_ready max | ms | 1186.248 | 1186.248 | 1186.248 | 1 |
| startup | data_ready p50 | ms | 655.672 | 655.672 | 655.672 | 1 |
| startup | http_ready max | ms | 361.857 | 361.857 | 361.857 | 1 |
| startup | http_ready p50 | ms | 82.243 | 82.243 | 82.243 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 280 | 280 | 280 | 1 |
| whole_run | cpu_ms | ms | 76250 | 76250 | 76250 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 222048256 | 222048256 | 222048256 | 1 |
