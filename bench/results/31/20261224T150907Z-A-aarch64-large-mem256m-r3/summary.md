# A (aarch64-large-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:09:07+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1600719 | 1600719 | 1600719 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 241233920 | 241233920 | 241233920 | 1 |
| idle | pss | bytes | 122289152 | 122289152 | 122289152 | 1 |
| idle | rss | bytes | 123965440 | 123965440 | 123965440 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 1.223 | 1.223 | 1.223 | 1 |
| program_by_id | latency p50 | ms | 0.277 | 0.277 | 0.277 | 1 |
| program_by_id | latency p95 | ms | 0.302 | 0.302 | 0.302 | 1 |
| program_by_id | latency p99 | ms | 0.312 | 0.312 | 0.312 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380022 | 1380022 | 1380022 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3339.962 | 3339.962 | 3339.962 | 1 |
| programs_all | cpu_ms | ms | 54670 | 54670 | 54670 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 64.04 | 64.04 | 64.04 | 1 |
| programs_all | latency p50 | ms | 52.406 | 52.406 | 52.406 | 1 |
| programs_all | latency p95 | ms | 57.636 | 57.636 | 57.636 | 1 |
| programs_all | latency p99 | ms | 59.429 | 59.429 | 59.429 | 1 |
| programs_all | logical_write_bytes | bytes | 20531740384 | 20531740384 | 20531740384 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.989 | 18.989 | 18.989 | 1 |
| programs_by_service | cpu_ms | ms | 870 | 870 | 870 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.512 | 1.512 | 1.512 | 1 |
| programs_by_service | latency p50 | ms | 1.064 | 1.064 | 1.064 | 1 |
| programs_by_service | latency p95 | ms | 1.157 | 1.157 | 1.157 | 1 |
| programs_by_service | latency p99 | ms | 1.228 | 1.228 | 1.228 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311095484 | 311095484 | 311095484 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 913.025 | 913.025 | 913.025 | 1 |
| record_by_id | cpu_ms | ms | 250 | 250 | 250 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.854 | 0.854 | 0.854 | 1 |
| record_by_id | latency p50 | ms | 0.432 | 0.432 | 0.432 | 1 |
| record_by_id | latency p95 | ms | 0.652 | 0.652 | 0.652 | 1 |
| record_by_id | latency p99 | ms | 0.703 | 0.703 | 0.703 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474130 | 1474130 | 1474130 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 1983.876 | 1983.876 | 1983.876 | 1 |
| records_list | cpu_ms | ms | 515830 | 515830 | 515830 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 50530.049 | 50530.049 | 50530.049 | 1 |
| records_list | latency p50 | ms | 748.458 | 748.458 | 748.458 | 1 |
| records_list | latency p95 | ms | 1486.219 | 1486.219 | 1486.219 | 1 |
| records_list | latency p99 | ms | 1601.449 | 1601.449 | 1601.449 | 1 |
| records_list | logical_write_bytes | bytes | 12853777912 | 12853777912 | 12853777912 | 1 |
| records_list | physical_write_bytes | bytes | 31203328 | 31203328 | 31203328 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1.076 | 1.076 | 1.076 | 1 |
| schedule_add | cpu_ms | ms | 4410 | 4410 | 4410 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 46.64 | 46.64 | 46.64 | 1 |
| schedule_add | latency p50 | ms | 11.019 | 11.019 | 11.019 | 1 |
| schedule_add | latency p95 | ms | 14.978 | 14.978 | 14.978 | 1 |
| schedule_add | latency p99 | ms | 15.135 | 15.135 | 15.135 | 1 |
| schedule_add | logical_write_bytes | bytes | 2579054615 | 2579054615 | 2579054615 | 1 |
| schedule_add | physical_write_bytes | bytes | 2579554304 | 2579554304 | 2579554304 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 88.295 | 88.295 | 88.295 | 1 |
| schedule_delete | cpu_ms | ms | 4640 | 4640 | 4640 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 16.999 | 16.999 | 16.999 | 1 |
| schedule_delete | latency p50 | ms | 10.739 | 10.739 | 10.739 | 1 |
| schedule_delete | latency p95 | ms | 14.874 | 14.874 | 14.874 | 1 |
| schedule_delete | latency p99 | ms | 15.046 | 15.046 | 15.046 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2744026222 | 2744026222 | 2744026222 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2746105856 | 2746105856 | 2746105856 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 92.292 | 92.292 | 92.292 | 1 |
| schedules_list | cpu_ms | ms | 3360 | 3360 | 3360 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 5.875 | 5.875 | 5.875 | 1 |
| schedules_list | latency p50 | ms | 3.613 | 3.613 | 3.613 | 1 |
| schedules_list | latency p95 | ms | 4.267 | 4.267 | 4.267 | 1 |
| schedules_list | latency p99 | ms | 5.096 | 5.096 | 5.096 | 1 |
| schedules_list | logical_write_bytes | bytes | 1281376000 | 1281376000 | 1281376000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 268.643 | 268.643 | 268.643 | 1 |
| startup | data_ready max | ms | 4719.532 | 4719.532 | 4719.532 | 1 |
| startup | data_ready p50 | ms | 4161.129 | 4161.129 | 4161.129 | 1 |
| startup | http_ready max | ms | 529.964 | 529.964 | 529.964 | 1 |
| startup | http_ready p50 | ms | 54.345 | 54.345 | 54.345 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 642610 | 642610 | 642610 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 249565184 | 249565184 | 249565184 | 1 |
