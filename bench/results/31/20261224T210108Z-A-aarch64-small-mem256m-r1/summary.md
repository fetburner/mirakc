# A (aarch64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T21:01:08+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17174 | 17174 | 17174 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 161898496 | 161898496 | 161898496 | 1 |
| idle | pss | bytes | 106728448 | 106728448 | 106728448 | 1 |
| idle | rss | bytes | 108404736 | 108404736 | 108404736 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.466 | 0.466 | 0.466 | 1 |
| program_by_id | latency p50 | ms | 0.292 | 0.292 | 0.292 | 1 |
| program_by_id | latency p95 | ms | 0.325 | 0.325 | 0.325 | 1 |
| program_by_id | latency p99 | ms | 0.341 | 0.341 | 0.341 | 1 |
| program_by_id | logical_write_bytes | bytes | 1384457 | 1384457 | 1384457 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3162.043 | 3162.043 | 3162.043 | 1 |
| programs_all | cpu_ms | ms | 56190 | 56190 | 56190 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 64.343 | 64.343 | 64.343 | 1 |
| programs_all | latency p50 | ms | 53.875 | 53.875 | 53.875 | 1 |
| programs_all | latency p95 | ms | 59.732 | 59.732 | 59.732 | 1 |
| programs_all | latency p99 | ms | 62.111 | 62.111 | 62.111 | 1 |
| programs_all | logical_write_bytes | bytes | 20531736152 | 20531736152 | 20531736152 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.483 | 18.483 | 18.483 | 1 |
| programs_by_service | cpu_ms | ms | 830 | 830 | 830 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.291 | 1.291 | 1.291 | 1 |
| programs_by_service | latency p50 | ms | 1.012 | 1.012 | 1.012 | 1 |
| programs_by_service | latency p95 | ms | 1.151 | 1.151 | 1.151 | 1 |
| programs_by_service | latency p99 | ms | 1.216 | 1.216 | 1.216 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310998809 | 310998809 | 310998809 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 959.925 | 959.925 | 959.925 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.592 | 0.592 | 0.592 | 1 |
| record_by_id | latency p50 | ms | 0.417 | 0.417 | 0.417 | 1 |
| record_by_id | latency p95 | ms | 0.478 | 0.478 | 0.478 | 1 |
| record_by_id | latency p99 | ms | 0.501 | 0.501 | 0.501 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482923 | 1482923 | 1482923 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2240.66 | 2240.66 | 2240.66 | 1 |
| records_list | cpu_ms | ms | 4450 | 4450 | 4450 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 6.957 | 6.957 | 6.957 | 1 |
| records_list | latency p50 | ms | 4.724 | 4.724 | 4.724 | 1 |
| records_list | latency p95 | ms | 4.963 | 4.963 | 4.963 | 1 |
| records_list | latency p99 | ms | 5.321 | 5.321 | 5.321 | 1 |
| records_list | logical_write_bytes | bytes | 129047776 | 129047776 | 129047776 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 209.521 | 209.521 | 209.521 | 1 |
| schedule_add | cpu_ms | ms | 2130 | 2130 | 2130 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.32 | 9.32 | 9.32 | 1 |
| schedule_add | latency p50 | ms | 4.062 | 4.062 | 4.062 | 1 |
| schedule_add | latency p95 | ms | 7.96 | 7.96 | 7.96 | 1 |
| schedule_add | latency p99 | ms | 8.758 | 8.758 | 8.758 | 1 |
| schedule_add | logical_write_bytes | bytes | 1009497541 | 1009497541 | 1009497541 | 1 |
| schedule_add | physical_write_bytes | bytes | 1009987584 | 1009987584 | 1009987584 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 216.908 | 216.908 | 216.908 | 1 |
| schedule_delete | cpu_ms | ms | 2140 | 2140 | 2140 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.259 | 10.259 | 10.259 | 1 |
| schedule_delete | latency p50 | ms | 3.978 | 3.978 | 3.978 | 1 |
| schedule_delete | latency p95 | ms | 7.971 | 7.971 | 7.971 | 1 |
| schedule_delete | latency p99 | ms | 8.898 | 8.898 | 8.898 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1016530860 | 1016530860 | 1016530860 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1018638336 | 1018638336 | 1018638336 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 235.239 | 235.239 | 235.239 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.44 | 0.44 | 0.44 | 1 |
| schedules_list | latency p50 | ms | 0.348 | 0.348 | 0.348 | 1 |
| schedules_list | latency p95 | ms | 0.376 | 0.376 | 0.376 | 1 |
| schedules_list | latency p99 | ms | 0.391 | 0.391 | 0.391 | 1 |
| schedules_list | logical_write_bytes | bytes | 14551000 | 14551000 | 14551000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2703.094 | 2703.094 | 2703.094 | 1 |
| startup | data_ready max | ms | 956.09 | 956.09 | 956.09 | 1 |
| startup | data_ready p50 | ms | 692.771 | 692.771 | 692.771 | 1 |
| startup | http_ready max | ms | 177.468 | 177.468 | 177.468 | 1 |
| startup | http_ready p50 | ms | 51.152 | 51.152 | 51.152 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 290 | 290 | 290 | 1 |
| whole_run | cpu_ms | ms | 73140 | 73140 | 73140 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 227823616 | 227823616 | 227823616 | 1 |
