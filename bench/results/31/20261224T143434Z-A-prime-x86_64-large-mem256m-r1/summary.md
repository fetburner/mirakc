# A-prime (x86_64-large-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T14:34:34+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1606701 | 1606701 | 1606701 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 241635328 | 241635328 | 241635328 | 1 |
| idle | pss | bytes | 145144832 | 145144832 | 145144832 | 1 |
| idle | rss | bytes | 147599360 | 147599360 | 147599360 | 1 |
| program_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 4.691 | 4.691 | 4.691 | 1 |
| program_by_id | latency p50 | ms | 0.205 | 0.205 | 0.205 | 1 |
| program_by_id | latency p95 | ms | 0.268 | 0.268 | 0.268 | 1 |
| program_by_id | latency p99 | ms | 0.288 | 0.288 | 0.288 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393993 | 1393993 | 1393993 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 4191.48 | 4191.48 | 4191.48 | 1 |
| programs_all | cpu_ms | ms | 66180 | 66180 | 66180 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 87.439 | 87.439 | 87.439 | 1 |
| programs_all | latency p50 | ms | 65.223 | 65.223 | 65.223 | 1 |
| programs_all | latency p95 | ms | 79.64 | 79.64 | 79.64 | 1 |
| programs_all | latency p99 | ms | 83.685 | 83.685 | 83.685 | 1 |
| programs_all | logical_write_bytes | bytes | 20531863992 | 20531863992 | 20531863992 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.6 | 14.6 | 14.6 | 1 |
| programs_by_service | cpu_ms | ms | 870 | 870 | 870 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.457 | 1.457 | 1.457 | 1 |
| programs_by_service | latency p50 | ms | 1.012 | 1.012 | 1.012 | 1 |
| programs_by_service | latency p95 | ms | 1.171 | 1.171 | 1.171 | 1 |
| programs_by_service | latency p99 | ms | 1.254 | 1.254 | 1.254 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311213670 | 311213670 | 311213670 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 954.955 | 954.955 | 954.955 | 1 |
| record_by_id | cpu_ms | ms | 170 | 170 | 170 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.896 | 0.896 | 0.896 | 1 |
| record_by_id | latency p50 | ms | 0.421 | 0.421 | 0.421 | 1 |
| record_by_id | latency p95 | ms | 0.493 | 0.493 | 0.493 | 1 |
| record_by_id | latency p99 | ms | 0.611 | 0.611 | 0.611 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474885 | 1474885 | 1474885 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2347.781 | 2347.781 | 2347.781 | 1 |
| records_list | cpu_ms | ms | 302440 | 302440 | 302440 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1556.199 | 1556.199 | 1556.199 | 1 |
| records_list | latency p50 | ms | 1400.588 | 1400.588 | 1400.588 | 1 |
| records_list | latency p95 | ms | 1445.126 | 1445.126 | 1445.126 | 1 |
| records_list | latency p99 | ms | 1474.372 | 1474.372 | 1474.372 | 1 |
| records_list | logical_write_bytes | bytes | 12773830000 | 12773830000 | 12773830000 | 1 |
| records_list | physical_write_bytes | bytes | 31047680 | 31047680 | 31047680 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 0.715 | 0.715 | 0.715 | 1 |
| schedule_add | cpu_ms | ms | 5960 | 5960 | 5960 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 10.662 | 10.662 | 10.662 | 1 |
| schedule_add | latency p50 | ms | 7.15 | 7.15 | 7.15 | 1 |
| schedule_add | latency p95 | ms | 9.567 | 9.567 | 9.567 | 1 |
| schedule_add | latency p99 | ms | 10.017 | 10.017 | 10.017 | 1 |
| schedule_add | logical_write_bytes | bytes | 2609069047 | 2609069047 | 2609069047 | 1 |
| schedule_add | physical_write_bytes | bytes | 2609508352 | 2609508352 | 2609508352 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 135.672 | 135.672 | 135.672 | 1 |
| schedule_delete | cpu_ms | ms | 6510 | 6510 | 6510 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.939 | 10.939 | 10.939 | 1 |
| schedule_delete | latency p50 | ms | 7.347 | 7.347 | 7.347 | 1 |
| schedule_delete | latency p95 | ms | 9.527 | 9.527 | 9.527 | 1 |
| schedule_delete | latency p99 | ms | 10.224 | 10.224 | 10.224 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2774864138 | 2774864138 | 2774864138 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2776932352 | 2776932352 | 2776932352 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 136.894 | 136.894 | 136.894 | 1 |
| schedules_list | cpu_ms | ms | 4960 | 4960 | 4960 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 8.165 | 8.165 | 8.165 | 1 |
| schedules_list | latency p50 | ms | 5.506 | 5.506 | 5.506 | 1 |
| schedules_list | latency p95 | ms | 6.091 | 6.091 | 6.091 | 1 |
| schedules_list | latency p99 | ms | 6.539 | 6.539 | 6.539 | 1 |
| schedules_list | logical_write_bytes | bytes | 1287161000 | 1287161000 | 1287161000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 179.438 | 179.438 | 179.438 | 1 |
| startup | data_ready max | ms | 3418.639 | 3418.639 | 3418.639 | 1 |
| startup | data_ready p50 | ms | 3190.154 | 3190.154 | 3190.154 | 1 |
| startup | http_ready max | ms | 61.385 | 61.385 | 61.385 | 1 |
| startup | http_ready p50 | ms | 59.123 | 59.123 | 59.123 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 427070 | 427070 | 427070 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 238338048 | 238338048 | 238338048 | 1 |
