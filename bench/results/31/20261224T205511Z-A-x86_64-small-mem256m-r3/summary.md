# A (x86_64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:55:11+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 14887 | 14887 | 14887 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 161165312 | 161165312 | 161165312 | 1 |
| idle | pss | bytes | 105860096 | 105860096 | 105860096 | 1 |
| idle | rss | bytes | 108302336 | 108302336 | 108302336 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.299 | 0.299 | 0.299 | 1 |
| program_by_id | latency p50 | ms | 0.108 | 0.108 | 0.108 | 1 |
| program_by_id | latency p95 | ms | 0.138 | 0.138 | 0.138 | 1 |
| program_by_id | latency p99 | ms | 0.156 | 0.156 | 0.156 | 1 |
| program_by_id | logical_write_bytes | bytes | 1384457 | 1384457 | 1384457 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8326.933 | 8326.933 | 8326.933 | 1 |
| programs_all | cpu_ms | ms | 52910 | 52910 | 52910 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 66.792 | 66.792 | 66.792 | 1 |
| programs_all | latency p50 | ms | 52.928 | 52.928 | 52.928 | 1 |
| programs_all | latency p95 | ms | 59.507 | 59.507 | 59.507 | 1 |
| programs_all | latency p99 | ms | 60.725 | 60.725 | 60.725 | 1 |
| programs_all | logical_write_bytes | bytes | 20531872776 | 20531872776 | 20531872776 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.536 | 18.536 | 18.536 | 1 |
| programs_by_service | cpu_ms | ms | 640 | 640 | 640 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.988 | 0.988 | 0.988 | 1 |
| programs_by_service | latency p50 | ms | 0.765 | 0.765 | 0.765 | 1 |
| programs_by_service | latency p95 | ms | 0.855 | 0.855 | 0.855 | 1 |
| programs_by_service | latency p99 | ms | 0.907 | 0.907 | 0.907 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310998857 | 310998857 | 310998857 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1277.73 | 1277.73 | 1277.73 | 1 |
| record_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.367 | 0.367 | 0.367 | 1 |
| record_by_id | latency p50 | ms | 0.167 | 0.167 | 0.167 | 1 |
| record_by_id | latency p95 | ms | 0.213 | 0.213 | 0.213 | 1 |
| record_by_id | latency p99 | ms | 0.24 | 0.24 | 0.24 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482923 | 1482923 | 1482923 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5627.171 | 5627.171 | 5627.171 | 1 |
| records_list | cpu_ms | ms | 4390 | 4390 | 4390 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 4.681 | 4.681 | 4.681 | 1 |
| records_list | latency p50 | ms | 4.028 | 4.028 | 4.028 | 1 |
| records_list | latency p95 | ms | 4.549 | 4.549 | 4.549 | 1 |
| records_list | latency p99 | ms | 4.598 | 4.598 | 4.598 | 1 |
| records_list | logical_write_bytes | bytes | 129046080 | 129046080 | 129046080 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 247.107 | 247.107 | 247.107 | 1 |
| schedule_add | cpu_ms | ms | 1490 | 1490 | 1490 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.862 | 8.862 | 8.862 | 1 |
| schedule_add | latency p50 | ms | 1.901 | 1.901 | 1.901 | 1 |
| schedule_add | latency p95 | ms | 7.887 | 7.887 | 7.887 | 1 |
| schedule_add | latency p99 | ms | 8.243 | 8.243 | 8.243 | 1 |
| schedule_add | logical_write_bytes | bytes | 1002757115 | 1002757115 | 1002757115 | 1 |
| schedule_add | physical_write_bytes | bytes | 1003327488 | 1003327488 | 1003327488 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 282.854 | 282.854 | 282.854 | 1 |
| schedule_delete | cpu_ms | ms | 1430 | 1430 | 1430 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 8.638 | 8.638 | 8.638 | 1 |
| schedule_delete | latency p50 | ms | 2.972 | 2.972 | 2.972 | 1 |
| schedule_delete | latency p95 | ms | 6.355 | 6.355 | 6.355 | 1 |
| schedule_delete | latency p99 | ms | 6.65 | 6.65 | 6.65 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1009153347 | 1009153347 | 1009153347 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1011331072 | 1011331072 | 1011331072 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 294.551 | 294.551 | 294.551 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.253 | 0.253 | 0.253 | 1 |
| schedules_list | latency p50 | ms | 0.131 | 0.131 | 0.131 | 1 |
| schedules_list | latency p95 | ms | 0.158 | 0.158 | 0.158 | 1 |
| schedules_list | latency p99 | ms | 0.174 | 0.174 | 0.174 | 1 |
| schedules_list | logical_write_bytes | bytes | 12265000 | 12265000 | 12265000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 7001.479 | 7001.479 | 7001.479 | 1 |
| startup | data_ready max | ms | 466.505 | 466.505 | 466.505 | 1 |
| startup | data_ready p50 | ms | 434.671 | 434.671 | 434.671 | 1 |
| startup | http_ready max | ms | 81.73 | 81.73 | 81.73 | 1 |
| startup | http_ready p50 | ms | 60.528 | 60.528 | 60.528 | 1 |
| whole_run | cgroup_peak | bytes | 253841408 | 253841408 | 253841408 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 180 | 180 | 180 | 1 |
| whole_run | cpu_ms | ms | 67130 | 67130 | 67130 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 195457024 | 195457024 | 195457024 | 1 |
