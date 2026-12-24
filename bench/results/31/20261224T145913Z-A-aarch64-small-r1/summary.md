# A (aarch64-small-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T14:59:13+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16838 | 16838 | 16838 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 165273600 | 165273600 | 165273600 | 1 |
| idle | pss | bytes | 109788160 | 109788160 | 109788160 | 1 |
| idle | rss | bytes | 111464448 | 111464448 | 111464448 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.52 | 0.52 | 0.52 | 1 |
| program_by_id | latency p50 | ms | 0.313 | 0.313 | 0.313 | 1 |
| program_by_id | latency p95 | ms | 0.346 | 0.346 | 0.346 | 1 |
| program_by_id | latency p99 | ms | 0.364 | 0.364 | 0.364 | 1 |
| program_by_id | logical_write_bytes | bytes | 1372387 | 1372387 | 1372387 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2969.86 | 2969.86 | 2969.86 | 1 |
| programs_all | cpu_ms | ms | 56970 | 56970 | 56970 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 67.771 | 67.771 | 67.771 | 1 |
| programs_all | latency p50 | ms | 53.658 | 53.658 | 53.658 | 1 |
| programs_all | latency p95 | ms | 60.831 | 60.831 | 60.831 | 1 |
| programs_all | latency p99 | ms | 64.031 | 64.031 | 64.031 | 1 |
| programs_all | logical_write_bytes | bytes | 20531732184 | 20531732184 | 20531732184 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.448 | 18.448 | 18.448 | 1 |
| programs_by_service | cpu_ms | ms | 800 | 800 | 800 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.272 | 1.272 | 1.272 | 1 |
| programs_by_service | latency p50 | ms | 0.991 | 0.991 | 0.991 | 1 |
| programs_by_service | latency p95 | ms | 1.12 | 1.12 | 1.12 | 1 |
| programs_by_service | latency p99 | ms | 1.179 | 1.179 | 1.179 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311159521 | 311159521 | 311159521 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 970.721 | 970.721 | 970.721 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.568 | 0.568 | 0.568 | 1 |
| record_by_id | latency p50 | ms | 0.41 | 0.41 | 0.41 | 1 |
| record_by_id | latency p95 | ms | 0.477 | 0.477 | 0.477 | 1 |
| record_by_id | latency p99 | ms | 0.501 | 0.501 | 0.501 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483904 | 1483904 | 1483904 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2256.122 | 2256.122 | 2256.122 | 1 |
| records_list | cpu_ms | ms | 4460 | 4460 | 4460 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.38 | 5.38 | 5.38 | 1 |
| records_list | latency p50 | ms | 4.753 | 4.753 | 4.753 | 1 |
| records_list | latency p95 | ms | 4.99 | 4.99 | 4.99 | 1 |
| records_list | latency p99 | ms | 5.107 | 5.107 | 5.107 | 1 |
| records_list | logical_write_bytes | bytes | 129047768 | 129047768 | 129047768 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 208.873 | 208.873 | 208.873 | 1 |
| schedule_add | cpu_ms | ms | 2000 | 2000 | 2000 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.136 | 8.136 | 8.136 | 1 |
| schedule_add | latency p50 | ms | 2.792 | 2.792 | 2.792 | 1 |
| schedule_add | latency p95 | ms | 6.001 | 6.001 | 6.001 | 1 |
| schedule_add | latency p99 | ms | 7.451 | 7.451 | 7.451 | 1 |
| schedule_add | logical_write_bytes | bytes | 997089237 | 997089237 | 997089237 | 1 |
| schedule_add | physical_write_bytes | bytes | 997625856 | 997625856 | 997625856 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 318.243 | 318.243 | 318.243 | 1 |
| schedule_delete | cpu_ms | ms | 2050 | 2050 | 2050 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 8.059 | 8.059 | 8.059 | 1 |
| schedule_delete | latency p50 | ms | 2.625 | 2.625 | 2.625 | 1 |
| schedule_delete | latency p95 | ms | 5.836 | 5.836 | 5.836 | 1 |
| schedule_delete | latency p99 | ms | 7.149 | 7.149 | 7.149 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1003890090 | 1003890090 | 1003890090 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1006014464 | 1006014464 | 1006014464 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 343.475 | 343.475 | 343.475 | 1 |
| schedules_list | cpu_ms | ms | 130 | 130 | 130 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.424 | 0.424 | 0.424 | 1 |
| schedules_list | latency p50 | ms | 0.348 | 0.348 | 0.348 | 1 |
| schedules_list | latency p95 | ms | 0.381 | 0.381 | 0.381 | 1 |
| schedules_list | latency p99 | ms | 0.396 | 0.396 | 0.396 | 1 |
| schedules_list | logical_write_bytes | bytes | 14199000 | 14199000 | 14199000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2687.607 | 2687.607 | 2687.607 | 1 |
| startup | data_ready max | ms | 517.516 | 517.516 | 517.516 | 1 |
| startup | data_ready p50 | ms | 503.56 | 503.56 | 503.56 | 1 |
| startup | http_ready max | ms | 59.754 | 59.754 | 59.754 | 1 |
| startup | http_ready p50 | ms | 51.862 | 51.862 | 51.862 | 1 |
| whole_run | cgroup_peak | bytes | 285442048 | 285442048 | 285442048 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 73510 | 73510 | 73510 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 226717696 | 226717696 | 226717696 | 1 |
