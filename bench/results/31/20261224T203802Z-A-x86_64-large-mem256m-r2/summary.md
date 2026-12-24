# A (x86_64-large-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:38:02+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1615694 | 1615694 | 1615694 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 241016832 | 241016832 | 241016832 | 1 |
| idle | pss | bytes | 106590208 | 106590208 | 106590208 | 1 |
| idle | rss | bytes | 108883968 | 108883968 | 108883968 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.969 | 0.969 | 0.969 | 1 |
| program_by_id | latency p50 | ms | 0.259 | 0.259 | 0.259 | 1 |
| program_by_id | latency p95 | ms | 0.328 | 0.328 | 0.328 | 1 |
| program_by_id | latency p99 | ms | 0.346 | 0.346 | 0.346 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364069 | 1364069 | 1364069 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3437.746 | 3437.746 | 3437.746 | 1 |
| programs_all | cpu_ms | ms | 67150 | 67150 | 67150 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 100.888 | 100.888 | 100.888 | 1 |
| programs_all | latency p50 | ms | 64.407 | 64.407 | 64.407 | 1 |
| programs_all | latency p95 | ms | 76.052 | 76.052 | 76.052 | 1 |
| programs_all | latency p99 | ms | 78.622 | 78.622 | 78.622 | 1 |
| programs_all | logical_write_bytes | bytes | 20531838928 | 20531838928 | 20531838928 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.851 | 14.851 | 14.851 | 1 |
| programs_by_service | cpu_ms | ms | 860 | 860 | 860 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.667 | 1.667 | 1.667 | 1 |
| programs_by_service | latency p50 | ms | 1.069 | 1.069 | 1.069 | 1 |
| programs_by_service | latency p95 | ms | 1.172 | 1.172 | 1.172 | 1 |
| programs_by_service | latency p99 | ms | 1.227 | 1.227 | 1.227 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311031053 | 311031053 | 311031053 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 912.432 | 912.432 | 912.432 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 3.625 | 3.625 | 3.625 | 1 |
| record_by_id | latency p50 | ms | 0.38 | 0.38 | 0.38 | 1 |
| record_by_id | latency p95 | ms | 0.566 | 0.566 | 0.566 | 1 |
| record_by_id | latency p99 | ms | 0.661 | 0.661 | 0.661 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474113 | 1474113 | 1474113 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2208.237 | 2208.237 | 2208.237 | 1 |
| records_list | cpu_ms | ms | 873730 | 873730 | 873730 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 9235.665 | 9235.665 | 9235.665 | 1 |
| records_list | latency p50 | ms | 2162.015 | 2162.015 | 2162.015 | 1 |
| records_list | latency p95 | ms | 2263.086 | 2263.086 | 2263.086 | 1 |
| records_list | latency p99 | ms | 2359.299 | 2359.299 | 2359.299 | 1 |
| records_list | logical_write_bytes | bytes | 12853709384 | 12853709384 | 12853709384 | 1 |
| records_list | physical_write_bytes | bytes | 30744576 | 30744576 | 30744576 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 0.469 | 0.469 | 0.469 | 1 |
| schedule_add | cpu_ms | ms | 4650 | 4650 | 4650 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 28.754 | 28.754 | 28.754 | 1 |
| schedule_add | latency p50 | ms | 5.721 | 5.721 | 5.721 | 1 |
| schedule_add | latency p95 | ms | 8.347 | 8.347 | 8.347 | 1 |
| schedule_add | latency p99 | ms | 13.545 | 13.545 | 13.545 | 1 |
| schedule_add | logical_write_bytes | bytes | 2575277988 | 2575277988 | 2575277988 | 1 |
| schedule_add | physical_write_bytes | bytes | 2575790080 | 2575790080 | 2575790080 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 163.173 | 163.173 | 163.173 | 1 |
| schedule_delete | cpu_ms | ms | 4920 | 4920 | 4920 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 26.248 | 26.248 | 26.248 | 1 |
| schedule_delete | latency p50 | ms | 5.839 | 5.839 | 5.839 | 1 |
| schedule_delete | latency p95 | ms | 8.062 | 8.062 | 8.062 | 1 |
| schedule_delete | latency p99 | ms | 12.28 | 12.28 | 12.28 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2741350484 | 2741350484 | 2741350484 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2743427072 | 2743427072 | 2743427072 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 168.457 | 168.457 | 168.457 | 1 |
| schedules_list | cpu_ms | ms | 4010 | 4010 | 4010 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 7.436 | 7.436 | 7.436 | 1 |
| schedules_list | latency p50 | ms | 4.334 | 4.334 | 4.334 | 1 |
| schedules_list | latency p95 | ms | 4.816 | 4.816 | 4.816 | 1 |
| schedules_list | latency p99 | ms | 5.999 | 5.999 | 5.999 | 1 |
| schedules_list | logical_write_bytes | bytes | 1296369000 | 1296369000 | 1296369000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 225.582 | 225.582 | 225.582 | 1 |
| startup | data_ready max | ms | 4770.735 | 4770.735 | 4770.735 | 1 |
| startup | data_ready p50 | ms | 4684.235 | 4684.235 | 4684.235 | 1 |
| startup | http_ready max | ms | 80.44 | 80.44 | 80.44 | 1 |
| startup | http_ready p50 | ms | 75.707 | 75.707 | 75.707 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 1066560 | 1066560 | 1066560 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 262770688 | 262770688 | 262770688 | 1 |
