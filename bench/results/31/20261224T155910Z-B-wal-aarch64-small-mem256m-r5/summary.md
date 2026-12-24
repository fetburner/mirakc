# B-wal (aarch64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:59:10+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2912256 | 2912256 | 2912256 | 1 |
| idle | cgroup_current | bytes | 172355584 | 172355584 | 172355584 | 1 |
| idle | pss | bytes | 117494784 | 117494784 | 117494784 | 1 |
| idle | rss | bytes | 119234560 | 119234560 | 119234560 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.419 | 0.419 | 0.419 | 1 |
| program_by_id | latency p50 | ms | 0.326 | 0.326 | 0.326 | 1 |
| program_by_id | latency p95 | ms | 0.36 | 0.36 | 0.36 | 1 |
| program_by_id | latency p99 | ms | 0.379 | 0.379 | 0.379 | 1 |
| program_by_id | logical_write_bytes | bytes | 1386239 | 1386239 | 1386239 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2841.272 | 2841.272 | 2841.272 | 1 |
| programs_all | cpu_ms | ms | 59200 | 59200 | 59200 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 73.276 | 73.276 | 73.276 | 1 |
| programs_all | latency p50 | ms | 55.808 | 55.808 | 55.808 | 1 |
| programs_all | latency p95 | ms | 64.203 | 64.203 | 64.203 | 1 |
| programs_all | latency p99 | ms | 68.414 | 68.414 | 68.414 | 1 |
| programs_all | logical_write_bytes | bytes | 20531733488 | 20531733488 | 20531733488 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.69 | 17.69 | 17.69 | 1 |
| programs_by_service | cpu_ms | ms | 980 | 980 | 980 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 6.55 | 6.55 | 6.55 | 1 |
| programs_by_service | latency p50 | ms | 1.211 | 1.211 | 1.211 | 1 |
| programs_by_service | latency p95 | ms | 1.398 | 1.398 | 1.398 | 1 |
| programs_by_service | latency p99 | ms | 1.465 | 1.465 | 1.465 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311200793 | 311200793 | 311200793 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 815.958 | 815.958 | 815.958 | 1 |
| record_by_id | cpu_ms | ms | 240 | 240 | 240 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.623 | 0.623 | 0.623 | 1 |
| record_by_id | latency p50 | ms | 0.418 | 0.418 | 0.418 | 1 |
| record_by_id | latency p95 | ms | 0.529 | 0.529 | 0.529 | 1 |
| record_by_id | latency p99 | ms | 0.556 | 0.556 | 0.556 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477501 | 1477501 | 1477501 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2160.764 | 2160.764 | 2160.764 | 1 |
| records_list | cpu_ms | ms | 1250 | 1250 | 1250 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.638 | 1.638 | 1.638 | 1 |
| records_list | latency p50 | ms | 1.504 | 1.504 | 1.504 | 1 |
| records_list | latency p95 | ms | 1.557 | 1.557 | 1.557 | 1 |
| records_list | latency p99 | ms | 1.589 | 1.589 | 1.589 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 656.862 | 656.862 | 656.862 | 1 |
| schedule_add | cpu_ms | ms | 630 | 630 | 630 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 13.574 | 13.574 | 13.574 | 1 |
| schedule_add | latency p50 | ms | 1.143 | 1.143 | 1.143 | 1 |
| schedule_add | latency p95 | ms | 1.457 | 1.457 | 1.457 | 1 |
| schedule_add | latency p99 | ms | 4.18 | 4.18 | 4.18 | 1 |
| schedule_add | logical_write_bytes | bytes | 46479222 | 46479222 | 46479222 | 1 |
| schedule_add | physical_write_bytes | bytes | 49033216 | 49033216 | 49033216 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 780.87 | 780.87 | 780.87 | 1 |
| schedule_delete | cpu_ms | ms | 560 | 560 | 560 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.971 | 4.971 | 4.971 | 1 |
| schedule_delete | latency p50 | ms | 1.016 | 1.016 | 1.016 | 1 |
| schedule_delete | latency p95 | ms | 1.156 | 1.156 | 1.156 | 1 |
| schedule_delete | latency p99 | ms | 1.547 | 1.547 | 1.547 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39457852 | 39457852 | 39457852 | 1 |
| schedule_delete | physical_write_bytes | bytes | 43782144 | 43782144 | 43782144 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 932.761 | 932.761 | 932.761 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.533 | 0.533 | 0.533 | 1 |
| schedules_list | latency p50 | ms | 0.354 | 0.354 | 0.354 | 1 |
| schedules_list | latency p95 | ms | 0.389 | 0.389 | 0.389 | 1 |
| schedules_list | latency p99 | ms | 0.418 | 0.418 | 0.418 | 1 |
| schedules_list | logical_write_bytes | bytes | 15166000 | 15166000 | 15166000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2627.558 | 2627.558 | 2627.558 | 1 |
| startup | data_ready max | ms | 1380.95 | 1380.95 | 1380.95 | 1 |
| startup | data_ready p50 | ms | 1060.493 | 1060.493 | 1060.493 | 1 |
| startup | http_ready max | ms | 813.96 | 813.96 | 813.96 | 1 |
| startup | http_ready p50 | ms | 294.652 | 294.652 | 294.652 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 300 | 300 | 300 | 1 |
| whole_run | cpu_ms | ms | 69930 | 69930 | 69930 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 233385984 | 233385984 | 233385984 | 1 |
