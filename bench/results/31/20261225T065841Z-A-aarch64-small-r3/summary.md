# A (aarch64-small-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:58:41+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15850 | 15850 | 15850 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 160710656 | 160710656 | 160710656 | 1 |
| idle | pss | bytes | 105442304 | 105442304 | 105442304 | 1 |
| idle | rss | bytes | 107106304 | 107106304 | 107106304 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.436 | 0.436 | 0.436 | 1 |
| program_by_id | latency p50 | ms | 0.295 | 0.295 | 0.295 | 1 |
| program_by_id | latency p95 | ms | 0.327 | 0.327 | 0.327 | 1 |
| program_by_id | latency p99 | ms | 0.344 | 0.344 | 0.344 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377323 | 1377323 | 1377323 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3130.584 | 3130.584 | 3130.584 | 1 |
| programs_all | cpu_ms | ms | 58090 | 58090 | 58090 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 66.957 | 66.957 | 66.957 | 1 |
| programs_all | latency p50 | ms | 55.465 | 55.465 | 55.465 | 1 |
| programs_all | latency p95 | ms | 61.684 | 61.684 | 61.684 | 1 |
| programs_all | latency p99 | ms | 64.102 | 64.102 | 64.102 | 1 |
| programs_all | logical_write_bytes | bytes | 20531731528 | 20531731528 | 20531731528 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.942 | 17.942 | 17.942 | 1 |
| programs_by_service | cpu_ms | ms | 910 | 910 | 910 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.457 | 1.457 | 1.457 | 1 |
| programs_by_service | latency p50 | ms | 1.12 | 1.12 | 1.12 | 1 |
| programs_by_service | latency p95 | ms | 1.261 | 1.261 | 1.261 | 1 |
| programs_by_service | latency p99 | ms | 1.314 | 1.314 | 1.314 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310745848 | 310745848 | 310745848 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 876.033 | 876.033 | 876.033 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.488 | 0.488 | 0.488 | 1 |
| record_by_id | latency p50 | ms | 0.391 | 0.391 | 0.391 | 1 |
| record_by_id | latency p95 | ms | 0.424 | 0.424 | 0.424 | 1 |
| record_by_id | latency p99 | ms | 0.443 | 0.443 | 0.443 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485275 | 1485275 | 1485275 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2402.756 | 2402.756 | 2402.756 | 1 |
| records_list | cpu_ms | ms | 4620 | 4620 | 4620 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 6.189 | 6.189 | 6.189 | 1 |
| records_list | latency p50 | ms | 4.913 | 4.913 | 4.913 | 1 |
| records_list | latency p95 | ms | 5.157 | 5.157 | 5.157 | 1 |
| records_list | latency p99 | ms | 5.254 | 5.254 | 5.254 | 1 |
| records_list | logical_write_bytes | bytes | 129047808 | 129047808 | 129047808 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 201.884 | 201.884 | 201.884 | 1 |
| schedule_add | cpu_ms | ms | 2270 | 2270 | 2270 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.377 | 9.377 | 9.377 | 1 |
| schedule_add | latency p50 | ms | 4.145 | 4.145 | 4.145 | 1 |
| schedule_add | latency p95 | ms | 8.123 | 8.123 | 8.123 | 1 |
| schedule_add | latency p99 | ms | 9.005 | 9.005 | 9.005 | 1 |
| schedule_add | logical_write_bytes | bytes | 1023073070 | 1023073070 | 1023073070 | 1 |
| schedule_add | physical_write_bytes | bytes | 1023533056 | 1023533056 | 1023533056 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 205.693 | 205.693 | 205.693 | 1 |
| schedule_delete | cpu_ms | ms | 2200 | 2200 | 2200 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 9.598 | 9.598 | 9.598 | 1 |
| schedule_delete | latency p50 | ms | 4.002 | 4.002 | 4.002 | 1 |
| schedule_delete | latency p95 | ms | 8.047 | 8.047 | 8.047 | 1 |
| schedule_delete | latency p99 | ms | 9.005 | 9.005 | 9.005 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1029353769 | 1029353769 | 1029353769 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1031442432 | 1031442432 | 1031442432 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 227.734 | 227.734 | 227.734 | 1 |
| schedules_list | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.45 | 0.45 | 0.45 | 1 |
| schedules_list | latency p50 | ms | 0.368 | 0.368 | 0.368 | 1 |
| schedules_list | latency p95 | ms | 0.398 | 0.398 | 0.398 | 1 |
| schedules_list | latency p99 | ms | 0.414 | 0.414 | 0.414 | 1 |
| schedules_list | logical_write_bytes | bytes | 13199000 | 13199000 | 13199000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2564.188 | 2564.188 | 2564.188 | 1 |
| startup | data_ready max | ms | 1202.691 | 1202.691 | 1202.691 | 1 |
| startup | data_ready p50 | ms | 709.738 | 709.738 | 709.738 | 1 |
| startup | http_ready max | ms | 304.909 | 304.909 | 304.909 | 1 |
| startup | http_ready p50 | ms | 134.248 | 134.248 | 134.248 | 1 |
| whole_run | cgroup_peak | bytes | 261619712 | 261619712 | 261619712 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 75710 | 75710 | 75710 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 207540224 | 207540224 | 207540224 | 1 |
